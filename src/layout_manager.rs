//! Layout Manager
//!
//! Manages layouts for multiple outputs and workspaces.
//! Handles window placement, layout cycling, workspace management.

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};

use crate::decoration::{BorderConfig, DecorationStyle};
use crate::event::{Event, EventBus};
use crate::layouts::{Layout, LayoutGeometry};
use crate::objects::{Output, Window, WindowId, Workspace};
use crate::protocol::Area;

/// Layout Manager configuration
#[derive(Debug, Clone)]
pub struct LayoutManagerConfig {
    pub num_workspaces: u32,
    pub gap: i32,
    pub border_width: i32,
    pub border_color: BorderConfig,
    pub focused_border_color: BorderConfig,
    pub decoration_style: DecorationStyle,
}

impl Default for LayoutManagerConfig {
    fn default() -> Self {
        Self {
            num_workspaces: 9,
            gap: 4,
            border_width: 2,
            border_color: BorderConfig::default(),
            focused_border_color: BorderConfig {
                width: 2,
                color: crate::decoration::Color(76, 76, 76, 255),
                focused_color: crate::decoration::Color(82, 148, 226, 255),
            },
            decoration_style: DecorationStyle::default(),
        }
    }
}

/// Layout Manager - manages layouts for multiple outputs and workspaces
pub struct LayoutManager {
    config: LayoutManagerConfig,
    event_bus: Arc<EventBus>,
    layouts: Vec<Box<dyn Layout + Send + Sync>>,
    layout_names: Vec<String>,
    current_layout_index: usize,
    workspaces: HashMap<u32, HashMap<u32, Arc<Mutex<Workspace>>>>,
    active_workspace: HashMap<u32, u32>,
    window_workspace: HashMap<u32, (u32, u32)>,
    outputs: HashMap<u32, Output>,
}

impl LayoutManager {
    pub fn new(
        config: LayoutManagerConfig,
        event_bus: Arc<EventBus>,
        layouts: Vec<Box<dyn Layout + Send + Sync>>,
    ) -> Self {
        let layout_names: Vec<String> = layouts.iter().map(|l| l.name()).collect();

        Self {
            config,
            event_bus,
            layouts,
            layout_names,
            current_layout_index: 0,
            workspaces: HashMap::new(),
            active_workspace: HashMap::new(),
            window_workspace: HashMap::new(),
            outputs: HashMap::new(),
        }
    }

    pub fn with_default_layouts(config: LayoutManagerConfig, event_bus: Arc<EventBus>) -> Self {
        use crate::layouts::{
            CenteredMasterLayout, GridLayout, MonocleLayout, TabbedLayout, ThreeColumnLayout,
            TileLayout,
        };

        let layouts: Vec<Box<dyn Layout + Send + Sync>> = vec![
            Box::new(TileLayout::new()),
            Box::new(GridLayout::new()),
            Box::new(MonocleLayout::new()),
            Box::new(ThreeColumnLayout::new()),
            Box::new(CenteredMasterLayout::new()),
            Box::new(TabbedLayout::new()),
        ];

        Self::new(config, event_bus, layouts)
    }

    pub fn config(&self) -> &LayoutManagerConfig {
        &self.config
    }

    pub fn add_output(&mut self, output_id: u32) {
        let mut output_workspaces = HashMap::new();
        for ws_id in 0..self.config.num_workspaces {
            output_workspaces.insert(ws_id, Arc::new(Mutex::new(Workspace::new(ws_id))));
        }
        self.workspaces.insert(output_id, output_workspaces);
        self.active_workspace.insert(output_id, 0);
    }

    pub fn remove_output(&mut self, output_id: u32) {
        self.workspaces.remove(&output_id);
        self.active_workspace.remove(&output_id);
        self.outputs.remove(&output_id);
    }

    pub fn add_window(&mut self, output_id: u32, window_id: WindowId) {
        let workspace_id = self.active_workspace.get(&output_id).copied().unwrap_or(0);

        if let Some(output_workspaces) = self.workspaces.get(&output_id) {
            if let Some(workspace) = output_workspaces.get(&workspace_id) {
                if let Ok(mut ws) = workspace.lock() {
                    ws.add_window(window_id);
                }
            }
        }

        self.window_workspace
            .insert(window_id, (output_id, workspace_id));
    }

    pub fn remove_window(&mut self, window_id: WindowId) {
        if let Some((output_id, workspace_id)) = self.window_workspace.remove(&window_id) {
            if let Some(output_workspaces) = self.workspaces.get(&output_id) {
                if let Some(workspace) = output_workspaces.get(&workspace_id) {
                    if let Ok(mut ws) = workspace.lock() {
                        ws.remove_window(window_id);
                    }
                }
            }
        }
    }

    pub fn get_window_workspace(&self, window_id: WindowId) -> Option<(u32, u32)> {
        self.window_workspace.get(&window_id).copied()
    }

    pub fn switch_workspace(&mut self, output_id: u32, workspace_id: u32) {
        if workspace_id >= self.config.num_workspaces {
            return;
        }

        let old_workspace = self.active_workspace.get(&output_id).copied().unwrap_or(0);
        self.active_workspace.insert(output_id, workspace_id);

        self.event_bus.publish(&Event::WorkspaceSwitched(
            crate::event::WorkspaceSwitchedData {
                current_workspace: workspace_id,
                old_workspace,
                output_name: self
                    .outputs
                    .get(&output_id)
                    .and_then(|o| o.name.clone())
                    .unwrap_or_default(),
            },
        ));
    }

    pub fn move_window_to_workspace(&mut self, window_id: WindowId, workspace_id: u32) {
        if workspace_id >= self.config.num_workspaces {
            return;
        }

        if let Some((output_id, _)) = self.window_workspace.get(&window_id).copied() {
            if let Some(output_workspaces) = self.workspaces.get(&output_id) {
                if let Some(workspace) = output_workspaces.get(&workspace_id) {
                    if let Ok(mut ws) = workspace.lock() {
                        ws.add_window(window_id);
                    }
                }
            }

            self.window_workspace
                .insert(window_id, (output_id, workspace_id));
        }
    }

    pub fn active_workspace_for_output(&self, output_id: u32) -> Option<u32> {
        self.active_workspace.get(&output_id).copied()
    }

    pub fn get_workspace(
        &self,
        output_id: u32,
        workspace_id: u32,
    ) -> Option<Arc<Mutex<Workspace>>> {
        self.workspaces.get(&output_id)?.get(&workspace_id).cloned()
    }

    pub fn get_active_workspace(&self, output_id: u32) -> Option<Arc<Mutex<Workspace>>> {
        let workspace_id = self.active_workspace.get(&output_id).copied().unwrap_or(0);
        self.get_workspace(output_id, workspace_id)
    }

    pub fn current_layout(&self) -> &Box<dyn Layout + Send + Sync> {
        &self.layouts[self.current_layout_index]
    }

    pub fn current_layout_name(&self) -> &str {
        &self.layout_names[self.current_layout_index]
    }

    pub fn cycle_layout(&mut self) {
        self.current_layout_index = (self.current_layout_index + 1) % self.layouts.len();
        self.event_bus
            .publish(&Event::LayoutChanged(crate::event::LayoutChangedData {
                layout_name: self.current_layout_name().to_string(),
            }));
    }

    pub fn cycle_layout_reverse(&mut self) {
        if self.current_layout_index == 0 {
            self.current_layout_index = self.layouts.len() - 1;
        } else {
            self.current_layout_index -= 1;
        }
        self.event_bus
            .publish(&Event::LayoutChanged(crate::event::LayoutChangedData {
                layout_name: self.current_layout_name().to_string(),
            }));
    }

    pub fn calculate_layout(&self, output_id: u32) -> Vec<(Window, LayoutGeometry)> {
        let workspace = match self.get_active_workspace(output_id) {
            Some(ws) => ws,
            None => return vec![],
        };

        let ws = match workspace.lock() {
            Ok(ws) => ws,
            Err(_) => return vec![],
        };

        let output = match self.outputs.get(&output_id) {
            Some(o) => o,
            None => return vec![],
        };

        let area = Area::new(output.x, output.y, output.width, output.height);

        let window_ids = ws.windows.clone();
        let focused_window = ws.focused_window;

        let windows: Vec<Window> = window_ids.iter().map(|&id| Window::new(id)).collect();

        let focused = focused_window.and_then(|fid| windows.iter().find(|w| w.id == fid));

        self.current_layout().calculate(&windows, area, focused)
    }

    pub fn focus_next(&mut self, output_id: u32) {
        if let Some(workspace) = self.get_active_workspace(output_id) {
            if let Ok(mut ws) = workspace.lock() {
                ws.focus_next();
            }
        }
    }

    pub fn focus_prev(&mut self, output_id: u32) {
        if let Some(workspace) = self.get_active_workspace(output_id) {
            if let Ok(mut ws) = workspace.lock() {
                ws.focus_prev();
            }
        }
    }

    pub fn swap_next(&mut self, output_id: u32) {
        if let Some(workspace) = self.get_active_workspace(output_id) {
            if let Ok(mut ws) = workspace.lock() {
                ws.swap_next();
            }
        }
    }

    pub fn swap_prev(&mut self, output_id: u32) {
        if let Some(workspace) = self.get_active_workspace(output_id) {
            if let Ok(mut ws) = workspace.lock() {
                ws.swap_prev();
            }
        }
    }

    pub fn promote(&mut self, output_id: u32) {
        if let Some(workspace) = self.get_active_workspace(output_id) {
            if let Ok(mut ws) = workspace.lock() {
                ws.promote();
            }
        }
    }

    pub fn cycle_tabs_forward(&mut self, output_id: u32) {
        if let Some(workspace) = self.get_active_workspace(output_id) {
            if let Ok(mut ws) = workspace.lock() {
                ws.cycle_tabs_forward();
            }
        }
    }

    pub fn cycle_tabs_backward(&mut self, output_id: u32) {
        if let Some(workspace) = self.get_active_workspace(output_id) {
            if let Ok(mut ws) = workspace.lock() {
                ws.cycle_tabs_backward();
            }
        }
    }

    pub fn set_output(&mut self, output: Output) {
        let output_id = output.id;
        self.outputs.insert(output_id, output);
        if !self.workspaces.contains_key(&output_id) {
            self.add_output(output_id);
        }
    }

    pub fn gap(&self) -> i32 {
        self.config.gap
    }

    pub fn border_width(&self) -> i32 {
        self.config.border_width
    }

    pub fn border_config(&self) -> &BorderConfig {
        &self.config.border_color
    }

    pub fn focused_border_config(&self) -> &BorderConfig {
        &self.config.focused_border_color
    }

    pub fn decoration_style(&self) -> &DecorationStyle {
        &self.config.decoration_style
    }

    pub fn window_count(&self) -> usize {
        self.window_workspace.len()
    }

    pub fn workspace_count(&self) -> u32 {
        self.config.num_workspaces
    }
}

impl Default for LayoutManager {
    fn default() -> Self {
        Self::with_default_layouts(LayoutManagerConfig::default(), Arc::new(EventBus::new()))
    }
}
