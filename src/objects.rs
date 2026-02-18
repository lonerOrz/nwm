//! Window Manager Objects
//!
//! Core objects: Window, Output, Seat for managing Wayland clients.

use crate::protocol::{Area, DimensionHint};

/// Window ID type
pub type WindowId = u32;

/// Output ID type
pub type OutputId = u32;

/// Seat ID type
pub type SeatId = u32;

/// Window state
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowState {
    Normal,
    Maximized,
    Fullscreen,
    Hidden,
}

/// Window object
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Window {
    pub id: WindowId,
    pub app_id: Option<String>,
    pub title: Option<String>,
    pub width: i32,
    pub height: i32,
    pub x: i32,
    pub y: i32,
    pub state: WindowState,
    pub is_floating: bool,
    pub is_fullscreen: bool,
    pub dimension_hint: DimensionHint,
    pub decoration_hint: u32,
}

impl Window {
    pub fn new(id: WindowId) -> Self {
        Self {
            id,
            app_id: None,
            title: None,
            width: 800,
            height: 600,
            x: 0,
            y: 0,
            state: WindowState::Normal,
            is_floating: false,
            is_fullscreen: false,
            dimension_hint: DimensionHint::default(),
            decoration_hint: 3, // NO_PREFERENCE
        }
    }

    pub fn is_visible(&self) -> bool {
        !matches!(self.state, WindowState::Hidden)
    }

    pub fn should_auto_float(&self) -> bool {
        // CSD-only or CSD-preferring windows should float
        if self.decoration_hint == 0 || self.decoration_hint == 1 {
            return true;
        }

        // Dialog/utility patterns
        if let Some(app_id) = &self.app_id {
            let patterns = ["dialog", "popup", "menu", "tooltip", "notification"];
            if patterns.iter().any(|p| app_id.to_lowercase().contains(p)) {
                return true;
            }
        }

        false
    }
}

/// Output (monitor) object
#[derive(Debug, Clone)]
pub struct Output {
    pub id: OutputId,
    pub name: Option<String>,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub removed: bool,
}

impl Output {
    pub fn new(id: OutputId) -> Self {
        Self {
            id,
            name: None,
            x: 0,
            y: 0,
            width: 1920,
            height: 1080,
            removed: false,
        }
    }

    pub fn area(&self) -> Area {
        Area::new(self.x, self.y, self.width, self.height)
    }
}

/// Seat (input device) object
#[derive(Debug, Clone)]
pub struct Seat {
    pub id: SeatId,
    pub name: Option<String>,
    pub removed: bool,
    pub pointer_window: Option<WindowId>,
}

impl Seat {
    pub fn new(id: SeatId) -> Self {
        Self {
            id,
            name: None,
            removed: false,
            pointer_window: None,
        }
    }
}

/// Workspace configuration
#[derive(Debug, Clone)]
pub struct Workspace {
    pub id: u32,
    pub layout_name: String,
    pub floating_windows: Vec<WindowId>,
    pub windows: Vec<WindowId>,
    pub focused_window: Option<WindowId>,
}

impl Workspace {
    pub fn new(id: u32) -> Self {
        Self {
            id,
            layout_name: "tile".to_string(),
            floating_windows: Vec::new(),
            windows: Vec::new(),
            focused_window: None,
        }
    }

    /// Add a window to this workspace
    pub fn add_window(&mut self, window_id: WindowId) {
        if !self.windows.contains(&window_id) {
            self.windows.push(window_id);
        }
    }

    /// Remove a window from this workspace
    pub fn remove_window(&mut self, window_id: WindowId) {
        self.windows.retain(|&id| id != window_id);
        if self.focused_window == Some(window_id) {
            self.focused_window = None;
        }
    }

    /// Check if workspace has any windows
    pub fn has_windows(&self) -> bool {
        !self.windows.is_empty()
    }

    /// Focus the next window in the workspace
    pub fn focus_next(&mut self) {
        if self.windows.is_empty() || self.focused_window.is_none() {
            return;
        }
        let idx = self
            .windows
            .iter()
            .position(|&id| id == self.focused_window.unwrap());
        if let Some(current_idx) = idx {
            let next_idx = (current_idx + 1) % self.windows.len();
            self.focused_window = Some(self.windows[next_idx]);
        }
    }

    /// Focus the previous window in the workspace
    pub fn focus_prev(&mut self) {
        if self.windows.is_empty() || self.focused_window.is_none() {
            return;
        }
        let idx = self
            .windows
            .iter()
            .position(|&id| id == self.focused_window.unwrap());
        if let Some(current_idx) = idx {
            let prev_idx = if current_idx == 0 {
                self.windows.len() - 1
            } else {
                current_idx - 1
            };
            self.focused_window = Some(self.windows[prev_idx]);
        }
    }

    /// Swap focused window with next
    pub fn swap_next(&mut self) {
        if self.windows.is_empty() || self.focused_window.is_none() {
            return;
        }
        let idx = self
            .windows
            .iter()
            .position(|&id| id == self.focused_window.unwrap());
        if let Some(current_idx) = idx {
            let next_idx = (current_idx + 1) % self.windows.len();
            self.windows.swap(current_idx, next_idx);
        }
    }

    /// Swap focused window with previous
    pub fn swap_prev(&mut self) {
        if self.windows.is_empty() || self.focused_window.is_none() {
            return;
        }
        let idx = self
            .windows
            .iter()
            .position(|&id| id == self.focused_window.unwrap());
        if let Some(current_idx) = idx {
            let prev_idx = if current_idx == 0 {
                self.windows.len() - 1
            } else {
                current_idx - 1
            };
            self.windows.swap(current_idx, prev_idx);
        }
    }

    /// Promote focused window to master (first position)
    pub fn promote(&mut self) {
        if self.windows.is_empty() || self.focused_window.is_none() {
            return;
        }
        let first = self.windows.first().copied();
        if self.focused_window != first {
            if let Some(fw) = self.focused_window {
                self.windows.retain(|&id| id != fw);
                self.windows.insert(0, fw);
            }
        }
    }

    /// Cycle tabs forward (for tabbed layout)
    pub fn cycle_tabs_forward(&mut self) {
        self.focus_next();
    }

    /// Cycle tabs backward (for tabbed layout)
    pub fn cycle_tabs_backward(&mut self) {
        self.focus_prev();
    }
}

/// Window manager configuration
#[derive(Debug, Clone)]
pub struct Config {
    pub terminal: String,
    pub launcher: String,
    pub gap: i32,
    pub border_width: i32,
    pub border_color_focused: (u32, u32, u32),
    pub border_color_unfocused: (u32, u32, u32),
    pub mod_key: u32,
    pub workspace_count: u32,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            terminal: "foot".to_string(),
            launcher: "fuzzel".to_string(),
            gap: 4,
            border_width: 2,
            border_color_focused: (0xff, 0x88, 0x00),
            border_color_unfocused: (0x44, 0x44, 0x44),
            mod_key: 8, // MOD1 (Alt)
            workspace_count: 3,
        }
    }
}
