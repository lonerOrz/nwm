//! Grid layout algorithm

use super::{Layout, WindowRect};
use crate::types::Rect;

pub struct Grid {
    gap: u32,
}

impl Grid {
    pub fn new() -> Self {
        Self { gap: 4 }
    }

    pub fn with_gap(mut self, gap: u32) -> Self {
        self.gap = gap;
        self
    }
}

impl Default for Grid {
    fn default() -> Self {
        Self::new()
    }
}

impl Layout for Grid {
    fn name(&self) -> &'static str {
        "grid"
    }

    fn layout(&self, windows: &[WindowRect], area: Rect) -> Vec<WindowRect> {
        if windows.is_empty() {
            return vec![];
        }

        let n = windows.len();
        let cols = (n as f32).sqrt().ceil() as u32;
        let rows = ((n as u32) + cols - 1) / cols;

        let cell_width = (area.width.saturating_sub((cols + 1) * self.gap)) / cols;
        let cell_height = (area.height.saturating_sub((rows + 1) * self.gap)) / rows;

        (0..n)
            .map(|i| {
                let col = (i as u32) % cols;
                let row = (i as u32) / cols;
                let x = area.x + self.gap as i32 + (col * (cell_width + self.gap)) as i32;
                let y = area.y + self.gap as i32 + (row * (cell_height + self.gap)) as i32;
                WindowRect::new(x, y, cell_width, cell_height, i)
            })
            .collect()
    }
}
