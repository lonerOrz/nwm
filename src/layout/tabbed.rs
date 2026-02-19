//! Tabbed layout - shows all windows as tabs, only focused visible

use super::{Layout, WindowRect};
use crate::types::Rect;

pub struct Tabbed {
    tab_width: u32,
    gap: u32,
}

impl Tabbed {
    pub fn new() -> Self {
        Self {
            tab_width: 100,
            gap: 0,
        }
    }

    pub fn with_tab_width(mut self, width: u32) -> Self {
        self.tab_width = width;
        self
    }

    pub fn with_gap(mut self, gap: u32) -> Self {
        self.gap = gap;
        self
    }
}

impl Default for Tabbed {
    fn default() -> Self {
        Self::new()
    }
}

impl Layout for Tabbed {
    fn name(&self) -> &'static str {
        "tabbed"
    }

    fn layout(&self, windows: &[WindowRect], area: Rect) -> Vec<WindowRect> {
        if windows.is_empty() {
            return vec![];
        }

        // In tabbed layout, only the focused window is visible
        // Others are hidden (size 0)
        let n = windows.len();

        // Master area (visible window)
        let master = WindowRect::new(
            area.x + self.gap as i32,
            area.y + self.gap as i32,
            area.width.saturating_sub(2 * self.gap),
            area.height.saturating_sub(2 * self.gap),
            0,
        );

        // Return same geometry for all windows (they stack)
        std::iter::repeat(master).take(n).collect()
    }
}
