//! River Protocol Integration
//!
//! High-level River protocol integration for window management.
//! Provides managed objects for River windows, outputs, and seats.

use std::collections::HashMap;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc, Mutex,
};

use crate::protocol::{Dimensions, Position};
use crate::wayland::{WaylandConnection, WaylandGlobals};

// ============ Managed Objects ============

/// A managed River window
#[derive(Debug, Clone)]
pub struct RiverWindow {
    /// Window ID
    pub id: u32,
    /// App ID
    pub app_id: Option<String>,
    /// Title
    pub title: Option<String>,
    /// Position
    pub position: Position,
    /// Dimensions
    pub dimensions: Dimensions,
    /// Whether window is focused
    pub focused: bool,
    /// Whether window is fullscreen
    pub fullscreen: bool,
    /// Whether window is floating
    pub floating: bool,
    /// Associated output ID
    pub output_id: Option<u32>,
    /// Associated seat ID
    pub seat_id: Option<u32>,
}

impl Default for RiverWindow {
    fn default() -> Self {
        Self {
            id: 0,
            app_id: None,
            title: None,
            position: Position::default(),
            dimensions: Dimensions::default(),
            focused: false,
            fullscreen: false,
            floating: false,
            output_id: None,
            seat_id: None,
        }
    }
}

/// A managed River output
#[derive(Debug, Clone)]
pub struct RiverOutput {
    /// Output name
    pub name: String,
    /// Output model
    pub model: String,
    /// Output make
    pub make: String,
    /// Physical dimensions
    pub physical_width: i32,
    /// Physical height
    pub physical_height: i32,
    /// Position
    pub position: Position,
    /// Current mode dimensions
    pub dimensions: Dimensions,
    /// Current scale
    pub scale: i32,
    /// Current workspace
    pub current_workspace: u32,
    /// Focused window ID
    pub focused_window: Option<u32>,
}

impl Default for RiverOutput {
    fn default() -> Self {
        Self {
            name: String::new(),
            model: String::new(),
            make: String::new(),
            physical_width: 0,
            physical_height: 0,
            position: Position::default(),
            dimensions: Dimensions::default(),
            scale: 1,
            current_workspace: 0,
            focused_window: None,
        }
    }
}

/// A managed River seat
#[derive(Debug, Clone)]
pub struct RiverSeat {
    /// Seat name
    pub name: String,
    /// Seat capabilities
    pub capabilities: SeatCapabilities,
    /// Currently focused window
    pub focused_window: Option<u32>,
}

/// Seat capability flags
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SeatCapabilities(u32);

impl SeatCapabilities {
    /// Empty capabilities
    pub fn empty() -> Self {
        Self(0)
    }

    /// Check if has keyboard
    pub fn has_keyboard(&self) -> bool {
        (self.0 & 1) != 0
    }

    /// Check if has pointer
    pub fn has_pointer(&self) -> bool {
        (self.0 & 2) != 0
    }

    /// Check if has touch
    pub fn has_touch(&self) -> bool {
        (self.0 & 4) != 0
    }

    /// Get raw value
    pub fn bits(&self) -> u32 {
        self.0
    }
}

impl Default for RiverSeat {
    fn default() -> Self {
        Self {
            name: String::new(),
            capabilities: SeatCapabilities::empty(),
            focused_window: None,
        }
    }
}

// ============ River Callbacks ============

/// Callbacks for River events
#[derive(Default)]
pub struct RiverCallbacks {
    /// Callback for new windows
    pub on_window_map: Option<Arc<dyn Fn(RiverWindow) + Send + Sync>>,
    /// Callback for window unmaps
    pub on_window_unmap: Option<Arc<dyn Fn(u32) + Send + Sync>>,
    /// Callback for focus changes
    pub on_focus_change: Option<Arc<dyn Fn(Option<u32>) + Send + Sync>>,
    /// Callback for output changes
    pub on_output_change: Option<Arc<dyn Fn(RiverOutput) + Send + Sync>>,
    /// Callback for title changes
    pub on_title_change: Option<Arc<dyn Fn(u32, String) + Send + Sync>>,
}

impl RiverCallbacks {
    /// Create a new callbacks struct
    pub fn new() -> Self {
        Self::default()
    }

    /// Set window map callback
    pub fn on_window_map<F>(&mut self, callback: F)
    where
        F: Fn(RiverWindow) + Send + Sync + 'static,
    {
        self.on_window_map = Some(Arc::new(callback));
    }

    /// Set window unmap callback
    pub fn on_window_unmap<F>(&mut self, callback: F)
    where
        F: Fn(u32) + Send + Sync + 'static,
    {
        self.on_window_unmap = Some(Arc::new(callback));
    }

    /// Set focus change callback
    pub fn on_focus_change<F>(&mut self, callback: F)
    where
        F: Fn(Option<u32>) + Send + Sync + 'static,
    {
        self.on_focus_change = Some(Arc::new(callback));
    }

    /// Set output change callback
    pub fn on_output_change<F>(&mut self, callback: F)
    where
        F: Fn(RiverOutput) + Send + Sync + 'static,
    {
        self.on_output_change = Some(Arc::new(callback));
    }

    /// Set title change callback
    pub fn on_title_change<F>(&mut self, callback: F)
    where
        F: Fn(u32, String) + Send + Sync + 'static,
    {
        self.on_title_change = Some(Arc::new(callback));
    }
}

// ============ River Connection ============

/// River protocol connection state
pub struct RiverConnection {
    /// Wayland connection
    pub connection: WaylandConnection,

    /// Running flag
    pub running: Arc<AtomicBool>,

    /// Callbacks
    pub callbacks: Arc<RwLock<RiverCallbacks>>,

    /// Managed windows
    pub windows: Arc<Mutex<HashMap<u32, RiverWindow>>>,

    /// Managed outputs
    pub outputs: Arc<Mutex<HashMap<u32, RiverOutput>>>,

    /// Managed seats
    pub seats: Arc<Mutex<HashMap<u32, RiverSeat>>>,
}

use std::sync::RwLock;

impl RiverConnection {
    /// Connect to River
    #[cfg(feature = "wayland")]
    pub fn connect() -> Result<Self, anyhow::Error> {
        let mut connection = WaylandConnection::new();
        connection.connect().map_err(|e| anyhow::anyhow!("{}", e))?;

        Ok(Self {
            connection,
            running: Arc::new(AtomicBool::new(true)),
            callbacks: Arc::new(RwLock::new(RiverCallbacks::new())),
            windows: Arc::new(Mutex::new(HashMap::new())),
            outputs: Arc::new(Mutex::new(HashMap::new())),
            seats: Arc::new(Mutex::new(HashMap::new())),
        })
    }

    /// Connect to River (stub)
    #[cfg(not(feature = "wayland"))]
    pub fn connect() -> Result<Self, anyhow::Error> {
        let connection = WaylandConnection::new();

        Ok(Self {
            connection,
            running: Arc::new(AtomicBool::new(true)),
            callbacks: Arc::new(RwLock::new(RiverCallbacks::new())),
            windows: Arc::new(Mutex::new(HashMap::new())),
            outputs: Arc::new(Mutex::new(HashMap::new())),
            seats: Arc::new(Mutex::new(HashMap::new())),
        })
    }

    /// Get the Wayland connection
    pub fn wayland(&self) -> &WaylandConnection {
        &self.connection
    }

    /// Check if still running
    pub fn is_running(&self) -> bool {
        self.running.load(Ordering::Relaxed)
    }

    /// Stop the connection
    pub fn stop(&self) {
        self.running.store(false, Ordering::Relaxed);
        self.connection.stop();
    }

    /// Add a window
    pub fn add_window(&self, id: u32, window: RiverWindow) {
        self.windows.lock().unwrap().insert(id, window);
    }

    /// Remove a window
    pub fn remove_window(&self, id: u32) -> Option<RiverWindow> {
        self.windows.lock().unwrap().remove(&id)
    }

    /// Get a window
    pub fn get_window(&self, id: u32) -> Option<RiverWindow> {
        self.windows.lock().unwrap().get(&id).cloned()
    }

    /// Add an output
    pub fn add_output(&self, id: u32, output: RiverOutput) {
        self.outputs.lock().unwrap().insert(id, output);
    }

    /// Remove an output
    pub fn remove_output(&self, id: u32) -> Option<RiverOutput> {
        self.outputs.lock().unwrap().remove(&id)
    }

    /// Add a seat
    pub fn add_seat(&self, id: u32, seat: RiverSeat) {
        self.seats.lock().unwrap().insert(id, seat);
    }

    /// Remove a seat
    pub fn remove_seat(&self, id: u32) -> Option<RiverSeat> {
        self.seats.lock().unwrap().remove(&id)
    }

    /// Set callbacks
    pub fn set_callbacks(&self, callbacks: RiverCallbacks) {
        *self.callbacks.write().unwrap() = callbacks;
    }
}

impl Default for RiverConnection {
    fn default() -> Self {
        Self::connect().unwrap_or_else(|e| {
            panic!("Failed to connect to River: {}", e);
        })
    }
}
