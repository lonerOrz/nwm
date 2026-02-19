//! Three column layout algorithm

use super::{Layout, WindowRect};
use crate::types::Rect;

pub struct ThreeCol {
    ratio_left: f32,
    ratio_right: f32,
    gap: u32,
}

impl ThreeCol {
    pub fn new() -> Self {
        Self {
            ratio_left: 0.3,
            ratio_right: 0.3,
            gap: 4,
        }
    }

    pub fn with_ratios(mut self, left: f32, right: f32) -> Self {
        self.ratio_left = left.clamp(0.1, 0.4);
        self.ratio_right = right.clamp(0.1, 0.4);
        self
    }

    pub fn with_gap(mut self, gap: u32) -> Self {
        self.gap = gap;
        self
    }
}

impl Default for ThreeCol {
    fn default() -> Self {
        Self::new()
    }
}

impl Layout for ThreeCol {
    fn name(&self) -> &'static str {
        "three-col"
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

        let left_width = ((area.width as f32) * self.ratio_left) as u32;
        let right_width = ((area.width as f32) * self.ratio_right) as u32;
        let center_width = area
            .width
            .saturating_sub(left_width + right_width + 3 * self.gap);

        let mut results = Vec::with_capacity(n);

        // Master (center)
        let cw = center_width.saturating_sub(2 * self.gap);
        let h = area.height.saturating_sub(2 * self.gap);
        results.push(WindowRect::new(
            area.x + left_width as i32 + 2 * self.gap as i32,
            area.y + self.gap as i32,
            cw,
            h,
            0,
        ));

        // Left column
        if n >= 2 {
            let left_rows = (n - 1).min(2);
            let left_rows_u32 = left_rows as u32;
            let lh = (area.height.saturating_sub((left_rows_u32 + 1) * self.gap)) / left_rows_u32;
            let lw = left_width.saturating_sub(2 * self.gap);
            for i in 0..left_rows {
                let y = area.y + self.gap as i32 + (i as u32 * (lh + self.gap)) as i32;
                results.push(WindowRect::new(area.x + self.gap as i32, y, lw, lh, 1 + i));
            }
        }

        // Right column
        if n > 2 {
            let right_rows = n.saturating_sub(2);
            if right_rows > 0 {
                let rh = (area
                    .height
                    .saturating_sub((right_rows as u32 + 1) * self.gap))
                    / right_rows as u32;
                let rw = right_width.saturating_sub(2 * self.gap);
                for i in 0..right_rows {
                    let y = area.y + self.gap as i32 + (i as u32 * (rh + self.gap)) as i32;
                    results.push(WindowRect::new(
                        area.x + left_width as i32 + center_width as i32 + 3 * self.gap as i32,
                        y,
                        rw,
                        rh,
                        2 + i,
                    ));
                }
            }
        }

        results
    }
}
