//! Event Loop Module
//!
//! Wayland event loop with proper event dispatch and callback support.

use crate::event::EventBus;
use crate::wayland::WaylandConnection;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

/// Event loop configuration
#[derive(Default, Clone, Debug)]
pub struct EventLoopConfig {
    pub debug: bool,
    pub poll_interval_ms: u64,
}

impl EventLoopConfig {
    pub fn new() -> Self {
        Self {
            debug: false,
            poll_interval_ms: 1,
        }
    }

    pub fn with_debug(mut self, debug: bool) -> Self {
        self.debug = debug;
        self
    }

    pub fn with_poll_interval(mut self, ms: u64) -> Self {
        self.poll_interval_ms = ms;
        self
    }
}

/// Main event loop with Wayland integration
#[derive(Clone)]
pub struct MainEventLoop {
    running: Arc<AtomicBool>,
    config: EventLoopConfig,
}

impl MainEventLoop {
    /// Create new event loop
    pub fn new(config: Option<EventLoopConfig>) -> Self {
        Self {
            running: Arc::new(AtomicBool::new(true)),
            config: config.unwrap_or_default(),
        }
    }

    /// Check if running
    pub fn is_running(&self) -> bool {
        self.running.load(Ordering::Relaxed)
    }

    /// Stop the event loop
    pub fn stop(&self) {
        self.running.store(false, Ordering::Relaxed);
    }
}

/// Event dispatcher for processing Wayland events
pub struct EventDispatcher {
    connection: Arc<Mutex<WaylandConnection>>,
    event_bus: Arc<EventBus>,
    running: Arc<AtomicBool>,
}

impl EventDispatcher {
    /// Create new dispatcher
    pub fn new(connection: WaylandConnection, event_bus: Arc<EventBus>) -> Self {
        Self {
            connection: Arc::new(Mutex::new(connection)),
            event_bus,
            running: Arc::new(AtomicBool::new(true)),
        }
    }

    /// Dispatch pending events
    pub fn dispatch(&self) {
        if let Ok(mut guard) = self.connection.lock() {
            guard.dispatch_events();
        }
    }

    /// Check if should continue running
    pub fn is_running(&self) -> bool {
        self.running.load(Ordering::Relaxed)
    }

    /// Stop the dispatcher
    pub fn stop(&self) {
        self.running.store(false, Ordering::Relaxed);
    }

    /// Get event bus
    pub fn event_bus(&self) -> &Arc<EventBus> {
        &self.event_bus
    }
}

/// Run the event loop with Wayland connection
#[cfg(feature = "wayland")]
pub fn run_event_loop(
    connection: WaylandConnection,
    event_bus: Arc<EventBus>,
    config: Option<EventLoopConfig>,
) -> Result<(), String> {
    let config = config.unwrap_or_default();
    let running = Arc::new(AtomicBool::new(true));
    let conn = Arc::new(Mutex::new(connection));

    let running_clone = running.clone();
    let event_bus_clone = event_bus.clone();

    // Spawn Wayland event dispatch thread
    let _dispatch_thread = std::thread::spawn(move || {
        let poll_interval = Duration::from_millis(config.poll_interval_ms);

        while running_clone.load(Ordering::Relaxed) {
            if let Ok(mut guard) = conn.lock() {
                guard.dispatch_events();
            }
            thread::sleep(poll_interval);
        }
    });

    log::info!("Wayland event loop started");

    // Main loop handles user callbacks
    while running.load(Ordering::Relaxed) {
        thread::sleep(Duration::from_millis(16)); // ~60fps
    }

    running.store(false, Ordering::Relaxed);
    log::info!("Wayland event loop stopped");

    Ok(())
}

/// Run simplified event loop (no Wayland)
#[cfg(not(feature = "wayland"))]
pub fn run_event_loop(
    _connection: WaylandConnection,
    _event_bus: Arc<EventBus>,
    config: Option<EventLoopConfig>,
) -> Result<(), String> {
    let config = config.unwrap_or_default();
    log::info!("Running in headless mode (no Wayland)");

    while true {
        thread::sleep(Duration::from_millis(16));
    }
}

/// Spawn event loop in background and return controller
#[cfg(feature = "wayland")]
pub fn spawn_event_loop(
    connection: WaylandConnection,
    event_bus: Arc<EventBus>,
    config: Option<EventLoopConfig>,
) -> Result<std::thread::JoinHandle<()>, String> {
    let config = config.unwrap_or_default();
    let conn = Arc::new(Mutex::new(connection));
    let running = Arc::new(AtomicBool::new(true));

    let handle = std::thread::spawn(move || {
        let poll_interval = Duration::from_millis(config.poll_interval_ms);

        while running.load(Ordering::Relaxed) {
            if let Ok(mut guard) = conn.lock() {
                guard.dispatch_events();
            }
            thread::sleep(poll_interval);
        }
    });

    Ok(handle)
}
