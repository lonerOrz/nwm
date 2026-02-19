//! Tile layout algorithm

use super::{Layout, WindowRect};
use crate::types::Rect;

pub struct Tile {
    master_ratio: f32,
    gap: u32,
}

impl Tile {
    pub fn new() -> Self {
        Self {
            master_ratio: 0.5,
            gap: 4,
        }
    }

    pub fn with_ratio(mut self, ratio: f32) -> Self {
        self.master_ratio = ratio.clamp(0.1, 0.9);
        self
    }

    pub fn with_gap(mut self, gap: u32) -> Self {
        self.gap = gap;
        self
    }
}

impl Default for Tile {
    fn default() -> Self {
        Self::new()
    }
}

impl Layout for Tile {
    fn name(&self) -> &'static str {
        "tile"
    }

    fn layout(&self, windows: &[WindowRect], area: Rect) -> Vec<WindowRect> {
        if windows.is_empty() {
            return vec![];
        }

        let n = windows.len();
        if n == 1 {
            return vec![WindowRect::new(
                area.x + self.gap as i32,
                area.y + self.gap as i32,
                area.width - 2 * self.gap,
                area.height - 2 * self.gap,
                0,
            )];
        }

        let master_count = 1;
        let slave_count = n - master_count;

        let master_width = ((area.width as f32) * self.master_ratio) as u32;
        let slave_width = area.width - master_width;

        let mut results = Vec::with_capacity(n);

        // Master window
        let mw = master_width.saturating_sub(2 * self.gap);
        let mh = area.height.saturating_sub(2 * self.gap);
        results.push(WindowRect::new(
            area.x + self.gap as i32,
            area.y + self.gap as i32,
            mw,
            mh,
            0,
        ));

        // Slave windows
        if slave_count > 0 {
            let slave_count_u32 = slave_count as u32;
            let slave_height =
                (area.height.saturating_sub((slave_count_u32 + 1) * self.gap)) / slave_count_u32;
            let sw = slave_width.saturating_sub(2 * self.gap);
            for i in 0..slave_count {
                let y = area.y + self.gap as i32 + (i as u32 * (slave_height + self.gap)) as i32;
                results.push(WindowRect::new(
                    area.x + master_width as i32 + self.gap as i32,
                    y,
                    sw,
                    slave_height,
                    i + 1,
                ));
            }
        }

        results
    }
}
