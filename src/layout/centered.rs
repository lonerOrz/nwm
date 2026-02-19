//! Centered master layout algorithm

use super::{Layout, WindowRect};
use crate::types::Rect;

pub struct CenteredMaster {
    master_ratio: f32,
    gap: u32,
}

impl CenteredMaster {
    pub fn new() -> Self {
        Self {
            master_ratio: 0.6,
            gap: 4,
        }
    }

    pub fn with_ratio(mut self, ratio: f32) -> Self {
        self.master_ratio = ratio.clamp(0.3, 0.9);
        self
    }

    pub fn with_gap(mut self, gap: u32) -> Self {
        self.gap = gap;
        self
    }
}

impl Default for CenteredMaster {
    fn default() -> Self {
        Self::new()
    }
}

impl Layout for CenteredMaster {
    fn name(&self) -> &'static str {
        "centered"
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

        let master_width = ((area.width as f32) * self.master_ratio) as u32;
        let slave_area_width = area.width - master_width - 3 * self.gap;

        let mut results = Vec::with_capacity(n);

        // Master (centered)
        let mw = master_width.saturating_sub(2 * self.gap);
        let mh = area.height.saturating_sub(2 * self.gap);
        let mx = area.x + (slave_area_width / 2) as i32 + self.gap as i32;
        results.push(WindowRect::new(mx, area.y + self.gap as i32, mw, mh, 0));

        // Slaves (stack on sides)
        let slave_count = n - 1;
        let slave_count_u32 = slave_count as u32;
        let slave_height =
            (area.height.saturating_sub((slave_count_u32 + 1) * self.gap)) / slave_count_u32;

        for i in 0..slave_count {
            let y = area.y + self.gap as i32 + (i as u32 * (slave_height + self.gap)) as i32;
            results.push(WindowRect::new(
                area.x + self.gap as i32,
                y,
                slave_area_width / 2,
                slave_height,
                i + 1,
            ));
        }

        results
    }
}
