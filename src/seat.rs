//! Seat management for NWM

use crate::protocol::Modifiers;
use crate::types::{SeatId, Vec2};

bitflags::bitflags! {
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub struct SeatCapabilities: u32 {
        const KEYBOARD = 0b0001;
        const POINTER = 0b0010;
        const TOUCH = 0b0100;
    }
}

#[derive(Clone)]
pub struct Seat {
    pub id: SeatId,
    pub name: String,
    pub capabilities: SeatCapabilities,
    pub focused_window: Option<u32>,
    pub cursor_pos: Vec2,
    pub modifier_state: u32,
    pub wl_seat_name: Option<u32>,
    pub removed: bool,
    pub pointer_window: Option<u32>,
    pub layer_shell_seat: Option<u32>,
    pub op_dx: i32,
    pub op_dy: i32,
    pub op_released: bool,
    pub current_modifiers: Modifiers,
}

impl Seat {
    pub fn new(id: SeatId, name: impl Into<String>) -> Self {
        Self {
            id,
            name: name.into(),
            capabilities: SeatCapabilities::empty(),
            focused_window: None,
            cursor_pos: Vec2::new(0, 0),
            modifier_state: 0,
            wl_seat_name: None,
            removed: false,
            pointer_window: None,
            layer_shell_seat: None,
            op_dx: 0,
            op_dy: 0,
            op_released: false,
            current_modifiers: Modifiers::empty(),
        }
    }

    pub fn set_capabilities(&mut self, caps: SeatCapabilities) {
        self.capabilities = caps;
    }

    pub fn has_keyboard(&self) -> bool {
        self.capabilities.contains(SeatCapabilities::KEYBOARD)
    }

    pub fn has_pointer(&self) -> bool {
        self.capabilities.contains(SeatCapabilities::POINTER)
    }

    pub fn set_cursor_position(&mut self, x: i32, y: i32) {
        self.cursor_pos = Vec2::new(x, y);
    }

    pub fn focus_window(&mut self, window: Option<u32>) {
        self.focused_window = window;
    }

    pub fn update_modifiers(&mut self, state: u32) {
        self.modifier_state = state;
    }

    pub fn start_operation(&mut self) {
        self.op_dx = 0;
        self.op_dy = 0;
        self.op_released = false;
    }

    pub fn end_operation(&mut self) {
        self.op_released = true;
    }
}
