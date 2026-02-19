//! Node management for NWM - render list nodes

use crate::types::WindowId;

pub struct Node {
    pub object_id: u32,
    pub window_id: Option<WindowId>,
    pub x: i32,
    pub y: i32,
}

impl Node {
    pub fn new(object_id: u32) -> Self {
        Self {
            object_id,
            window_id: None,
            x: 0,
            y: 0,
        }
    }

    pub fn set_window(&mut self, window_id: WindowId) {
        self.window_id = Some(window_id);
    }

    pub fn set_position(&mut self, x: i32, y: i32) {
        self.x = x;
        self.y = y;
    }
}
