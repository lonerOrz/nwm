//! River Protocol Bindings
//!
//! Protocol type definitions for river-window-management-v1.
//! See https://github.com/riverwm/river/blob/master/protocol/river-window-management-v1.xml

use bitflags::bitflags;

// ============ River Window Manager V1 ============

/// river_window_manager_v1 interface
pub mod river_window_manager_v1 {
    /// Interface name
    pub const INTERFACE: &str = "river_window_manager_v1";
    /// Interface version
    pub const VERSION: u32 = 1;

    /// Requests (client -> server)
    pub mod request {
        pub const STOP: u32 = 0;
        pub const DESTROY: u32 = 1;
        pub const MANAGE_FINISH: u32 = 2;
        pub const MANAGE_DIRTY: u32 = 3;
        pub const RENDER_FINISH: u32 = 4;
        pub const GET_SHELL_SURFACE: u32 = 5;
    }

    /// Events (server -> client)
    pub mod event {
        pub const UNAVAILABLE: u32 = 0;
        pub const FINISHED: u32 = 1;
        pub const MANAGE_START: u32 = 2;
        pub const RENDER_START: u32 = 3;
        pub const SESSION_LOCKED: u32 = 4;
        pub const SESSION_UNLOCKED: u32 = 5;
        pub const WINDOW: u32 = 6;
        pub const OUTPUT: u32 = 7;
        pub const SEAT: u32 = 8;
    }
}

/// river_window_v1 interface
pub mod river_window_v1 {
    /// Interface name
    pub const INTERFACE: &str = "river_window_v1";
    /// Interface version
    pub const VERSION: u32 = 1;

    /// Requests (client -> server)
    pub mod request {
        pub const DESTROY: u32 = 0;
        pub const CLOSE: u32 = 1;
        pub const GET_NODE: u32 = 2;
        pub const PROPOSE_DIMENSIONS: u32 = 3;
        pub const HIDE: u32 = 4;
        pub const SHOW: u32 = 5;
        pub const USE_CSD: u32 = 6;
        pub const USE_SSD: u32 = 7;
        pub const SET_BORDERS: u32 = 8;
        pub const SET_TILED: u32 = 9;
        pub const GET_DECORATION_ABOVE: u32 = 10;
        pub const GET_DECORATION_BELOW: u32 = 11;
        pub const INFORM_RESIZE_START: u32 = 12;
        pub const INFORM_RESIZE_END: u32 = 13;
        pub const SET_CAPABILITIES: u32 = 14;
        pub const INFORM_MAXIMIZED: u32 = 15;
        pub const INFORM_UNMAXIMIZED: u32 = 16;
        pub const INFORM_FULLSCREEN: u32 = 17;
        pub const INFORM_NOT_FULLSCREEN: u32 = 18;
        pub const FULLSCREEN: u32 = 19;
        pub const EXIT_FULLSCREEN: u32 = 20;
    }

    /// Events (server -> client)
    pub mod event {
        pub const CLOSED: u32 = 0;
        pub const DIMENSIONS_HINT: u32 = 1;
        pub const DIMENSIONS: u32 = 2;
        pub const APP_ID: u32 = 3;
        pub const TITLE: u32 = 4;
        pub const PARENT: u32 = 5;
        pub const DECORATION_HINT: u32 = 6;
        pub const POINTER_MOVE_REQUESTED: u32 = 7;
        pub const POINTER_RESIZE_REQUESTED: u32 = 8;
        pub const SHOW_WINDOW_MENU_REQUESTED: u32 = 9;
        pub const MAXIMIZE_REQUESTED: u32 = 10;
        pub const UNMAXIMIZE_REQUESTED: u32 = 11;
        pub const FULLSCREEN_REQUESTED: u32 = 12;
        pub const EXIT_FULLSCREEN_REQUESTED: u32 = 13;
        pub const MINIMIZE_REQUESTED: u32 = 14;
    }
}

/// river_node_v1 interface
pub mod river_node_v1 {
    /// Interface name
    pub const INTERFACE: &str = "river_node_v1";
    /// Interface version
    pub const VERSION: u32 = 1;

    /// Requests
    pub mod request {
        pub const DESTROY: u32 = 0;
        pub const SET_POSITION: u32 = 1;
        pub const PLACE_TOP: u32 = 2;
        pub const PLACE_BOTTOM: u32 = 3;
        pub const PLACE_ABOVE: u32 = 4;
        pub const PLACE_BELOW: u32 = 5;
    }
}

/// river_output_v1 interface
pub mod river_output_v1 {
    /// Interface name
    pub const INTERFACE: &str = "river_output_v1";
    /// Interface version
    pub const VERSION: u32 = 1;

    /// Requests
    pub mod request {
        pub const DESTROY: u32 = 0;
    }

    /// Events
    pub mod event {
        pub const REMOVED: u32 = 0;
        pub const WL_OUTPUT: u32 = 1;
        pub const POSITION: u32 = 2;
        pub const DIMENSIONS: u32 = 3;
    }
}

/// river_seat_v1 interface
pub mod river_seat_v1 {
    /// Interface name
    pub const INTERFACE: &str = "river_seat_v1";
    /// Interface version
    pub const VERSION: u32 = 1;

    /// Requests
    pub mod request {
        pub const DESTROY: u32 = 0;
        pub const FOCUS_WINDOW: u32 = 1;
        pub const FOCUS_SHELL_SURFACE: u32 = 2;
        pub const CLEAR_FOCUS: u32 = 3;
        pub const OP_START_POINTER: u32 = 4;
        pub const OP_END: u32 = 5;
        pub const GET_POINTER_BINDING: u32 = 6;
    }

    /// Events
    pub mod event {
        pub const REMOVED: u32 = 0;
        pub const WL_SEAT: u32 = 1;
        pub const POINTER_ENTER: u32 = 2;
        pub const POINTER_LEAVE: u32 = 3;
        pub const WINDOW_INTERACTION: u32 = 4;
        pub const SHELL_SURFACE_INTERACTION: u32 = 5;
        pub const OP_DELTA: u32 = 6;
        pub const OP_RELEASE: u32 = 7;
    }
}

/// river_pointer_binding_v1 interface
pub mod river_pointer_binding_v1 {
    /// Interface name
    pub const INTERFACE: &str = "river_pointer_binding_v1";
    /// Interface version
    pub const VERSION: u32 = 1;

    /// Requests
    pub mod request {
        pub const DESTROY: u32 = 0;
        pub const ENABLE: u32 = 1;
        pub const DISABLE: u32 = 2;
    }

    /// Events
    pub mod event {
        pub const PRESSED: u32 = 0;
        pub const RELEASED: u32 = 1;
    }
}

/// river_xkb_bindings_v1 interface
pub mod river_xkb_bindings_v1 {
    /// Interface name
    pub const INTERFACE: &str = "river_xkb_bindings_v1";
    /// Interface version
    pub const VERSION: u32 = 1;

    /// Requests
    pub mod request {
        pub const DESTROY: u32 = 0;
        pub const GET_XKB_BINDING: u32 = 1;
    }
}

/// river_xkb_binding_v1 interface
pub mod river_xkb_binding_v1 {
    /// Interface name
    pub const INTERFACE: &str = "river_xkb_binding_v1";
    /// Interface version
    pub const VERSION: u32 = 1;

    /// Requests
    pub mod request {
        pub const DESTROY: u32 = 0;
        pub const SET_LAYOUT_OVERRIDE: u32 = 1;
        pub const ENABLE: u32 = 2;
        pub const DISABLE: u32 = 3;
    }

    /// Events
    pub mod event {
        pub const PRESSED: u32 = 0;
        pub const RELEASED: u32 = 1;
    }
}

/// river_layer_shell_v1 interface
pub mod river_layer_shell_v1 {
    /// Interface name
    pub const INTERFACE: &str = "river_layer_shell_v1";
    /// Interface version
    pub const VERSION: u32 = 1;

    /// Requests
    pub mod request {
        pub const DESTROY: u32 = 0;
        pub const GET_OUTPUT: u32 = 1;
        pub const GET_SEAT: u32 = 2;
    }
}

/// river_layer_shell_output_v1 interface
pub mod river_layer_shell_output_v1 {
    /// Interface name
    pub const INTERFACE: &str = "river_layer_shell_output_v1";
    /// Interface version
    pub const VERSION: u32 = 1;

    /// Requests
    pub mod request {
        pub const DESTROY: u32 = 0;
        pub const SET_DEFAULT: u32 = 1;
    }

    /// Events
    pub mod event {
        pub const NON_EXCLUSIVE_AREA: u32 = 0;
    }
}

/// river_layer_shell_seat_v1 interface
pub mod river_layer_shell_seat_v1 {
    /// Interface name
    pub const INTERFACE: &str = "river_layer_shell_seat_v1";
    /// Interface version
    pub const VERSION: u32 = 1;

    /// Requests
    pub mod request {
        pub const DESTROY: u32 = 0;
    }

    /// Events
    pub mod event {
        pub const FOCUS_EXCLUSIVE: u32 = 0;
        pub const FOCUS_NON_EXCLUSIVE: u32 = 1;
        pub const FOCUS_NONE: u32 = 2;
    }
}

/// river_shell_surface_v1 interface
pub mod river_shell_surface_v1 {
    /// Interface name
    pub const INTERFACE: &str = "river_shell_surface_v1";
    /// Interface version
    pub const VERSION: u32 = 1;

    /// Requests
    pub mod request {
        pub const DESTROY: u32 = 0;
        pub const GET_NODE: u32 = 1;
        pub const SYNC_NEXT_COMMIT: u32 = 2;
    }
}

/// river_decoration_v1 interface
pub mod river_decoration_v1 {
    /// Interface name
    pub const INTERFACE: &str = "river_decoration_v1";
    /// Interface version
    pub const VERSION: u32 = 1;

    /// Requests
    pub mod request {
        pub const DESTROY: u32 = 0;
        pub const SET_OFFSET: u32 = 1;
        pub const SYNC_NEXT_COMMIT: u32 = 2;
    }
}

// ============ Error Types ============

#[derive(Debug, thiserror::Error)]
pub enum RiverWmError {
    #[error("invalid serial")]
    InvalidSerial,
    #[error("invalid bounds")]
    InvalidBounds,
    #[error("window management unavailable")]
    Unavailable,
}

#[derive(Debug, thiserror::Error)]
pub enum RiverWindowError {
    #[error("invalid serial")]
    InvalidSerial,
    #[error("already constructed")]
    AlreadyConstructed,
}

// ============ Bitfield Types ============

/// Window edge flags for resizing
bitflags! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
    pub struct WindowEdges: u32 {
        const NONE = 0;
        const TOP = 1;
        const BOTTOM = 2;
        const LEFT = 4;
        const RIGHT = 8;
        const TOP_LEFT = Self::TOP.bits() | Self::LEFT.bits();
        const TOP_RIGHT = Self::TOP.bits() | Self::RIGHT.bits();
        const BOTTOM_LEFT = Self::BOTTOM.bits() | Self::LEFT.bits();
        const BOTTOM_RIGHT = Self::BOTTOM.bits() | Self::RIGHT.bits();
    }
}

/// Window decoration hint
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DecorationHint {
    #[default]
    OnlySupportsCsd = 0,
    PrefersCsd = 1,
    PrefersSsd = 2,
    NoPreference = 3,
}

/// Window capabilities advertised to clients
bitflags! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
    pub struct WindowCapabilities: u32 {
        const NONE = 0;
        const WINDOW_MENU = 1;
        const MAXIMIZE = 2;
        const FULLSCREEN = 4;
        const MINIMIZE = 8;
    }
}

/// Keyboard modifiers
bitflags! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
    pub struct Modifiers: u32 {
        const NONE = 0;
        const SHIFT = 1;
        const CTRL = 4;
        const MOD1 = 8;  // Alt
        const MOD3 = 32;
        const MOD4 = 64; // Super/Logo
        const MOD5 = 128;
    }
}

// ============ Request/Response Types ============

/// Request to configure a window
#[derive(Debug, Clone)]
pub struct ConfigureRequest {
    /// Serial for the configure event
    pub serial: u32,
    /// Whether the window should be focused
    pub focused: bool,
    /// Requested dimensions (0 if not set)
    pub width: u32,
    /// Requested dimensions (0 if not set)
    pub height: u32,
    /// Edge flags for tiled state
    pub tiled_edges: WindowEdges,
}

impl Default for ConfigureRequest {
    fn default() -> Self {
        Self {
            serial: 0,
            focused: false,
            width: 0,
            height: 0,
            tiled_edges: WindowEdges::empty(),
        }
    }
}

/// Border configuration
#[derive(Debug, Clone, Default)]
pub struct BorderConfig {
    /// Border edges
    pub edges: WindowEdges,
    /// Border width in pixels
    pub width: i32,
    /// Border color (RGBA)
    pub r: u32,
    pub g: u32,
    pub b: u32,
    pub a: u32,
}

impl BorderConfig {
    /// Create a new border config with all edges
    pub fn new(width: i32, r: u32, g: u32, b: u32, a: u32) -> Self {
        Self {
            edges: WindowEdges::TOP | WindowEdges::BOTTOM | WindowEdges::LEFT | WindowEdges::RIGHT,
            width,
            r,
            g,
            b,
            a,
        }
    }
}

/// Tags for workspaces (up to 32 tags)
#[derive(Debug, Clone, Default)]
pub struct Tags(u32);

impl Tags {
    /// Create empty tags
    pub fn empty() -> Self {
        Self(0)
    }

    /// Create tag with single bit set
    pub fn from_index(index: u32) -> Self {
        if index < 32 {
            Self(1 << index)
        } else {
            Self(0)
        }
    }

    /// Check if a tag is set
    pub fn has(&self, index: u32) -> bool {
        index < 32 && (self.0 & (1 << index)) != 0
    }

    /// Get raw bits
    pub fn bits(&self) -> u32 {
        self.0
    }
}

/// XKB state for key bindings
#[derive(Debug, Clone, Default)]
pub struct XkbState {
    /// Keycode
    pub keycode: u32,
    /// Modifiers state
    pub mods_depressed: u32,
    /// Modifiers latched
    pub mods_latched: u32,
    /// Modifiers locked
    pub mods_locked: u32,
    /// Group
    pub group: u32,
}

// ============ Event Types ============

/// Event when a new window is created
#[derive(Debug, Clone)]
pub struct WindowCreatedEvent {
    /// Window ID assigned by River
    pub id: u32,
    /// App ID of the window
    pub app_id: String,
}

/// Event when window title changes
#[derive(Debug, Clone)]
pub struct TitleChangedEvent {
    /// Window ID
    pub id: u32,
    /// New title
    pub title: String,
}

/// Event when window app_id changes
#[derive(Debug, Clone)]
pub struct AppIdChangedEvent {
    /// Window ID
    pub id: u32,
    /// New app ID
    pub app_id: String,
}

/// Event when output is created
#[derive(Debug, Clone)]
pub struct OutputCreatedEvent {
    /// Output name
    pub name: String,
}

/// Event when output is destroyed
#[derive(Debug, Clone)]
pub struct OutputDestroyedEvent {
    /// Output name
    pub name: String,
}

/// Event when focus changes
#[derive(Debug, Clone)]
pub struct FocusChangedEvent {
    /// Currently focused window IDs (in order)
    pub windows: Vec<u32>,
}

/// Event for cursor position
#[derive(Debug, Clone)]
pub struct CursorPositionEvent {
    /// X position
    pub x: f64,
    /// Y position
    pub y: f64,
}

/// Button event
#[derive(Debug, Clone)]
pub struct ButtonEvent {
    /// Button number
    pub button: u32,
    /// XKB state at time of press
    pub xkb_state: XkbState,
}

/// Key event
#[derive(Debug, Clone)]
pub struct KeyEvent {
    /// Keycode
    pub keycode: u32,
    /// XKB state at time of press
    pub xkb_state: XkbState,
}

/// Drag event
#[derive(Debug, Clone)]
pub struct DragEvent {
    /// Button being dragged
    pub button: u32,
    /// Current cursor position
    pub cursor_x: f64,
    pub cursor_y: f64,
    /// XKB state
    pub xkb_state: XkbState,
}

// ============ River State ============

/// River WM state machine states
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RiverState {
    /// Initial state
    #[default]
    Idle,
    /// Proposing window dimensions
    Manage,
    /// Finalizing management / Rendering
    Render,
}

impl RiverState {
    /// Check if in manage state
    pub fn is_managing(&self) -> bool {
        matches!(self, Self::Manage)
    }

    /// Check if in render state
    pub fn is_rendering(&self) -> bool {
        matches!(self, Self::Render)
    }
}
