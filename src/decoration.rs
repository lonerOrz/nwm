//! Window decoration rendering

use crate::types::{Rect, WindowId};

#[derive(Debug, Clone)]
pub struct Decoration {
    pub window_id: WindowId,
    pub rect: Rect,
    pub focused: bool,
    pub border_width: i32,
    pub border_color: [u8; 4],
    pub background_color: [u8; 4],
}

impl Decoration {
    pub fn new(window_id: WindowId) -> Self {
        Self {
            window_id,
            rect: Rect::new(0, 0, 0, 0),
            focused: false,
            border_width: 2,
            border_color: [0x4C, 0x4C, 0x4C, 0xFF],
            background_color: [0x30, 0x30, 0x30, 0xFF],
        }
    }

    pub fn set_focused(&mut self, focused: bool) {
        self.focused = focused;
        if focused {
            self.border_color = [0x52, 0x94, 0xE2, 0xFF];
        } else {
            self.border_color = [0x4C, 0x4C, 0x4C, 0xFF];
        }
    }

    pub fn update_rect(&mut self, rect: Rect) {
        self.rect = rect;
    }

    pub fn outer_rect(&self) -> Rect {
        Rect {
            x: self.rect.x - self.border_width as i32,
            y: self.rect.y - self.border_width as i32,
            width: self.rect.width + 2 * self.border_width as u32,
            height: self.rect.height + 2 * self.border_width as u32,
        }
    }

    pub fn inner_rect(&self) -> Rect {
        self.rect
    }
}

pub struct DecorationManager {
    decorations: Vec<Decoration>,
}

impl DecorationManager {
    pub fn new() -> Self {
        Self {
            decorations: Vec::new(),
        }
    }

    pub fn add_window(&mut self, window_id: WindowId) -> &Decoration {
        self.decorations.push(Decoration::new(window_id));
        self.decorations.last().unwrap()
    }

    pub fn remove_window(&mut self, window_id: WindowId) {
        self.decorations.retain(|d| d.window_id != window_id);
    }

    pub fn get_decoration(&self, window_id: WindowId) -> Option<&Decoration> {
        self.decorations.iter().find(|d| d.window_id == window_id)
    }

    pub fn get_decoration_mut(&mut self, window_id: WindowId) -> Option<&mut Decoration> {
        self.decorations
            .iter_mut()
            .find(|d| d.window_id == window_id)
    }

    pub fn all(&self) -> &[Decoration] {
        &self.decorations
    }
}

impl Default for DecorationManager {
    fn default() -> Self {
        Self::new()
    }
}
