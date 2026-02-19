//! Window management for NWM

use crate::protocol::{DimensionHint, WindowEdges};
use crate::types::{Edges, Rect, WindowId, WindowState};

#[derive(Clone)]
pub struct Window {
    pub id: WindowId,
    pub rect: Rect,
    pub state: WindowState,
    pub tags: u32,
    pub app_id: Option<String>,
    pub title: Option<String>,
    pub is_focused: bool,
    pub border_edges: Edges,
    pub floating_rect: Option<Rect>,
    pub width: i32,
    pub height: i32,
    pub dimension_hint: DimensionHint,
    pub decoration_hint: DecorationHint,
    pub fullscreen_output: Option<u32>,
    pub is_visible: bool,
    pub is_floating: bool,
    pub floating_pos: Option<(i32, i32)>,
    pub floating_size: Option<(u32, u32)>,
    pub node_id: Option<u32>,
    pub parent: Option<WindowId>,
    pub pending_pointer_move: bool,
    pub pending_pointer_resize: Option<(u32, WindowEdges)>,
    pub pending_maximize: bool,
    pub pending_unmaximize: bool,
    pub pending_fullscreen: Option<u32>,
    pub pending_exit_fullscreen: bool,
    pub pending_minimize: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DecorationHint {
    NoPreference,
    PrefersCsd,
    OnlySupportsCsd,
}

impl Window {
    pub fn new(id: WindowId) -> Self {
        Self {
            id,
            rect: Rect::new(0, 0, 0, 0),
            state: WindowState::Normal,
            tags: 0,
            app_id: None,
            title: None,
            is_focused: false,
            border_edges: Edges::all(),
            floating_rect: None,
            width: 0,
            height: 0,
            dimension_hint: DimensionHint::default(),
            decoration_hint: DecorationHint::NoPreference,
            fullscreen_output: None,
            is_visible: true,
            is_floating: false,
            floating_pos: None,
            floating_size: None,
            node_id: None,
            parent: None,
            pending_pointer_move: false,
            pending_pointer_resize: None,
            pending_maximize: false,
            pending_unmaximize: false,
            pending_fullscreen: None,
            pending_exit_fullscreen: false,
            pending_minimize: false,
        }
    }

    pub fn set_rect(&mut self, rect: Rect) {
        self.rect = rect;
    }

    pub fn set_focused(&mut self, focused: bool) {
        self.is_focused = focused;
        self.border_edges = if focused {
            Edges::all()
        } else {
            Edges::empty()
        };
    }

    pub fn set_state(&mut self, state: WindowState) {
        self.state = state;
    }

    pub fn toggle_fullscreen(&mut self) {
        self.state = match self.state {
            WindowState::Fullscreen => WindowState::Normal,
            _ => WindowState::Fullscreen,
        };
    }

    pub fn toggle_floating(&mut self) {
        if self.state == WindowState::Floating {
            self.state = WindowState::Normal;
            self.floating_rect = None;
        } else {
            self.floating_rect = Some(self.rect);
            self.state = WindowState::Floating;
        }
    }

    pub fn is_floating(&self) -> bool {
        self.state == WindowState::Floating
    }

    pub fn is_fullscreen(&self) -> bool {
        self.state == WindowState::Fullscreen
    }

    pub fn is_managed(&self) -> bool {
        matches!(self.state, WindowState::Normal | WindowState::Floating)
    }
}
