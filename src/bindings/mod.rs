//! Keyboard and Pointer Bindings Module
//!
//! Handles keyboard shortcuts and mouse button bindings for window manager actions.
//! Supports both keyboard and pointer (mouse button) bindings.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// Mouse button constants
pub mod btn {
    pub const LEFT: u32 = 0x110;
    pub const RIGHT: u32 = 0x111;
    pub const MIDDLE: u32 = 0x112;
}

/// XKB keysym constants (common ones)
pub mod xkb {
    // Letters
    pub const A: u32 = 0x61;
    pub const B: u32 = 0x62;
    pub const C: u32 = 0x63;
    pub const D: u32 = 0x64;
    pub const E: u32 = 0x65;
    pub const F: u32 = 0x66;
    pub const G: u32 = 0x67;
    pub const H: u32 = 0x68;
    pub const I: u32 = 0x69;
    pub const J: u32 = 0x6a;
    pub const K: u32 = 0x6b;
    pub const L: u32 = 0x6c;
    pub const M: u32 = 0x6d;
    pub const N: u32 = 0x6e;
    pub const O: u32 = 0x6f;
    pub const P: u32 = 0x70;
    pub const Q: u32 = 0x71;
    pub const R: u32 = 0x72;
    pub const S: u32 = 0x73;
    pub const T: u32 = 0x74;
    pub const U: u32 = 0x75;
    pub const V: u32 = 0x76;
    pub const W: u32 = 0x77;
    pub const X: u32 = 0x78;
    pub const Y: u32 = 0x79;
    pub const Z: u32 = 0x7a;

    // Numbers
    pub const _1: u32 = 0x31;
    pub const _2: u32 = 0x32;
    pub const _3: u32 = 0x33;
    pub const _4: u32 = 0x34;
    pub const _5: u32 = 0x35;
    pub const _6: u32 = 0x36;
    pub const _7: u32 = 0x37;
    pub const _8: u32 = 0x38;
    pub const _9: u32 = 0x39;

    // Special keys
    pub const RETURN: u32 = 0xff0d;
    pub const ESCAPE: u32 = 0xff1b;
    pub const SPACE: u32 = 0x20;
    pub const TAB: u32 = 0xff09;

    // Navigation
    pub const UP: u32 = 0xff52;
    pub const DOWN: u32 = 0xff54;
    pub const LEFT: u32 = 0xff51;
    pub const RIGHT: u32 = 0xff53;
    pub const HOME: u32 = 0xff50;
    pub const END: u32 = 0xff57;

    // Function keys
    pub const F1: u32 = 0xffbe;
    pub const F2: u32 = 0xffbf;
    pub const F3: u32 = 0xffc0;
    pub const F4: u32 = 0xffc1;
    pub const F5: u32 = 0xffc2;
    pub const F6: u32 = 0xffc3;
    pub const F7: u32 = 0xffc4;
    pub const F8: u32 = 0xffc5;
    pub const F9: u32 = 0xffc6;
    pub const F10: u32 = 0xffc7;
    pub const F11: u32 = 0xffc8;
    pub const F12: u32 = 0xffc9;
}

/// Binding action types
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BindingAction {
    /// Quit the window manager
    Quit,
    /// Close focused window
    Close,
    /// Toggle fullscreen
    ToggleFullscreen,
    /// Focus next window
    FocusNext,
    /// Focus previous window
    FocusPrev,
    /// Swap focused window with next
    SwapNext,
    /// Swap focused window with previous
    SwapPrev,
    /// Promote focused window to master
    Promote,
    /// Cycle to next layout
    CycleLayout,
    /// Cycle to previous layout
    CycleLayoutReverse,
    /// Cycle to next tab (tabbed layout)
    CycleTabForward,
    /// Cycle to previous tab (tabbed layout)
    CycleTabBackward,
    /// Toggle floating for focused window
    ToggleFloating,
    /// Toggle floating for all windows
    ToggleAllFloating,
    /// Switch to workspace
    SwitchWorkspace(u32),
    /// Move focused window to workspace
    MoveToWorkspace(u32),
    /// Spawn a command
    Spawn(String),
    /// Start interactive move operation
    StartMove,
    /// Start interactive resize operation
    StartResize,
    /// Custom command
    Custom(String),
}

/// Represents a keyboard binding
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyBinding {
    pub keysym: u32,
    pub modifiers: u32,
    pub action: BindingAction,
}

/// Represents a pointer button binding
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PointerBinding {
    pub button: u32,
    pub modifiers: u32,
    pub action: BindingAction,
}

/// Binding manager configuration
#[derive(Debug, Clone, Default)]
pub struct BindingManagerConfig {
    pub mod_key: u32,         // Primary modifier (e.g., MOD1 for Alt)
    pub terminal: String,     // Terminal command
    pub launcher: String,     // Launcher command
    pub workspace_count: u32, // Number of workspaces
}

/// Binding manager for keyboard and pointer bindings
#[derive(Default)]
pub struct BindingManager {
    /// Configuration
    config: Mutex<BindingManagerConfig>,
    /// Keyboard bindings by (modifiers, keysym)
    key_bindings: Arc<Mutex<HashMap<(u32, u32), BindingAction>>>,
    /// Pointer bindings by (modifiers, button)
    pointer_bindings: Arc<Mutex<HashMap<(u32, u32), BindingAction>>>,
    /// List of key bindings for querying
    key_bindings_list: Arc<Mutex<Vec<KeyBinding>>>,
    /// List of pointer bindings for querying
    pointer_bindings_list: Arc<Mutex<Vec<PointerBinding>>>,
}

impl BindingManager {
    /// Create a new binding manager with default config
    pub fn new() -> Self {
        Self {
            config: Mutex::new(BindingManagerConfig::default()),
            key_bindings: Arc::new(Mutex::new(HashMap::new())),
            pointer_bindings: Arc::new(Mutex::new(HashMap::new())),
            key_bindings_list: Arc::new(Mutex::new(Vec::new())),
            pointer_bindings_list: Arc::new(Mutex::new(Vec::new())),
        }
    }

    /// Create with custom config
    pub fn with_config(config: BindingManagerConfig) -> Self {
        let manager = Self::new();
        *manager.config.lock().unwrap() = config;
        manager.load_defaults();
        manager
    }

    /// Update configuration
    pub fn set_config(&self, config: BindingManagerConfig) {
        *self.config.lock().unwrap() = config;
    }

    /// Get configuration
    pub fn config(&self) -> BindingManagerConfig {
        self.config.lock().unwrap().clone()
    }

    /// Add a keyboard binding
    pub fn add_key_binding(&self, mods: u32, keysym: u32, action: BindingAction) {
        let mut bindings = self.key_bindings.lock().unwrap();
        bindings.insert((mods, keysym), action.clone());

        let mut list = self.key_bindings_list.lock().unwrap();
        list.push(KeyBinding {
            keysym,
            modifiers: mods,
            action,
        });
    }

    /// Add a pointer button binding
    pub fn add_pointer_binding(&self, mods: u32, button: u32, action: BindingAction) {
        let mut bindings = self.pointer_bindings.lock().unwrap();
        bindings.insert((mods, button), action.clone());

        let mut list = self.pointer_bindings_list.lock().unwrap();
        list.push(PointerBinding {
            button,
            modifiers: mods,
            action,
        });
    }

    /// Handle a key press - returns the action to execute
    pub fn handle_key_press(&self, mods: u32, keysym: u32) -> Option<BindingAction> {
        let bindings = self.key_bindings.lock().unwrap();
        // Try exact match first
        if let Some(action) = bindings.get(&(mods, keysym)) {
            return Some(action.clone());
        }
        // Try with no modifiers
        if mods == 0 {
            if let Some(action) = bindings.get(&(0, keysym)) {
                return Some(action.clone());
            }
        }
        None
    }

    /// Handle a pointer button press - returns the action to execute
    pub fn handle_pointer_press(&self, mods: u32, button: u32) -> Option<BindingAction> {
        let bindings = self.pointer_bindings.lock().unwrap();
        // Try exact match first
        if let Some(action) = bindings.get(&(mods, button)) {
            return Some(action.clone());
        }
        // Try with no modifiers
        if mods == 0 {
            if let Some(action) = bindings.get(&(0, button)) {
                return Some(action.clone());
            }
        }
        None
    }

    /// Load default bindings
    pub fn load_defaults(&self) {
        let config = self.config.lock().unwrap();
        let mod_key = config.mod_key;
        let terminal = config.terminal.clone();
        let launcher = config.launcher.clone();
        let workspace_count = config.workspace_count;

        // Window management
        self.add_key_binding(mod_key, xkb::Q, BindingAction::Close);
        self.add_key_binding(mod_key | 1, xkb::Q, BindingAction::Quit); // Shift+Alt+Q
        self.add_key_binding(mod_key, xkb::F, BindingAction::ToggleFullscreen);

        // Spawn applications
        self.add_key_binding(mod_key, xkb::RETURN, BindingAction::Spawn(terminal));
        self.add_key_binding(mod_key, xkb::D, BindingAction::Spawn(launcher));

        // Focus navigation
        self.add_key_binding(mod_key, xkb::J, BindingAction::FocusNext);
        self.add_key_binding(mod_key, xkb::K, BindingAction::FocusPrev);
        self.add_key_binding(mod_key, xkb::DOWN, BindingAction::FocusNext);
        self.add_key_binding(mod_key, xkb::UP, BindingAction::FocusPrev);

        // Swap windows
        self.add_key_binding(mod_key | 1, xkb::J, BindingAction::SwapNext);
        self.add_key_binding(mod_key | 1, xkb::K, BindingAction::SwapPrev);

        // Promote to master
        self.add_key_binding(mod_key | 1, xkb::RETURN, BindingAction::Promote);

        // Cycle layouts
        self.add_key_binding(mod_key, xkb::SPACE, BindingAction::CycleLayout);
        self.add_key_binding(mod_key | 1, xkb::SPACE, BindingAction::CycleLayoutReverse);

        // Tab cycling (tabbed layout)
        self.add_key_binding(mod_key, xkb::TAB, BindingAction::CycleTabForward);
        self.add_key_binding(mod_key | 1, xkb::TAB, BindingAction::CycleTabBackward);

        // Floating window toggles
        self.add_key_binding(mod_key, xkb::V, BindingAction::ToggleFloating);
        self.add_key_binding(mod_key | 1, xkb::V, BindingAction::ToggleAllFloating);

        // Workspace bindings: Mod+1-9
        for i in 1..=workspace_count.min(9) {
            let keysym = match i {
                1 => xkb::_1,
                2 => xkb::_2,
                3 => xkb::_3,
                4 => xkb::_4,
                5 => xkb::_5,
                6 => xkb::_6,
                7 => xkb::_7,
                8 => xkb::_8,
                9 => xkb::_9,
                _ => xkb::_1,
            };

            // Switch to workspace
            self.add_key_binding(mod_key, keysym, BindingAction::SwitchWorkspace(i));
            // Move window to workspace
            self.add_key_binding(mod_key | 1, keysym, BindingAction::MoveToWorkspace(i));
        }

        // Pointer bindings
        self.add_pointer_binding(mod_key, btn::LEFT, BindingAction::StartMove);
        self.add_pointer_binding(mod_key, btn::RIGHT, BindingAction::StartResize);
    }

    /// Load custom bindings from a list
    /// Format: (keysym, modifiers, action_type, action_data)
    pub fn load_custom_bindings(&self, custom_bindings: &[(u32, u32, &str, &str)]) {
        for binding in custom_bindings {
            let (keysym, modifiers, action_type, action_data) = *binding;
            let action = match action_type {
                "quit" => BindingAction::Quit,
                "close" => BindingAction::Close,
                "toggle_fullscreen" => BindingAction::ToggleFullscreen,
                "focus_next" => BindingAction::FocusNext,
                "focus_prev" => BindingAction::FocusPrev,
                "swap_next" => BindingAction::SwapNext,
                "swap_prev" => BindingAction::SwapPrev,
                "promote" => BindingAction::Promote,
                "cycle_layout" => BindingAction::CycleLayout,
                "cycle_layout_reverse" => BindingAction::CycleLayoutReverse,
                "toggle_floating" => BindingAction::ToggleFloating,
                "toggle_all_floating" => BindingAction::ToggleAllFloating,
                "spawn" => BindingAction::Spawn(action_data.to_string()),
                "start_move" => BindingAction::StartMove,
                "start_resize" => BindingAction::StartResize,
                "switch_workspace" => {
                    if let Ok(ws) = action_data.parse::<u32>() {
                        BindingAction::SwitchWorkspace(ws)
                    } else {
                        BindingAction::Custom(format!("{}:{}", action_type, action_data))
                    }
                }
                "move_to_workspace" => {
                    if let Ok(ws) = action_data.parse::<u32>() {
                        BindingAction::MoveToWorkspace(ws)
                    } else {
                        BindingAction::Custom(format!("{}:{}", action_type, action_data))
                    }
                }
                _ => BindingAction::Custom(format!("{}:{}", action_type, action_data)),
            };
            self.add_key_binding(modifiers, keysym, action);
        }
    }

    /// Get all keyboard bindings
    pub fn get_key_bindings(&self) -> Vec<KeyBinding> {
        self.key_bindings_list.lock().unwrap().clone()
    }

    /// Get all pointer bindings
    pub fn get_pointer_bindings(&self) -> Vec<PointerBinding> {
        self.pointer_bindings_list.lock().unwrap().clone()
    }

    /// Clear all bindings
    pub fn clear(&self) {
        self.key_bindings.lock().unwrap().clear();
        self.pointer_bindings.lock().unwrap().clear();
        self.key_bindings_list.lock().unwrap().clear();
        self.pointer_bindings_list.lock().unwrap().clear();
    }
}

impl std::fmt::Debug for BindingManager {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let config = self.config.lock().unwrap();
        let key_count = self.key_bindings.lock().unwrap().len();
        let pointer_count = self.pointer_bindings.lock().unwrap().len();

        f.debug_struct("BindingManager")
            .field("mod_key", &config.mod_key)
            .field("workspace_count", &config.workspace_count)
            .field("key_bindings_count", &key_count)
            .field("pointer_bindings_count", &pointer_count)
            .finish()
    }
}
