//! Core types for NWM

use std::num::NonZeroU32;

pub type Id = NonZeroU32;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize)]
pub struct WindowId(pub Id);

#[derive(Clone, Copy, PartialEq, Eq, Hash, serde::Serialize)]
pub struct OutputId(pub Id);

#[derive(Clone, Copy, PartialEq, Eq, Hash, serde::Serialize)]
pub struct SeatId(pub Id);

impl WindowId {
    pub fn new(id: u32) -> Option<Self> {
        NonZeroU32::new(id).map(WindowId)
    }
}

impl OutputId {
    pub fn new(id: u32) -> Option<Self> {
        NonZeroU32::new(id).map(OutputId)
    }
}

impl SeatId {
    pub fn new(id: u32) -> Option<Self> {
        NonZeroU32::new(id).map(SeatId)
    }
}

impl From<WindowId> for u32 {
    fn from(id: WindowId) -> Self {
        id.0.get()
    }
}

impl From<OutputId> for u32 {
    fn from(id: OutputId) -> Self {
        id.0.get()
    }
}

impl From<SeatId> for u32 {
    fn from(id: SeatId) -> Self {
        id.0.get()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

impl Rect {
    pub fn new(x: i32, y: i32, width: u32, height: u32) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Vec2 {
    pub x: i32,
    pub y: i32,
}

impl Vec2 {
    pub fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Edge {
    Top,
    Bottom,
    Left,
    Right,
}

bitflags::bitflags! {
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub struct Edges: u8 {
        const TOP = 0b0001;
        const BOTTOM = 0b0010;
        const LEFT = 0b0100;
        const RIGHT = 0b1000;
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowState {
    Normal,
    Fullscreen,
    Floating,
    Hidden,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayoutMode {
    Tile,
    Grid,
    Monocle,
    ThreeCol,
    CenteredMaster,
    Tabbed,
}

impl LayoutMode {
    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "tile" => Some(Self::Tile),
            "grid" => Some(Self::Grid),
            "monocle" => Some(Self::Monocle),
            "three-column" | "threecol" => Some(Self::ThreeCol),
            "centered-master" | "centered" => Some(Self::CenteredMaster),
            "tabbed" => Some(Self::Tabbed),
            _ => None,
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            Self::Tile => "tile",
            Self::Grid => "grid",
            Self::Monocle => "monocle",
            Self::ThreeCol => "three-column",
            Self::CenteredMaster => "centered-master",
            Self::Tabbed => "tabbed",
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum NwmError {
    #[error("Invalid ID: zero is not allowed")]
    InvalidId,
    #[error("Window not found: {0}")]
    WindowNotFound(u32),
    #[error("Output not found: {0}")]
    OutputNotFound(u32),
    #[error("Seat not found: {0}")]
    SeatNotFound(u32),
    #[error("Workspace not found: {0}")]
    WorkspaceNotFound(u32),
}

#[derive(Clone, Debug)]
pub struct Workspace {
    pub id: u32,
    pub layout_name: String,
    pub windows: Vec<WindowId>,
    pub focused_window: Option<WindowId>,
    pub floating_windows: Vec<WindowId>,
}

impl Workspace {
    pub fn new(id: u32, layout_name: &str) -> Self {
        Self {
            id,
            layout_name: layout_name.to_string(),
            windows: Vec::new(),
            focused_window: None,
            floating_windows: Vec::new(),
        }
    }

    pub fn add_window(&mut self, window_id: WindowId) {
        if !self.windows.contains(&window_id) {
            self.windows.push(window_id);
        }
    }

    pub fn remove_window(&mut self, window_id: WindowId) {
        self.windows.retain(|w| *w != window_id);
        self.floating_windows.retain(|w| *w != window_id);
        if self.focused_window == Some(window_id) {
            self.focused_window = self.windows.last().copied();
        }
    }

    pub fn focus_window(&mut self, window_id: WindowId) {
        if self.windows.contains(&window_id) {
            self.focused_window = Some(window_id);
        }
    }

    pub fn set_floating(&mut self, window_id: WindowId, floating: bool) {
        if floating {
            if !self.floating_windows.contains(&window_id) {
                self.floating_windows.push(window_id);
            }
        } else {
            self.floating_windows.retain(|w| *w != window_id);
        }
    }

    pub fn is_floating(&self, window_id: WindowId) -> bool {
        self.floating_windows.contains(&window_id)
    }

    pub fn tiled_windows(&self) -> Vec<WindowId> {
        self.windows
            .iter()
            .filter(|w| !self.floating_windows.contains(w))
            .copied()
            .collect()
    }

    pub fn window_count(&self) -> usize {
        self.windows.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_workspace_new() {
        let ws = Workspace::new(1, "tile");
        assert_eq!(ws.id, 1);
        assert_eq!(ws.layout_name, "tile");
        assert!(ws.windows.is_empty());
        assert!(ws.focused_window.is_none());
    }

    #[test]
    fn test_workspace_add_window() {
        let mut ws = Workspace::new(0, "tile");
        let wid = WindowId::new(100).unwrap();

        ws.add_window(wid);
        assert_eq!(ws.window_count(), 1);

        ws.add_window(wid);
        assert_eq!(ws.window_count(), 1);
    }

    #[test]
    fn test_workspace_remove_window() {
        let mut ws = Workspace::new(0, "tile");
        let wid1 = WindowId::new(100).unwrap();
        let wid2 = WindowId::new(200).unwrap();

        ws.add_window(wid1);
        ws.add_window(wid2);
        ws.focus_window(wid1);

        ws.remove_window(wid1);

        assert_eq!(ws.window_count(), 1);
        assert_eq!(ws.focused_window, Some(wid2));
    }

    #[test]
    fn test_workspace_floating() {
        let mut ws = Workspace::new(0, "tile");
        let wid = WindowId::new(100).unwrap();

        ws.add_window(wid);
        ws.set_floating(wid, true);

        assert!(ws.is_floating(wid));

        ws.set_floating(wid, false);

        assert!(!ws.is_floating(wid));
    }

    #[test]
    fn test_workspace_tiled_windows() {
        let mut ws = Workspace::new(0, "tile");
        let wid1 = WindowId::new(100).unwrap();
        let wid2 = WindowId::new(200).unwrap();

        ws.add_window(wid1);
        ws.add_window(wid2);
        ws.set_floating(wid1, true);

        let tiled = ws.tiled_windows();

        assert_eq!(tiled.len(), 1);
        assert!(tiled.contains(&wid2));
    }

    #[test]
    fn test_window_id_new() {
        let wid = WindowId::new(42);
        assert!(wid.is_some());

        let zero = WindowId::new(0);
        assert!(zero.is_none());
    }

    #[test]
    fn test_rect_new() {
        let rect = Rect::new(10, 20, 800, 600);
        assert_eq!(rect.x, 10);
        assert_eq!(rect.y, 20);
        assert_eq!(rect.width, 800);
        assert_eq!(rect.height, 600);
    }

    #[test]
    fn test_layout_mode_from_str() {
        assert_eq!(LayoutMode::from_str("tile"), Some(LayoutMode::Tile));
        assert_eq!(LayoutMode::from_str("grid"), Some(LayoutMode::Grid));
        assert_eq!(LayoutMode::from_str("monocle"), Some(LayoutMode::Monocle));
        assert_eq!(
            LayoutMode::from_str("three-column"),
            Some(LayoutMode::ThreeCol)
        );
        assert_eq!(
            LayoutMode::from_str("centered-master"),
            Some(LayoutMode::CenteredMaster)
        );
        assert_eq!(LayoutMode::from_str("tabbed"), Some(LayoutMode::Tabbed));
        assert_eq!(LayoutMode::from_str("unknown"), None);
    }

    #[test]
    fn test_layout_mode_name() {
        assert_eq!(LayoutMode::Tile.name(), "tile");
        assert_eq!(LayoutMode::Grid.name(), "grid");
        assert_eq!(LayoutMode::Monocle.name(), "monocle");
    }
}
