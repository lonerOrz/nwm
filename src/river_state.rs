//! River Protocol State Machine
//!
//! Implements the River window manager protocol state machine:
//! - IDLE: Waiting for events
//! - MANAGE: Processing new windows (MANAGE_START -> manage -> MANAGE_FINISH)
//! - RENDER: Positioning windows (RENDER_START -> render -> RENDER_FINISH)

use crate::event::{Event, EventBus, LifecycleEvent, WindowCreatedData};
use crate::layouts::{Layout, LayoutGeometry};
use crate::objects::{Config, Window, WindowId};
use crate::protocol::Area;
use std::collections::HashMap;
use std::fmt;
use std::sync::{Arc, Mutex};

/// River manager state
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ManagerState {
    /// Idle, waiting for events
    Idle,
    /// Managing windows (received MANAGE_START)
    Manage,
    /// Rendering windows (received RENDER_START)
    Render,
}

/// River state machine for managing windows
pub struct RiverStateMachine {
    /// Current state
    state: ManagerState,
    /// Event bus
    event_bus: Arc<EventBus>,
    /// Configuration
    config: Arc<Config>,
    /// Layouts by output
    layouts: Arc<Mutex<HashMap<u32, Box<dyn Layout + Send + Sync>>>>,
    /// Current focused window
    focused_window: Option<WindowId>,
    /// Current focused output
    focused_output: Option<u32>,
    /// Current workspace per output
    current_workspace: HashMap<u32, u32>,
}

impl RiverStateMachine {
    /// Create new state machine
    pub fn new(event_bus: Arc<EventBus>, config: Arc<Config>) -> Self {
        Self {
            state: ManagerState::Idle,
            event_bus,
            config,
            layouts: Arc::new(Mutex::new(HashMap::new())),
            focused_window: None,
            focused_output: None,
            current_workspace: HashMap::new(),
        }
    }

    /// Handle MANAGE_START event from River
    pub fn on_manage_start(&mut self) {
        if self.state != ManagerState::Idle {
            log::warn!("MANAGE_START received but not in IDLE state");
            return;
        }

        self.state = ManagerState::Manage;
        log::info!("Entering MANAGE state");

        // Handle pending window requests
        self.handle_pending_window_requests();

        // Apply focus to seats
        self.apply_focus();

        // Propose dimensions for all windows
        self.propose_window_dimensions();

        // Finish manage sequence
        self.manage_finish();
    }

    /// Handle RENDER_START event from River
    pub fn on_render_start(&mut self) {
        if self.state != ManagerState::Idle {
            log::warn!("RENDER_START received but not in IDLE state");
            return;
        }

        self.state = ManagerState::Render;
        log::info!("Entering RENDER state");

        // Position all windows
        self.position_windows();

        // Finish render sequence
        self.render_finish();
    }

    /// Handle window created event
    pub fn on_window_created(&mut self, window_id: WindowId) {
        self.focused_window = Some(window_id);
        self.event_bus
            .publish(&Event::WindowCreated(WindowCreatedData { window_id }));
    }

    /// Handle output created event
    pub fn on_output_created(&mut self, output_id: u32) {
        self.focused_output = Some(output_id);
        self.current_workspace.insert(output_id, 0);
    }

    /// Handle window focus change
    pub fn on_focus_change(&mut self, window_id: Option<WindowId>) {
        self.focused_window = window_id;
    }

    /// Handle window closed
    pub fn on_window_closed(&mut self, window_id: WindowId) {
        if self.focused_window == Some(window_id) {
            self.focused_window = None;
        }
    }

    /// Handle output removed
    pub fn on_output_removed(&mut self, output_id: u32) {
        self.current_workspace.remove(&output_id);
        if self.focused_output == Some(output_id) {
            self.focused_output = None;
        }
    }

    /// Switch to workspace
    pub fn switch_workspace(&mut self, output_id: u32, workspace_id: u32) {
        let old_workspace = self.current_workspace.get(&output_id).copied().unwrap_or(0);
        self.current_workspace.insert(output_id, workspace_id);
    }

    /// Get current state
    pub fn state(&self) -> ManagerState {
        self.state
    }

    /// Get focused window
    pub fn focused_window(&self) -> Option<WindowId> {
        self.focused_window
    }

    /// Get focused output
    pub fn focused_output(&self) -> Option<u32> {
        self.focused_output
    }

    // ============ Private Methods ============

    /// Handle pending window requests
    fn handle_pending_window_requests(&mut self) {
        // Process any pending requests for windows
        // In a full implementation, this would handle maximize, minimize, etc.
        log::debug!("Handling pending window requests");
    }

    /// Apply focus to all seats
    fn apply_focus(&mut self) {
        if let Some(window_id) = self.focused_window {
            log::debug!("Would focus window {} on seats", window_id);
        }
    }

    /// Propose dimensions for all windows
    fn propose_window_dimensions(&mut self) {
        if let Some(output_id) = self.focused_output {
            // Default output dimensions (in full impl, from river connection)
            let width = 1920;
            let height = 1080;

            let area = Area::new(0, 0, width, height);

            // Get windows (in full impl, from river connection)
            let windows: Vec<Window> = Vec::new();

            // Get focused window reference
            let focused = self
                .focused_window
                .and_then(|id| windows.iter().find(|w| w.id == id));

            // Calculate layout
            let layout = self.get_layout(output_id);
            let _geometries = layout.calculate(&windows, area, focused);

            log::debug!("Proposed dimensions for {} windows", windows.len());
        }
    }

    /// Position all windows (RENDER sequence)
    fn position_windows(&mut self) {
        if let Some(output_id) = self.focused_output {
            // Default output dimensions (in full impl, from river connection)
            let width = 1920;
            let height = 1080;

            let area = Area::new(0, 0, width, height);

            // Get windows (in full impl, from river connection)
            let windows: Vec<Window> = Vec::new();

            // Get focused window reference
            let focused = self
                .focused_window
                .and_then(|id| windows.iter().find(|w| w.id == id));

            // Calculate layout
            let layout = self.get_layout(output_id);
            let geometries = layout.calculate(&windows, area, focused);

            // Separate tiled and floating windows
            let mut tiled: Vec<(Window, LayoutGeometry)> = Vec::new();
            let mut floating: Vec<(Window, LayoutGeometry)> = Vec::new();

            for (window, geom) in geometries {
                if window.is_floating {
                    floating.push((window, geom));
                } else {
                    tiled.push((window, geom));
                }
            }

            // Render tiled windows first (bottom layer)
            for (window, geom) in &tiled {
                log::debug!(
                    "Positioning tiled window {} at ({}, {}) size {}x{}",
                    window.id,
                    geom.x,
                    geom.y,
                    geom.width,
                    geom.height
                );
            }

            // Render floating windows on top
            for (window, geom) in &floating {
                log::debug!(
                    "Positioning floating window {} at ({}, {}) size {}x{}",
                    window.id,
                    geom.x,
                    geom.y,
                    geom.width,
                    geom.height
                );
            }

            log::info!(
                "Rendered {} tiled and {} floating windows",
                tiled.len(),
                floating.len()
            );
        }
    }

    /// Get layout for output (returns new TileLayout as default if not found)
    fn get_layout(&self, output_id: u32) -> Box<dyn Layout> {
        let layouts = self.layouts.lock().unwrap();
        if let Some(layout) = layouts.get(&output_id) {
            // Return a copy by creating new instance of same type
            let name = layout.name();
            match name.as_str() {
                "tile" => Box::new(crate::layouts::TileLayout::new()) as Box<dyn Layout>,
                "grid" => Box::new(crate::layouts::GridLayout::new()) as Box<dyn Layout>,
                "monocle" => Box::new(crate::layouts::MonocleLayout::new()) as Box<dyn Layout>,
                "three-column" => {
                    Box::new(crate::layouts::ThreeColumnLayout::new()) as Box<dyn Layout>
                }
                "centered" => {
                    Box::new(crate::layouts::CenteredMasterLayout::new()) as Box<dyn Layout>
                }
                "tabbed" => Box::new(crate::layouts::TabbedLayout::new()) as Box<dyn Layout>,
                _ => Box::new(crate::layouts::TileLayout::new()) as Box<dyn Layout>,
            }
        } else {
            Box::new(crate::layouts::TileLayout::new()) as Box<dyn Layout>
        }
    }

    /// Send MANAGE_FINISH to River
    fn manage_finish(&mut self) {
        log::info!("Sending MANAGE_FINISH to River");
        self.state = ManagerState::Idle;
        // In full implementation: send request to River
    }

    /// Send RENDER_FINISH to River
    fn render_finish(&mut self) {
        log::info!("Sending RENDER_FINISH to River");
        self.state = ManagerState::Idle;
        // In full implementation: send request to River
    }
}

impl fmt::Debug for RiverStateMachine {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RiverStateMachine")
            .field("state", &self.state)
            .field("focused_window", &self.focused_window)
            .field("focused_output", &self.focused_output)
            .finish()
    }
}
