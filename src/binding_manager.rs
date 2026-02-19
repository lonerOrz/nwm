//! Binding manager - handles keyboard and pointer bindings

use std::collections::HashMap;

use crate::protocol::Modifiers;

pub type BindingCallback = Box<dyn Fn() + Send + Sync>;

#[derive(Debug, Clone, Hash, PartialEq, Eq)]
pub struct KeyBinding {
    pub keysym: u32,
    pub modifiers: Modifiers,
}

#[derive(Debug, Clone, Hash, PartialEq, Eq)]
pub struct PointerBinding {
    pub button: u32,
    pub modifiers: Modifiers,
}

pub enum BindingMode {
    Normal,
    Resize,
    Move,
    Scroll,
}

pub struct BindingManager {
    key_bindings: HashMap<KeyBinding, BindingCallback>,
    pointer_bindings: HashMap<PointerBinding, BindingCallback>,
    current_mode: BindingMode,
}

impl BindingManager {
    pub fn new() -> Self {
        Self {
            key_bindings: HashMap::new(),
            pointer_bindings: HashMap::new(),
            current_mode: BindingMode::Normal,
        }
    }

    pub fn add_key_binding(
        &mut self,
        keysym: u32,
        modifiers: Modifiers,
        callback: BindingCallback,
    ) {
        let binding = KeyBinding { keysym, modifiers };
        self.key_bindings.insert(binding, callback);
    }

    pub fn add_pointer_binding(
        &mut self,
        button: u32,
        modifiers: Modifiers,
        callback: BindingCallback,
    ) {
        let binding = PointerBinding { button, modifiers };
        self.pointer_bindings.insert(binding, callback);
    }

    pub fn handle_key(&self, keysym: u32, modifiers: Modifiers) -> bool {
        let binding = KeyBinding { keysym, modifiers };
        if let Some(callback) = self.key_bindings.get(&binding) {
            callback();
            return true;
        }
        false
    }

    pub fn handle_pointer(&self, button: u32, modifiers: Modifiers) -> bool {
        let binding = PointerBinding { button, modifiers };
        if let Some(callback) = self.pointer_bindings.get(&binding) {
            callback();
            return true;
        }
        false
    }

    pub fn set_mode(&mut self, mode: BindingMode) {
        self.current_mode = mode;
    }

    pub fn get_mode(&self) -> &BindingMode {
        &self.current_mode
    }

    pub fn setup_default_bindings(&mut self) {
        // Example: Alt+Shift+q to quit
        let quit_mods = Modifiers::ALT | Modifiers::SHIFT;
        self.add_key_binding(
            0x71,
            quit_mods,
            Box::new(|| {
                log::info!("Quit binding triggered");
                std::process::exit(0);
            }),
        );

        // Example: Alt+j to focus next window
        let focus_mods = Modifiers::ALT;
        self.add_key_binding(
            0x6a,
            focus_mods,
            Box::new(|| {
                log::debug!("Focus next window");
            }),
        );

        // Example: Alt+Shift+j to swap windows
        let swap_mods = Modifiers::ALT | Modifiers::SHIFT;
        self.add_key_binding(
            0x6a,
            swap_mods,
            Box::new(|| {
                log::debug!("Swap windows");
            }),
        );
    }
}

impl Default for BindingManager {
    fn default() -> Self {
        Self::new()
    }
}

// XKB keysym constants
pub mod xkb {
    pub const KEY_ESCAPE: u32 = 0xff1b;
    pub const KEY_RETURN: u32 = 0xff0d;
    pub const KEY_TAB: u32 = 0xff09;
    pub const KEY_BACKSPACE: u32 = 0xff08;
    pub const KEY_SPACE: u32 = 0x20;

    pub const KEY_LEFT: u32 = 0xff51;
    pub const KEY_UP: u32 = 0xff52;
    pub const KEY_RIGHT: u32 = 0xff53;
    pub const KEY_DOWN: u32 = 0xff54;
    pub const KEY_HOME: u32 = 0xff50;
    pub const KEY_END: u32 = 0xff57;
    pub const KEY_PAGEUP: u32 = 0xff55;
    pub const KEY_PAGEDOWN: u32 = 0xff56;

    pub const KEY_F1: u32 = 0xffbe;
    pub const KEY_F2: u32 = 0xffbf;
    pub const KEY_F3: u32 = 0xffc0;
    pub const KEY_F4: u32 = 0xffc1;
    pub const KEY_F5: u32 = 0xffc2;
    pub const KEY_F6: u32 = 0xffc3;
    pub const KEY_F7: u32 = 0xffc4;
    pub const KEY_F8: u32 = 0xffc5;
    pub const KEY_F9: u32 = 0xffc6;
    pub const KEY_F10: u32 = 0xffc7;
    pub const KEY_F11: u32 = 0xffc8;
    pub const KEY_F12: u32 = 0xffc9;

    // Numbers
    pub const KEY_1: u32 = 0x31;
    pub const KEY_2: u32 = 0x32;
    pub const KEY_3: u32 = 0x33;
    pub const KEY_4: u32 = 0x34;
    pub const KEY_5: u32 = 0x35;

    // Letters
    pub const KEY_A: u32 = 0x61;
    pub const KEY_B: u32 = 0x62;
    pub const KEY_C: u32 = 0x63;
    pub const KEY_D: u32 = 0x64;
    pub const KEY_E: u32 = 0x65;
    pub const KEY_F: u32 = 0x66;
    pub const KEY_G: u32 = 0x67;
    pub const KEY_H: u32 = 0x68;
    pub const KEY_I: u32 = 0x69;
    pub const KEY_J: u32 = 0x6a;
    pub const KEY_K: u32 = 0x6b;
    pub const KEY_L: u32 = 0x6c;
    pub const KEY_M: u32 = 0x6d;
    pub const KEY_N: u32 = 0x6e;
    pub const KEY_O: u32 = 0x6f;
    pub const KEY_P: u32 = 0x70;
    pub const KEY_Q: u32 = 0x71;
    pub const KEY_R: u32 = 0x72;
    pub const KEY_S: u32 = 0x73;
    pub const KEY_T: u32 = 0x74;
    pub const KEY_U: u32 = 0x75;
    pub const KEY_V: u32 = 0x76;
    pub const KEY_W: u32 = 0x77;
    pub const KEY_X: u32 = 0x78;
    pub const KEY_Y: u32 = 0x79;
    pub const KEY_Z: u32 = 0x7a;
}

// Mouse button constants
pub mod btn {
    pub const LEFT: u32 = 0x110;
    pub const MIDDLE: u32 = 0x112;
    pub const RIGHT: u32 = 0x111;
    pub const SCROLL_UP: u32 = 0x4;
    pub const SCROLL_DOWN: u32 = 0x5;
    pub const SCROLL_LEFT: u32 = 0x6;
    pub const SCROLL_RIGHT: u32 = 0x7;
}
