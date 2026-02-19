//! Keyboard binding system

use std::collections::HashMap;

/// Modifier keys
bitflags::bitflags! {
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
    pub struct Modifiers: u32 {
        const SHIFT = 0x1;
        const CTRL = 0x4;
        const ALT = 0x8;
        const MOD2 = 0x10;
        const MOD3 = 0x20;
        const MOD4 = 0x40; // Super/Win key
        const MOD5 = 0x80;
    }
}

impl Modifiers {
    pub fn from_xkb(state: u32) -> Self {
        let mut mods = Modifiers::empty();
        if state & 0x1 != 0 {
            mods |= Modifiers::SHIFT;
        }
        if state & 0x4 != 0 {
            mods |= Modifiers::CTRL;
        }
        if state & 0x8 != 0 {
            mods |= Modifiers::ALT;
        }
        if state & 0x10 != 0 {
            mods |= Modifiers::MOD2;
        }
        if state & 0x20 != 0 {
            mods |= Modifiers::MOD3;
        }
        if state & 0x40 != 0 {
            mods |= Modifiers::MOD4;
        }
        if state & 0x80 != 0 {
            mods |= Modifiers::MOD5;
        }
        mods
    }
}

/// Key code
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Key {
    pub code: u32,
    pub modifiers: Modifiers,
}

impl Key {
    pub fn new(code: u32, modifiers: Modifiers) -> Self {
        Self { code, modifiers }
    }
}

/// Binding action
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    Quit,
    Spawn(String),
    CloseWindow,
    FocusNext,
    FocusPrev,
    SwapNext,
    SwapPrev,
    ToggleFullscreen,
    ToggleFloat,
    SwitchWorkspace(u32),
    MoveToWorkspace(u32),
    CycleLayout,
    CycleLayoutReverse,
    IncreaseMaster,
    DecreaseMaster,
    Unknown,
}

impl Action {
    pub fn from_str(s: &str) -> Self {
        match s {
            "quit" => Action::Quit,
            "close" => Action::CloseWindow,
            "focus-next" => Action::FocusNext,
            "focus-prev" => Action::FocusPrev,
            "swap-next" => Action::SwapNext,
            "swap-prev" => Action::SwapPrev,
            "fullscreen" => Action::ToggleFullscreen,
            "float" => Action::ToggleFloat,
            "cycle-layout" => Action::CycleLayout,
            "cycle-layout-reverse" => Action::CycleLayoutReverse,
            "increase-master" => Action::IncreaseMaster,
            "decrease-master" => Action::DecreaseMaster,
            _ if s.starts_with("workspace-") => {
                let num = s["workspace-".len()..].parse().ok();
                num.map(Action::SwitchWorkspace).unwrap_or(Action::Unknown)
            }
            _ if s.starts_with("move-workspace-") => {
                let num = s["move-workspace-".len()..].parse().ok();
                num.map(Action::MoveToWorkspace).unwrap_or(Action::Unknown)
            }
            _ if s.starts_with("spawn ") => Action::Spawn(s["spawn ".len()..].to_string()),
            _ => Action::Unknown,
        }
    }
}

/// Key binding
#[derive(Debug, Clone)]
pub struct Binding {
    pub key: Key,
    pub action: Action,
}

impl Binding {
    pub fn new(key: Key, action: Action) -> Self {
        Self { key, action }
    }
}

/// Binding manager
pub struct BindingManager {
    bindings: Vec<Binding>,
    default_mod: Modifiers,
}

impl BindingManager {
    pub fn new() -> Self {
        let mut manager = Self {
            bindings: Vec::new(),
            default_mod: Modifiers::ALT,
        };
        manager.setup_defaults();
        manager
    }

    fn setup_defaults(&mut self) {
        // Basic keybindings
        self.bindings.push(Binding::new(
            Key::new(0x24, Modifiers::ALT), // Return
            Action::Spawn("foot".to_string()),
        ));
        self.bindings.push(Binding::new(
            Key::new(0x27, Modifiers::ALT), // d
            Action::Spawn("fuzzel".to_string()),
        ));
        self.bindings.push(Binding::new(
            Key::new(0x1c, Modifiers::ALT), // q
            Action::CloseWindow,
        ));
        self.bindings.push(Binding::new(
            Key::new(0x27, Modifiers::ALT), // j
            Action::FocusNext,
        ));
        self.bindings.push(Binding::new(
            Key::new(0x28, Modifiers::ALT), // k
            Action::FocusPrev,
        ));
        self.bindings.push(Binding::new(
            Key::new(0x29, Modifiers::ALT), // l
            Action::SwapNext,
        ));
        self.bindings.push(Binding::new(
            Key::new(0x26, Modifiers::ALT), // h
            Action::SwapPrev,
        ));
        self.bindings.push(Binding::new(
            Key::new(0x31, Modifiers::ALT), // space
            Action::CycleLayout,
        ));
        self.bindings.push(Binding::new(
            Key::new(0x3a, Modifiers::ALT), // f
            Action::ToggleFullscreen,
        ));

        // Workspace bindings (1-9)
        for i in 0..9 {
            self.bindings.push(Binding::new(
                Key::new(0x1a + i, Modifiers::ALT), // 1-9
                Action::SwitchWorkspace(i as u32),
            ));
        }
    }

    pub fn add(&mut self, binding: Binding) {
        self.bindings.push(binding);
    }

    pub fn find(&self, code: u32, modifiers: Modifiers) -> Option<&Action> {
        // First try exact match
        for binding in &self.bindings {
            if binding.key.code == code && binding.key.modifiers == modifiers {
                return Some(&binding.action);
            }
        }
        // Then try with default modifier
        for binding in &self.bindings {
            if binding.key.code == code
                && binding.key.modifiers == (modifiers | self.default_mod)
                && modifiers.contains(self.default_mod)
            {
                return Some(&binding.action);
            }
        }
        None
    }

    pub fn set_default_mod(&mut self, mods: Modifiers) {
        self.default_mod = mods;
    }
}

impl Default for BindingManager {
    fn default() -> Self {
        Self::new()
    }
}
