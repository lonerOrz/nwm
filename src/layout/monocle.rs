//! Monocle layout algorithm (all windows fullscreen)

use super::{Layout, WindowRect};
use crate::types::Rect;

pub struct Monocle;

impl Monocle {
    pub fn new() -> Self {
        Self
    }
}

impl Default for Monocle {
    fn default() -> Self {
        Self::new()
    }
}

impl Layout for Monocle {
    fn name(&self) -> &'static str {
        "monocle"
    }

    fn layout(&self, windows: &[WindowRect], area: Rect) -> Vec<WindowRect> {
        if windows.is_empty() {
            return vec![];
        }

        vec![WindowRect::new(area.x, area.y, area.width, area.height, 0)]
    }
}
