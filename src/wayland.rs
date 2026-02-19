//! Wayland connection and event handling module

use std::sync::{Arc, Mutex};

use anyhow::{Context, Result};

use crate::compositor::Compositor;

/// Global Wayland state shared across all event handlers
pub struct WaylandState {
    pub compositor: Arc<Mutex<Compositor>>,
}

/// Connection handle for Wayland event loop
pub struct ConnectionHandle {
    #[allow(dead_code)]
    connection: wayland_client::Connection,
    event_queue: wayland_client::EventQueue<WaylandState>,
    running: Arc<Mutex<bool>>,
}

impl ConnectionHandle {
    /// Create a new Wayland connection
    pub fn new() -> Result<Self> {
        let connection = wayland_client::Connection::connect_to_env()
            .context("Failed to connect to Wayland compositor")?;

        let event_queue = connection.new_event_queue();

        Ok(Self {
            connection,
            event_queue,
            running: Arc::new(Mutex::new(true)),
        })
    }

    /// Run the Wayland event loop
    pub fn run(&mut self, compositor: Compositor) -> Result<()> {
        use std::thread;
        use std::time::Duration;

        let running = self.running.clone();

        let mut state = WaylandState {
            compositor: Arc::new(Mutex::new(compositor)),
        };

        log::info!("Running Wayland event loop...");

        while *running.lock().unwrap() {
            let _ = self.event_queue.dispatch_pending(&mut state);
            thread::sleep(Duration::from_millis(10));
        }

        log::info!("Wayland event loop ended");
        Ok(())
    }

    /// Stop the event loop
    pub fn stop(&self) {
        *self.running.lock().unwrap() = false;
    }
}

/// Event callback types for compositor integration
pub struct EventCallbacks {
    pub on_window_created: Option<Box<dyn Fn(u32) + Send + Sync>>,
    pub on_window_closed: Option<Box<dyn Fn(u32) + Send + Sync>>,
    pub on_output_created: Option<Box<dyn Fn(u32, String) + Send + Sync>>,
    pub on_output_removed: Option<Box<dyn Fn(u32) + Send + Sync>>,
    pub on_seat_created: Option<Box<dyn Fn(u32, String) + Send + Sync>>,
    pub on_seat_removed: Option<Box<dyn Fn(u32) + Send + Sync>>,
    pub on_manage_start: Option<Box<dyn Fn() + Send + Sync>>,
    pub on_manage_dirty: Option<Box<dyn Fn() + Send + Sync>>,
    pub on_manage_finish: Option<Box<dyn Fn() + Send + Sync>>,
    pub on_render_start: Option<Box<dyn Fn() + Send + Sync>>,
    pub on_render_finish: Option<Box<dyn Fn() + Send + Sync>>,
    pub on_session_locked: Option<Box<dyn Fn() + Send + Sync>>,
    pub on_session_unlocked: Option<Box<dyn Fn() + Send + Sync>>,
}

impl Default for EventCallbacks {
    fn default() -> Self {
        Self {
            on_window_created: None,
            on_window_closed: None,
            on_output_created: None,
            on_output_removed: None,
            on_seat_created: None,
            on_seat_removed: None,
            on_manage_start: None,
            on_manage_dirty: None,
            on_manage_finish: None,
            on_render_start: None,
            on_render_finish: None,
            on_session_locked: None,
            on_session_unlocked: None,
        }
    }
}

pub mod connection {
    pub use super::ConnectionHandle;
}
