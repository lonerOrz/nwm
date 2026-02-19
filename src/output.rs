//! Output management for NWM

use crate::protocol::Area;
use crate::types::{OutputId, Rect};

#[derive(Clone)]
pub struct Output {
    pub id: OutputId,
    pub name: String,
    pub rect: Rect,
    pub scale: u32,
    pub current_workspace: u32,
    pub focused_window: Option<u32>,
    pub wl_output_name: Option<u32>,
    pub removed: bool,
    pub layer_shell_output: Option<u32>,
}

impl Output {
    pub fn new(id: OutputId, name: impl Into<String>) -> Self {
        Self {
            id,
            name: name.into(),
            rect: Rect::new(0, 0, 1920, 1080),
            scale: 1,
            current_workspace: 0,
            focused_window: None,
            wl_output_name: None,
            removed: false,
            layer_shell_output: None,
        }
    }

    pub fn set_geometry(&mut self, x: i32, y: i32, width: u32, height: u32) {
        self.rect = Rect::new(x, y, width, height);
    }

    pub fn set_scale(&mut self, scale: u32) {
        self.scale = scale.max(1);
    }

    pub fn switch_workspace(&mut self, ws: u32) {
        self.current_workspace = ws;
    }

    pub fn focused_window(&self) -> Option<u32> {
        self.focused_window
    }

    pub fn area(&self) -> Area {
        Area {
            x: self.rect.x,
            y: self.rect.y,
            width: self.rect.width,
            height: self.rect.height,
        }
    }
}
