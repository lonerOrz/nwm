//! Compositor - manages windows, outputs, and seats

use std::collections::HashMap;

use crate::config::Config;
use crate::layout::{Layouts, WindowRect};
use crate::output::Output;
use crate::seat::Seat;
use crate::types::{LayoutMode, NwmError, OutputId, SeatId, WindowId};
use crate::window::Window;

#[derive(Clone)]
pub struct Compositor {
    pub config: Config,
    pub windows: HashMap<u32, Window>,
    pub outputs: HashMap<u32, Output>,
    pub seats: HashMap<u32, Seat>,
    pub focused_window: Option<u32>,
    pub focused_output: Option<u32>,
    pub focused_seat: Option<u32>,
    pub layouts: Vec<LayoutMode>,
    pub current_layout: usize,
    pub workspace_count: u32,
    pub current_workspace: HashMap<u32, u32>,
    pub window_workspace: HashMap<u32, u32>,
}

impl Compositor {
    pub fn new(config: Config) -> Self {
        let layouts = config
            .layouts
            .iter()
            .filter_map(|s| LayoutMode::from_str(s))
            .collect();

        Self {
            config,
            windows: HashMap::new(),
            outputs: HashMap::new(),
            seats: HashMap::new(),
            focused_window: None,
            focused_output: None,
            focused_seat: None,
            layouts,
            current_layout: 0,
            workspace_count: 9,
            current_workspace: HashMap::new(),
            window_workspace: HashMap::new(),
        }
    }

    pub fn add_window(&mut self, id: u32) -> Result<WindowId, NwmError> {
        let id = WindowId::new(id).ok_or(NwmError::InvalidId)?;
        let window = Window::new(id);
        self.windows.insert(id.into(), window);
        Ok(id)
    }

    pub fn remove_window(&mut self, id: u32) {
        self.window_workspace.remove(&id);
        self.windows.remove(&id);
        if self.focused_window == Some(id) {
            self.focused_window = None;
        }
    }

    pub fn add_output(&mut self, id: u32, name: String) -> Result<OutputId, NwmError> {
        let id = OutputId::new(id).ok_or(NwmError::InvalidId)?;
        let output = Output::new(id, name);
        self.outputs.insert(id.into(), output);
        self.current_workspace.insert(id.into(), 0);
        Ok(id)
    }

    pub fn remove_output(&mut self, id: u32) {
        self.outputs.remove(&id);
        self.current_workspace.remove(&id);
    }

    pub fn add_seat(&mut self, id: u32, name: String) -> Result<SeatId, NwmError> {
        let id = SeatId::new(id).ok_or(NwmError::InvalidId)?;
        let seat = Seat::new(id, name);
        self.seats.insert(id.into(), seat);
        Ok(id)
    }

    pub fn remove_seat(&mut self, id: u32) {
        self.seats.remove(&id);
    }

    pub fn focus_window(&mut self, id: u32) {
        if let Some(prev) = self.focused_window {
            if let Some(w) = self.windows.get_mut(&prev) {
                w.set_focused(false);
            }
        }
        self.focused_window = Some(id);
        if let Some(w) = self.windows.get_mut(&id) {
            w.set_focused(true);
        }
    }

    pub fn focus_output(&mut self, id: u32) {
        self.focused_output = Some(id);
    }

    pub fn focus_seat(&mut self, id: u32) {
        self.focused_seat = Some(id);
    }

    pub fn cycle_layout(&mut self) {
        if !self.layouts.is_empty() {
            self.current_layout = (self.current_layout + 1) % self.layouts.len();
        }
    }

    pub fn cycle_layout_reverse(&mut self) {
        if !self.layouts.is_empty() {
            self.current_layout = if self.current_layout == 0 {
                self.layouts.len() - 1
            } else {
                self.current_layout - 1
            };
        }
    }

    pub fn current_layout_mode(&self) -> LayoutMode {
        self.layouts
            .get(self.current_layout)
            .copied()
            .unwrap_or(LayoutMode::Tile)
    }

    pub fn switch_workspace(&mut self, ws: u32, output_id: u32) {
        if ws < self.workspace_count {
            self.current_workspace.insert(output_id, ws);
        }
    }

    pub fn layout(&self, output_id: u32) -> Vec<WindowRect> {
        let output = match self.outputs.get(&output_id) {
            Some(o) => o,
            None => return vec![],
        };

        let ws = self.current_workspace.get(&output_id).copied().unwrap_or(0);

        let windows: Vec<_> = self
            .windows
            .iter()
            .filter(|(_, w)| {
                self.window_workspace.get(&w.id.into()).copied() == Some(ws) && w.is_managed()
            })
            .enumerate()
            .map(|(i, _)| WindowRect::new(0, 0, 0, 0, i))
            .collect();

        let layout = Layouts::from_mode(self.current_layout_mode());
        layout.layout(&windows, output.rect)
    }
}
