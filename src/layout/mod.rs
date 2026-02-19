//! Layout system for NWM
//!
//! Provides tile-based window layout algorithms.

mod centered;
mod grid;
mod monocle;
mod tabbed;
mod three_col;
mod tile;

pub use centered::CenteredMaster;
pub use grid::Grid;
pub use monocle::Monocle;
pub use tabbed::Tabbed;
pub use three_col::ThreeCol;
pub use tile::Tile;

use crate::types::{LayoutMode, Rect};

pub trait Layout: Send + Sync {
    fn name(&self) -> &'static str;
    fn layout(&self, windows: &[WindowRect], area: Rect) -> Vec<WindowRect>;
}

#[derive(Debug, Clone, Copy)]
pub struct WindowRect {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub idx: usize,
}

impl WindowRect {
    pub fn new(x: i32, y: i32, width: u32, height: u32, idx: usize) -> Self {
        Self {
            x,
            y,
            width,
            height,
            idx,
        }
    }

    pub fn rect(&self) -> Rect {
        Rect::new(self.x, self.y, self.width, self.height)
    }
}

pub enum Layouts {
    Tile(Tile),
    Grid(Grid),
    Monocle(Monocle),
    ThreeCol(ThreeCol),
    CenteredMaster(CenteredMaster),
    Tabbed(Tabbed),
}

impl Layouts {
    pub fn from_mode(mode: LayoutMode) -> Self {
        match mode {
            LayoutMode::Tile => Layouts::Tile(Tile::new()),
            LayoutMode::Grid => Layouts::Grid(Grid::new()),
            LayoutMode::Monocle => Layouts::Monocle(Monocle::new()),
            LayoutMode::ThreeCol => Layouts::ThreeCol(ThreeCol::new()),
            LayoutMode::CenteredMaster => Layouts::CenteredMaster(CenteredMaster::new()),
            LayoutMode::Tabbed => Layouts::Tabbed(Tabbed::new()),
        }
    }

    pub fn layout(&self, windows: &[WindowRect], area: Rect) -> Vec<WindowRect> {
        match self {
            Layouts::Tile(l) => l.layout(windows, area),
            Layouts::Grid(l) => l.layout(windows, area),
            Layouts::Monocle(l) => l.layout(windows, area),
            Layouts::ThreeCol(l) => l.layout(windows, area),
            Layouts::CenteredMaster(l) => l.layout(windows, area),
            Layouts::Tabbed(l) => l.layout(windows, area),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tile_single_window() {
        let tile = Tile::new();
        let area = Rect::new(0, 0, 1920, 1080);
        let windows = vec![WindowRect::new(0, 0, 0, 0, 0)];

        let result = tile.layout(&windows, area);

        assert_eq!(result.len(), 1);
        assert_eq!(result[0].x, 4);
        assert_eq!(result[0].y, 4);
        assert_eq!(result[0].width, 1912);
        assert_eq!(result[0].height, 1072);
    }

    #[test]
    fn test_tile_two_windows() {
        let tile = Tile::new();
        let area = Rect::new(0, 0, 1920, 1080);
        let windows = vec![
            WindowRect::new(0, 0, 0, 0, 0),
            WindowRect::new(0, 0, 0, 0, 1),
        ];

        let result = tile.layout(&windows, area);

        assert_eq!(result.len(), 2);
    }

    #[test]
    fn test_tile_empty_windows() {
        let tile = Tile::new();
        let area = Rect::new(0, 0, 1920, 1080);
        let windows: Vec<WindowRect> = vec![];

        let result = tile.layout(&windows, area);

        assert!(result.is_empty());
    }

    #[test]
    fn test_grid_layout() {
        let grid = Grid::new();
        let area = Rect::new(0, 0, 1920, 1080);
        let windows = vec![
            WindowRect::new(0, 0, 0, 0, 0),
            WindowRect::new(0, 0, 0, 0, 1),
            WindowRect::new(0, 0, 0, 0, 2),
            WindowRect::new(0, 0, 0, 0, 3),
        ];

        let result = grid.layout(&windows, area);

        assert_eq!(result.len(), 4);
    }

    #[test]
    fn test_monocle_layout() {
        let monocle = Monocle::new();
        let area = Rect::new(0, 0, 1920, 1080);
        let windows = vec![
            WindowRect::new(0, 0, 0, 0, 0),
            WindowRect::new(0, 0, 0, 0, 1),
        ];

        let result = monocle.layout(&windows, area);

        assert_eq!(result.len(), 1);
    }

    #[test]
    fn test_layout_mode_conversion() {
        let tile = Layouts::from_mode(LayoutMode::Tile);
        let area = Rect::new(0, 0, 1920, 1080);
        let windows = vec![WindowRect::new(0, 0, 0, 0, 0)];

        let result = tile.layout(&windows, area);

        assert_eq!(result.len(), 1);
    }

    #[test]
    fn test_window_rect_rect_conversion() {
        let wr = WindowRect::new(10, 20, 800, 600, 0);
        let rect = wr.rect();

        assert_eq!(rect.x, 10);
        assert_eq!(rect.y, 20);
        assert_eq!(rect.width, 800);
        assert_eq!(rect.height, 600);
    }
}
