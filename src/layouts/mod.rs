//! Layout trait and implementations
//!
//! Core Layout trait and various layout algorithms.

use crate::objects::Window;
use crate::protocol::{Area, WindowEdges};

/// Calculated geometry for a window in a layout
#[derive(Debug, Clone)]
pub struct LayoutGeometry {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub tiled_edges: crate::protocol::WindowEdges,
}

/// Core trait for all layouts
pub trait Layout {
    fn name(&self) -> String;
    fn calculate(
        &self,
        windows: &[Window],
        area: Area,
        focused_window: Option<&Window>,
    ) -> Vec<(Window, LayoutGeometry)>;
}

/// Layout direction for split layouts
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum LayoutDirection {
    Horizontal,
    Vertical,
}

/// Helper to apply tiling edges
fn apply_edges(
    base: crate::protocol::WindowEdges,
    is_top: bool,
    is_bottom: bool,
    is_left: bool,
    is_right: bool,
) -> crate::protocol::WindowEdges {
    let mut result = base;
    if is_top {
        result = crate::protocol::WindowEdges(result.0 | crate::protocol::WindowEdges::TOP.0);
    }
    if is_bottom {
        result = crate::protocol::WindowEdges(result.0 | crate::protocol::WindowEdges::BOTTOM.0);
    }
    if is_left {
        result = crate::protocol::WindowEdges(result.0 | crate::protocol::WindowEdges::LEFT.0);
    }
    if is_right {
        result = crate::protocol::WindowEdges(result.0 | crate::protocol::WindowEdges::RIGHT.0);
    }
    result
}

// === Tile Layout ===

/// Tile layout - arranges windows in tiles
#[derive(Debug, Clone)]
pub struct TileLayout {
    main_ratio: f32,
    main_count: usize,
    split_direction: LayoutDirection,
}

impl TileLayout {
    pub fn new() -> Self {
        Self {
            main_ratio: 0.6,
            main_count: 1,
            split_direction: LayoutDirection::Horizontal,
        }
    }

    pub fn with_main_ratio(mut self, ratio: f32) -> Self {
        self.main_ratio = ratio.clamp(0.1, 0.9);
        self
    }

    pub fn with_main_count(mut self, count: usize) -> Self {
        self.main_count = count.max(1);
        self
    }

    pub fn with_split_direction(mut self, direction: LayoutDirection) -> Self {
        self.split_direction = direction;
        self
    }
}

impl Default for TileLayout {
    fn default() -> Self {
        Self::new()
    }
}

impl Layout for TileLayout {
    fn name(&self) -> String {
        "tile".to_string()
    }

    fn calculate(
        &self,
        windows: &[Window],
        area: Area,
        _focused_window: Option<&Window>,
    ) -> Vec<(Window, LayoutGeometry)> {
        if windows.is_empty() {
            return vec![];
        }

        let mut results = Vec::new();

        // Filter out floating windows
        let tiled_windows: Vec<_> = windows
            .iter()
            .filter(|w| !w.is_floating && !w.is_fullscreen)
            .cloned()
            .collect();

        if tiled_windows.is_empty() {
            return windows
                .iter()
                .map(|w| {
                    (
                        w.clone(),
                        LayoutGeometry {
                            x: w.x,
                            y: w.y,
                            width: w.width,
                            height: w.height,
                            tiled_edges: crate::protocol::WindowEdges::NONE,
                        },
                    )
                })
                .collect();
        }

        let tiled_count = tiled_windows.len();

        if tiled_count == 1 {
            let window = tiled_windows[0].clone();
            results.push((
                window,
                LayoutGeometry {
                    x: area.x,
                    y: area.y,
                    width: area.width,
                    height: area.height,
                    tiled_edges: crate::protocol::WindowEdges::TOP
                        | crate::protocol::WindowEdges::BOTTOM
                        | crate::protocol::WindowEdges::LEFT
                        | crate::protocol::WindowEdges::RIGHT,
                },
            ));
        } else {
            let main_count = self.main_count.min(tiled_count - 1);
            let other_count = tiled_count - main_count;

            let (main_area, other_area) = match self.split_direction {
                LayoutDirection::Horizontal => {
                    let main_width = (area.width as f32 * self.main_ratio) as i32;
                    (
                        Area::new(area.x, area.y, main_width, area.height),
                        Area::new(
                            area.x + main_width,
                            area.y,
                            area.width - main_width,
                            area.height,
                        ),
                    )
                }
                LayoutDirection::Vertical => {
                    let main_height = (area.height as f32 * self.main_ratio) as i32;
                    (
                        Area::new(area.x, area.y, area.width, main_height),
                        Area::new(
                            area.x,
                            area.y + main_height,
                            area.width,
                            area.height - main_height,
                        ),
                    )
                }
            };

            // Layout main windows
            let main_windows: Vec<_> = tiled_windows[..main_count].to_vec();
            if !main_windows.is_empty() {
                let main_per_window = if self.split_direction == LayoutDirection::Horizontal {
                    main_area.height / main_windows.len() as i32
                } else {
                    main_area.width / main_windows.len() as i32
                };

                for (i, window) in main_windows.iter().enumerate() {
                    let (x, y, width, height) = match self.split_direction {
                        LayoutDirection::Horizontal => (
                            main_area.x,
                            main_area.y + i as i32 * main_per_window,
                            main_area.width,
                            main_per_window,
                        ),
                        LayoutDirection::Vertical => (
                            main_area.x + i as i32 * main_per_window,
                            main_area.y,
                            main_per_window,
                            main_area.height,
                        ),
                    };

                    let is_first = i == 0;
                    let is_last = i == main_windows.len() - 1;

                    results.push((
                        window.clone(),
                        LayoutGeometry {
                            x,
                            y,
                            width,
                            height,
                            tiled_edges: apply_edges(
                                crate::protocol::WindowEdges::NONE,
                                is_first,
                                is_last,
                                true,
                                true,
                            ),
                        },
                    ));
                }
            }

            // Layout other windows
            let other_windows: Vec<_> = tiled_windows[main_count..].to_vec();
            if !other_windows.is_empty() {
                let other_per_window = if self.split_direction == LayoutDirection::Horizontal {
                    other_area.height / other_windows.len() as i32
                } else {
                    other_area.width / other_windows.len() as i32
                };

                for (i, window) in other_windows.iter().enumerate() {
                    let (x, y, width, height) = match self.split_direction {
                        LayoutDirection::Horizontal => (
                            other_area.x,
                            other_area.y + i as i32 * other_per_window,
                            other_area.width,
                            other_per_window,
                        ),
                        LayoutDirection::Vertical => (
                            other_area.x + i as i32 * other_per_window,
                            other_area.y,
                            other_per_window,
                            other_area.height,
                        ),
                    };

                    let is_first = i == 0;
                    let is_last = i == other_windows.len() - 1;

                    results.push((
                        window.clone(),
                        LayoutGeometry {
                            x,
                            y,
                            width,
                            height,
                            tiled_edges: apply_edges(
                                crate::protocol::WindowEdges::NONE,
                                is_first,
                                is_last,
                                true,
                                true,
                            ),
                        },
                    ));
                }
            }
        }

        // Add floating/fullscreen windows unchanged
        for window in windows {
            if window.is_floating || window.is_fullscreen {
                results.push((
                    window.clone(),
                    LayoutGeometry {
                        x: window.x,
                        y: window.y,
                        width: window.width,
                        height: window.height,
                        tiled_edges: crate::protocol::WindowEdges::NONE,
                    },
                ));
            }
        }

        results
    }
}

// === Grid Layout ===

/// Grid layout - arranges windows in a uniform grid
#[derive(Debug, Clone)]
pub struct GridLayout {
    columns: usize,
    margin_x: i32,
    margin_y: i32,
}

impl GridLayout {
    pub fn new() -> Self {
        Self {
            columns: 0,
            margin_x: 0,
            margin_y: 0,
        }
    }

    pub fn with_columns(mut self, columns: usize) -> Self {
        self.columns = columns;
        self
    }

    pub fn with_margins(mut self, x: i32, y: i32) -> Self {
        self.margin_x = x;
        self.margin_y = y;
        self
    }
}

impl Default for GridLayout {
    fn default() -> Self {
        Self::new()
    }
}

impl Layout for GridLayout {
    fn name(&self) -> String {
        "grid".to_string()
    }

    fn calculate(
        &self,
        windows: &[Window],
        area: Area,
        _focused_window: Option<&Window>,
    ) -> Vec<(Window, LayoutGeometry)> {
        let tiled_windows: Vec<_> = windows
            .iter()
            .filter(|w| !w.is_floating && !w.is_fullscreen)
            .cloned()
            .collect();

        if tiled_windows.is_empty() {
            return windows
                .iter()
                .map(|w| {
                    (
                        w.clone(),
                        LayoutGeometry {
                            x: w.x,
                            y: w.y,
                            width: w.width,
                            height: w.height,
                            tiled_edges: crate::protocol::WindowEdges::NONE,
                        },
                    )
                })
                .collect();
        }

        let tiled_windows: Vec<_> = windows
            .iter()
            .filter(|w| !w.is_floating && !w.is_fullscreen)
            .cloned()
            .collect();

        let count = tiled_windows.len();
        let cols = if self.columns > 0 {
            self.columns
        } else {
            (count as f64).sqrt().ceil() as usize
        };
        let rows = (count as f64 / cols as f64).ceil() as usize;

        let cell_width = (area.width - self.margin_x * 2) / cols as i32;
        let cell_height = (area.height - self.margin_y * 2) / rows as i32;

        let mut results = Vec::new();

        for (i, window) in tiled_windows.iter().enumerate() {
            let col = i % cols;
            let row = i / cols;

            let x = area.x + self.margin_x + col as i32 * cell_width;
            let y = area.y + self.margin_y + row as i32 * cell_height;

            let is_top = row == 0;
            let is_bottom = row == rows - 1 || (row == rows - 2 && i + cols >= count);
            let is_left = col == 0;
            let is_right = col == cols - 1 || (col == cols - 2 && i + 1 >= count && i % cols == 0);

            results.push((
                window.clone(),
                LayoutGeometry {
                    x,
                    y,
                    width: cell_width,
                    height: cell_height,
                    tiled_edges: apply_edges(
                        crate::protocol::WindowEdges::NONE,
                        is_top,
                        is_bottom,
                        is_left,
                        is_right,
                    ),
                },
            ));
        }

        // Add floating/fullscreen windows unchanged
        for window in windows {
            if window.is_floating || window.is_fullscreen {
                results.push((
                    window.clone(),
                    LayoutGeometry {
                        x: window.x,
                        y: window.y,
                        width: window.width,
                        height: window.height,
                        tiled_edges: crate::protocol::WindowEdges::NONE,
                    },
                ));
            }
        }

        results
    }
}

// === Monocle Layout ===

/// Monocle layout - full-screen single window (others are hidden)
#[derive(Debug, Clone)]
pub struct MonocleLayout {
    show_borders: bool,
}

impl MonocleLayout {
    pub fn new() -> Self {
        Self {
            show_borders: false,
        }
    }

    pub fn with_borders(mut self, show: bool) -> Self {
        self.show_borders = show;
        self
    }
}

impl Default for MonocleLayout {
    fn default() -> Self {
        Self::new()
    }
}

impl Layout for MonocleLayout {
    fn name(&self) -> String {
        "monocle".to_string()
    }

    fn calculate(
        &self,
        windows: &[Window],
        area: Area,
        _focused_window: Option<&Window>,
    ) -> Vec<(Window, LayoutGeometry)> {
        let tiled_windows: Vec<_> = windows
            .iter()
            .filter(|w| !w.is_floating && !w.is_fullscreen)
            .cloned()
            .collect();

        if tiled_windows.is_empty() {
            return windows
                .iter()
                .map(|w| {
                    (
                        w.clone(),
                        LayoutGeometry {
                            x: w.x,
                            y: w.y,
                            width: w.width,
                            height: w.height,
                            tiled_edges: crate::protocol::WindowEdges::NONE,
                        },
                    )
                })
                .collect();
        }

        let mut results = Vec::new();

        // All windows get full area (only focused is visible)
        for window in tiled_windows.iter() {
            results.push((
                window.clone(),
                LayoutGeometry {
                    x: area.x,
                    y: area.y,
                    width: area.width,
                    height: area.height,
                    tiled_edges: crate::protocol::WindowEdges::TOP
                        | crate::protocol::WindowEdges::BOTTOM
                        | crate::protocol::WindowEdges::LEFT
                        | crate::protocol::WindowEdges::RIGHT,
                },
            ));
        }

        // Add floating/fullscreen windows unchanged
        for window in windows {
            if window.is_floating || window.is_fullscreen {
                results.push((
                    window.clone(),
                    LayoutGeometry {
                        x: window.x,
                        y: window.y,
                        width: window.width,
                        height: window.height,
                        tiled_edges: crate::protocol::WindowEdges::NONE,
                    },
                ));
            }
        }

        results
    }
}

// === Three Column Layout ===

/// Three column layout - main pane + two side columns
#[derive(Debug, Clone)]
pub struct ThreeColumnLayout {
    main_ratio: f32,
    left_ratio: f32,
    gap: i32,
}

impl ThreeColumnLayout {
    pub fn new() -> Self {
        Self {
            main_ratio: 0.6,
            left_ratio: 0.2,
            gap: 0,
        }
    }
}

impl Default for ThreeColumnLayout {
    fn default() -> Self {
        Self::new()
    }
}

impl Layout for ThreeColumnLayout {
    fn name(&self) -> String {
        "three-column".to_string()
    }

    fn calculate(
        &self,
        windows: &[Window],
        area: Area,
        _focused_window: Option<&Window>,
    ) -> Vec<(Window, LayoutGeometry)> {
        let tiled_windows: Vec<_> = windows
            .iter()
            .filter(|w| !w.is_floating && !w.is_fullscreen)
            .cloned()
            .collect();

        if tiled_windows.is_empty() {
            return windows
                .iter()
                .map(|w| {
                    (
                        w.clone(),
                        LayoutGeometry {
                            x: w.x,
                            y: w.y,
                            width: w.width,
                            height: w.height,
                            tiled_edges: crate::protocol::WindowEdges::NONE,
                        },
                    )
                })
                .collect();
        }

        let left_width = (area.width as f32 * self.left_ratio) as i32;
        let right_width = (area.width as f32 * (1.0 - self.left_ratio - self.main_ratio)) as i32;
        let main_width = area.width - left_width - right_width - self.gap * 2;

        let left_area = Area::new(area.x, area.y, left_width, area.height);
        let main_area = Area::new(
            area.x + left_width + self.gap,
            area.y,
            main_width,
            area.height,
        );
        let right_area = Area::new(
            area.x + left_width + main_width + self.gap * 2,
            area.y,
            right_width,
            area.height,
        );

        let mut results = Vec::new();

        // Divide windows into three groups
        let count = tiled_windows.len();
        let third = (count + 2) / 3;

        let left_windows = &tiled_windows[..third.min(count)];
        let main_windows = &tiled_windows[third.min(count)..(third * 2).min(count)];
        let right_windows = &tiled_windows[(third * 2).min(count)..];

        // Layout left column
        for (i, window) in left_windows.iter().enumerate() {
            let height = left_area.height / left_windows.len() as i32;
            results.push((
                window.clone(),
                LayoutGeometry {
                    x: left_area.x,
                    y: left_area.y + i as i32 * height,
                    width: left_area.width,
                    height,
                    tiled_edges: apply_edges(
                        crate::protocol::WindowEdges::NONE,
                        i == 0,
                        i == left_windows.len() - 1,
                        true,
                        true,
                    ),
                },
            ));
        }

        // Layout main pane
        for (i, window) in main_windows.iter().enumerate() {
            let height = main_area.height / main_windows.len() as i32;
            results.push((
                window.clone(),
                LayoutGeometry {
                    x: main_area.x,
                    y: main_area.y + i as i32 * height,
                    width: main_area.width,
                    height,
                    tiled_edges: apply_edges(
                        crate::protocol::WindowEdges::NONE,
                        i == 0,
                        i == main_windows.len() - 1,
                        true,
                        true,
                    ),
                },
            ));
        }

        // Layout right column
        for (i, window) in right_windows.iter().enumerate() {
            let height = right_area.height / right_windows.len() as i32;
            results.push((
                window.clone(),
                LayoutGeometry {
                    x: right_area.x,
                    y: right_area.y + i as i32 * height,
                    width: right_area.width,
                    height,
                    tiled_edges: apply_edges(
                        crate::protocol::WindowEdges::NONE,
                        i == 0,
                        i == right_windows.len() - 1,
                        true,
                        true,
                    ),
                },
            ));
        }

        // Add floating/fullscreen windows unchanged
        for window in windows {
            if window.is_floating || window.is_fullscreen {
                results.push((
                    window.clone(),
                    LayoutGeometry {
                        x: window.x,
                        y: window.y,
                        width: window.width,
                        height: window.height,
                        tiled_edges: crate::protocol::WindowEdges::NONE,
                    },
                ));
            }
        }

        results
    }
}

// ============================================
// Centered Master Layout
// ============================================

/// Centered master layout - master windows centered with stacks on both sides
#[derive(Debug, Clone)]
pub struct CenteredMasterLayout {
    master_count: usize,
    master_ratio: f32,
    gap: i32,
}

impl CenteredMasterLayout {
    pub fn new() -> Self {
        Self {
            master_count: 1,
            master_ratio: 0.5,
            gap: 4,
        }
    }

    pub fn with_master_count(mut self, count: usize) -> Self {
        self.master_count = count.max(1);
        self
    }

    pub fn with_master_ratio(mut self, ratio: f32) -> Self {
        self.master_ratio = ratio.clamp(0.3, 0.7);
        self
    }

    pub fn with_gap(mut self, gap: i32) -> Self {
        self.gap = gap;
        self
    }
}

impl Default for CenteredMasterLayout {
    fn default() -> Self {
        Self::new()
    }
}

impl Layout for CenteredMasterLayout {
    fn name(&self) -> String {
        "centered-master".to_string()
    }

    fn calculate(
        &self,
        windows: &[Window],
        area: Area,
        _focused_window: Option<&Window>,
    ) -> Vec<(Window, LayoutGeometry)> {
        let tiled_windows: Vec<_> = windows
            .iter()
            .filter(|w| !w.is_floating && !w.is_fullscreen)
            .cloned()
            .collect();

        if tiled_windows.is_empty() {
            return windows
                .iter()
                .map(|w| {
                    (
                        w.clone(),
                        LayoutGeometry {
                            x: w.x,
                            y: w.y,
                            width: w.width,
                            height: w.height,
                            tiled_edges: WindowEdges::NONE,
                        },
                    )
                })
                .collect();
        }

        let mut results = Vec::new();
        let n = tiled_windows.len();
        let master_n = self.master_count.min(n);
        let stack_n = n - master_n;

        // Apply gap to area
        let usable = Area::new(
            area.x + self.gap,
            area.y + self.gap,
            area.width - 2 * self.gap,
            area.height - 2 * self.gap,
        );

        if stack_n == 0 {
            // Only master windows - center them
            let master_width = (usable.width as f32 * self.master_ratio) as i32;
            let master_x = usable.x + (usable.width - master_width) / 2;
            let master_height =
                (usable.height - (master_n - 1) as i32 * self.gap) / master_n as i32;

            for (i, window) in tiled_windows.iter().enumerate() {
                let y = usable.y + i as i32 * (master_height + self.gap);
                results.push((
                    window.clone(),
                    LayoutGeometry {
                        x: master_x,
                        y,
                        width: master_width,
                        height: master_height,
                        tiled_edges: WindowEdges::TOP
                            | WindowEdges::BOTTOM
                            | WindowEdges::LEFT
                            | WindowEdges::RIGHT,
                    },
                ));
            }
        } else {
            // Master in center, stack split on sides
            let master_width = (usable.width as f32 * self.master_ratio) as i32;
            let side_width = (usable.width - master_width - 2 * self.gap) / 2;
            let master_x = usable.x + side_width + self.gap;

            // Master windows
            let master_height =
                (usable.height - (master_n - 1) as i32 * self.gap) / master_n as i32;
            for (i, window) in tiled_windows[..master_n].iter().enumerate() {
                let y = usable.y + i as i32 * (master_height + self.gap);
                results.push((
                    window.clone(),
                    LayoutGeometry {
                        x: master_x,
                        y,
                        width: master_width,
                        height: master_height,
                        tiled_edges: WindowEdges::TOP | WindowEdges::BOTTOM,
                    },
                ));
            }

            // Split stack between left and right
            let left_n = stack_n / 2;
            let right_n = stack_n - left_n;

            // Left stack
            if left_n > 0 {
                let left_height = (usable.height - (left_n - 1) as i32 * self.gap) / left_n as i32;
                for (i, window) in tiled_windows[master_n..master_n + left_n]
                    .iter()
                    .enumerate()
                {
                    let y = usable.y + i as i32 * (left_height + self.gap);
                    let mut edges = WindowEdges::LEFT;
                    if i == 0 {
                        edges = edges | WindowEdges::TOP;
                    }
                    if i == left_n - 1 {
                        edges = edges | WindowEdges::BOTTOM;
                    }
                    results.push((
                        window.clone(),
                        LayoutGeometry {
                            x: usable.x,
                            y,
                            width: side_width,
                            height: left_height,
                            tiled_edges: edges,
                        },
                    ));
                }
            }

            // Right stack
            if right_n > 0 {
                let right_x = master_x + master_width + self.gap;
                let right_height =
                    (usable.height - (right_n - 1) as i32 * self.gap) / right_n as i32;
                for (i, window) in tiled_windows[master_n + left_n..].iter().enumerate() {
                    let y = usable.y + i as i32 * (right_height + self.gap);
                    let mut edges = WindowEdges::RIGHT;
                    if i == 0 {
                        edges = edges | WindowEdges::TOP;
                    }
                    if i == right_n - 1 {
                        edges = edges | WindowEdges::BOTTOM;
                    }
                    results.push((
                        window.clone(),
                        LayoutGeometry {
                            x: right_x,
                            y,
                            width: side_width,
                            height: right_height,
                            tiled_edges: edges,
                        },
                    ));
                }
            }
        }

        // Add floating/fullscreen windows unchanged
        for window in windows {
            if window.is_floating || window.is_fullscreen {
                results.push((
                    window.clone(),
                    LayoutGeometry {
                        x: window.x,
                        y: window.y,
                        width: window.width,
                        height: window.height,
                        tiled_edges: WindowEdges::NONE,
                    },
                ));
            }
        }

        results
    }
}

// ============================================
// Tabbed Layout
// ============================================

/// Tabbed layout - all windows as tabs with focused window visible
#[derive(Debug, Clone)]
pub struct TabbedLayout {
    gap: i32,
    tab_width: i32,
}

impl TabbedLayout {
    pub fn new() -> Self {
        Self {
            gap: 0,
            tab_width: 100, // Default tab width
        }
    }

    pub fn with_gap(mut self, gap: i32) -> Self {
        self.gap = gap;
        self
    }

    pub fn with_tab_width(mut self, width: i32) -> Self {
        self.tab_width = width;
        self
    }
}

impl Default for TabbedLayout {
    fn default() -> Self {
        Self::new()
    }
}

impl Layout for TabbedLayout {
    fn name(&self) -> String {
        "tabbed".to_string()
    }

    fn calculate(
        &self,
        windows: &[Window],
        area: Area,
        focused_window: Option<&Window>,
    ) -> Vec<(Window, LayoutGeometry)> {
        let tiled_windows: Vec<_> = windows
            .iter()
            .filter(|w| !w.is_floating && !w.is_fullscreen)
            .cloned()
            .collect();

        if tiled_windows.is_empty() {
            return windows
                .iter()
                .map(|w| {
                    (
                        w.clone(),
                        LayoutGeometry {
                            x: w.x,
                            y: w.y,
                            width: w.width,
                            height: w.height,
                            tiled_edges: WindowEdges::NONE,
                        },
                    )
                })
                .collect();
        }

        let mut results = Vec::new();

        // Reserve space for vertical tab bar on left
        let usable = Area::new(
            area.x + self.gap + self.tab_width,
            area.y + self.gap,
            area.width - 2 * self.gap - self.tab_width,
            area.height - 2 * self.gap,
        );

        // All windows get the same geometry (only focused is visible)
        let geometry = LayoutGeometry {
            x: usable.x,
            y: usable.y,
            width: usable.width,
            height: usable.height,
            tiled_edges: WindowEdges::TOP
                | WindowEdges::BOTTOM
                | WindowEdges::LEFT
                | WindowEdges::RIGHT,
        };

        // Add unfocused windows first
        for window in &tiled_windows {
            if Some(window) != focused_window {
                results.push((window.clone(), geometry.clone()));
            }
        }

        // Add focused window last so it appears on top
        if let Some(fw) = focused_window {
            if tiled_windows.contains(&fw) {
                results.push((fw.clone(), geometry));
            }
        }

        // Add floating/fullscreen windows unchanged
        for window in windows {
            if window.is_floating || window.is_fullscreen {
                results.push((
                    window.clone(),
                    LayoutGeometry {
                        x: window.x,
                        y: window.y,
                        width: window.width,
                        height: window.height,
                        tiled_edges: WindowEdges::NONE,
                    },
                ));
            }
        }

        results
    }
}
