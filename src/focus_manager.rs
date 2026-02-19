//! Focus management - handles window focus logic

use std::sync::Arc;

use crate::event_bus::{topics, EventBus};
use crate::types::WindowId;

pub struct FocusManager {
    event_bus: Arc<EventBus>,
    focus_stack: Vec<WindowId>,
    urgent_windows: Vec<WindowId>,
    focus_follows_mouse: bool,
    last_focused: Option<WindowId>,
    workspace_focus: std::collections::HashMap<u32, WindowId>,
}

impl FocusManager {
    pub fn new(event_bus: Arc<EventBus>) -> Self {
        Self {
            event_bus,
            focus_stack: Vec::new(),
            urgent_windows: Vec::new(),
            focus_follows_mouse: true,
            last_focused: None,
            workspace_focus: std::collections::HashMap::new(),
        }
    }

    pub fn focus(&mut self, window_id: WindowId) {
        if let Some(pos) = self.focus_stack.iter().position(|&w| w == window_id) {
            self.focus_stack.remove(pos);
        }
        self.focus_stack.insert(0, window_id);
        self.last_focused = Some(window_id);
        self.event_bus
            .publish(topics::FOCUS_CHANGED, &[&format!("{:?}", window_id)]);
    }

    pub fn unfocus(&mut self, window_id: WindowId) {
        if let Some(pos) = self.focus_stack.iter().position(|&w| w == window_id) {
            self.focus_stack.remove(pos);
        }
    }

    pub fn get_focused(&self) -> Option<WindowId> {
        self.focus_stack.first().copied()
    }

    pub fn focus_next(&mut self, windows: &[WindowId]) {
        if windows.is_empty() {
            return;
        }

        if let Some(current) = self.get_focused() {
            if let Some(current_idx) = windows.iter().position(|&w| w == current) {
                let next_idx = (current_idx + 1) % windows.len();
                self.focus(windows[next_idx]);
                return;
            }
        }

        self.focus(windows[0]);
    }

    pub fn focus_previous(&mut self, windows: &[WindowId]) {
        if windows.is_empty() {
            return;
        }

        if let Some(current) = self.get_focused() {
            if let Some(current_idx) = windows.iter().position(|&w| w == current) {
                let prev_idx = if current_idx == 0 {
                    windows.len() - 1
                } else {
                    current_idx - 1
                };
                self.focus(windows[prev_idx]);
                return;
            }
        }

        self.focus(windows[windows.len() - 1]);
    }

    pub fn focus_by_mouse(&mut self, window_id: WindowId) {
        if self.focus_follows_mouse {
            self.focus(window_id);
        }
    }

    pub fn add_urgent(&mut self, window_id: WindowId) {
        if !self.urgent_windows.contains(&window_id) {
            self.urgent_windows.push(window_id);
            self.event_bus
                .publish(topics::FOCUS_CHANGED, &[&format!("urgent:{:?}", window_id)]);
        }
    }

    pub fn remove_urgent(&mut self, window_id: WindowId) {
        self.urgent_windows.retain(|w| *w != window_id);
    }

    pub fn get_urgent(&self) -> &[WindowId] {
        &self.urgent_windows
    }

    pub fn set_focus_follows_mouse(&mut self, enabled: bool) {
        self.focus_follows_mouse = enabled;
    }

    pub fn focus_follows_mouse(&self) -> bool {
        self.focus_follows_mouse
    }

    pub fn set_workspace_focus(&mut self, workspace: u32, window_id: WindowId) {
        self.workspace_focus.insert(workspace, window_id);
    }

    pub fn get_workspace_focus(&self, workspace: u32) -> Option<WindowId> {
        self.workspace_focus.get(&workspace).copied()
    }

    pub fn swap_windows(&mut self, win1: WindowId, win2: WindowId) {
        if let Some(pos1) = self.focus_stack.iter().position(|&w| w == win1) {
            if let Some(pos2) = self.focus_stack.iter().position(|&w| w == win2) {
                self.focus_stack.swap(pos1, pos2);
            }
        }
    }

    pub fn get_focus_stack(&self) -> &[WindowId] {
        &self.focus_stack
    }
}
