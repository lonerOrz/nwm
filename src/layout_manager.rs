//! Layout Manager - manages layouts across outputs and workspaces

use std::collections::HashMap;

use crate::layout::{Layouts, WindowRect};
use crate::output::Output;
use crate::types::{LayoutMode, OutputId, WindowId};

pub struct LayoutManager {
    layouts: HashMap<OutputId, HashMap<u32, LayoutMode>>,
    active_workspace: HashMap<OutputId, u32>,
    workspace_count: u32,
    default_layout: LayoutMode,
}

impl LayoutManager {
    pub fn new(workspace_count: u32) -> Self {
        Self {
            layouts: HashMap::new(),
            active_workspace: HashMap::new(),
            workspace_count,
            default_layout: LayoutMode::Tile,
        }
    }

    pub fn set_output(&mut self, output_id: OutputId) {
        if !self.layouts.contains_key(&output_id) {
            let mut ws_layouts = HashMap::new();
            for ws in 0..self.workspace_count {
                ws_layouts.insert(ws, self.default_layout);
            }
            self.layouts.insert(output_id, ws_layouts);
        }
        self.active_workspace.entry(output_id).or_insert(0);
    }

    pub fn remove_output(&mut self, output_id: OutputId) {
        self.layouts.remove(&output_id);
        self.active_workspace.remove(&output_id);
    }

    pub fn active_workspace(&self, output_id: OutputId) -> u32 {
        self.active_workspace.get(&output_id).copied().unwrap_or(0)
    }

    pub fn set_active_workspace(&mut self, output_id: OutputId, workspace: u32) {
        if workspace < self.workspace_count {
            self.active_workspace.insert(output_id, workspace);
        }
    }

    pub fn next_workspace(&mut self, output_id: OutputId) {
        let current = self.active_workspace(output_id);
        let next = (current + 1) % self.workspace_count;
        self.active_workspace.insert(output_id, next);
    }

    pub fn prev_workspace(&mut self, output_id: OutputId) {
        let current = self.active_workspace(output_id);
        let prev = if current == 0 {
            self.workspace_count - 1
        } else {
            current - 1
        };
        self.active_workspace.insert(output_id, prev);
    }

    pub fn get_layout(&self, output_id: OutputId, workspace: u32) -> LayoutMode {
        self.layouts
            .get(&output_id)
            .and_then(|ws| ws.get(&workspace))
            .copied()
            .unwrap_or(self.default_layout)
    }

    pub fn set_layout(&mut self, output_id: OutputId, workspace: u32, layout: LayoutMode) {
        self.layouts
            .entry(output_id)
            .or_insert_with(HashMap::new)
            .insert(workspace, layout);
    }

    pub fn cycle_layout(&mut self, output_id: OutputId) {
        let workspace = self.active_workspace(output_id);
        let current = self.get_layout(output_id, workspace);

        let layouts = [
            LayoutMode::Tile,
            LayoutMode::Grid,
            LayoutMode::Monocle,
            LayoutMode::ThreeCol,
            LayoutMode::CenteredMaster,
            LayoutMode::Tabbed,
        ];

        let next = layouts
            .iter()
            .position(|&l| l == current)
            .map(|i| (i + 1) % layouts.len())
            .unwrap_or(0);

        self.set_layout(output_id, workspace, layouts[next]);
    }

    pub fn calculate_layout(
        &self,
        output: &Output,
        tiled_windows: &[WindowId],
        floating_windows: &[WindowId],
    ) -> HashMap<WindowId, WindowRect> {
        let output_id = output.id;
        let workspace = self.active_workspace(output_id);
        let layout_mode = self.get_layout(output_id, workspace);

        let output_rect = output.rect;

        if tiled_windows.is_empty() {
            return HashMap::new();
        }

        let window_rects: Vec<WindowRect> = tiled_windows
            .iter()
            .enumerate()
            .map(|(i, _)| WindowRect::new(0, 0, 0, 0, i))
            .collect();

        let rects = Layouts::from_mode(layout_mode).layout(&window_rects, output_rect);

        let mut result = HashMap::new();
        for (i, window_id) in tiled_windows.iter().enumerate() {
            if i < rects.len() {
                result.insert(*window_id, rects[i]);
            }
        }

        let mut float_x = output_rect.x + 50;
        let mut float_y = output_rect.y + 50;

        for (i, window_id) in floating_windows.iter().enumerate() {
            let width = 600u32.saturating_sub((i * 50) as u32);
            let height = 400u32.saturating_sub((i * 30) as u32);
            result.insert(
                *window_id,
                WindowRect::new(float_x, float_y, width, height, 0),
            );
            float_x = float_x.saturating_add(30);
            float_y = float_y.saturating_add(30);
        }

        result
    }
}

impl Default for LayoutManager {
    fn default() -> Self {
        Self::new(9)
    }
}
