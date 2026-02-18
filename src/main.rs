//! NWM - A tiling window manager for River Wayland compositor
//!
//! Rust implementation.

#[macro_use]
extern crate log;

mod bindings;
mod decoration;
mod event;
mod event_loop;
mod focus_manager;
mod ipc;
mod layout_manager;
mod layouts;
mod objects;
mod operation_manager;
mod protocol;
mod river;
mod river_protocol;
mod river_state;
mod wayland;

use crate::bindings::{BindingAction, BindingManager};
use crate::event::{Event, EventBus};
use crate::focus_manager::{FocusManager, FocusManagerConfig};
use crate::ipc::IpcServer;
use crate::layouts::{
    GridLayout, Layout, LayoutGeometry, MonocleLayout, ThreeColumnLayout, TileLayout,
};
use crate::objects::{
    Config, Output, OutputId, Seat, SeatId, Window, WindowId, WindowState, Workspace,
};
use crate::river::RiverConnection;
use crate::river_state::{ManagerState, RiverStateMachine};
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};

/// Main window manager state
pub struct WindowManager {
    /// Event bus
    event_bus: Arc<EventBus>,

    /// Focus manager
    focus_manager: Arc<FocusManager>,

    /// All windows by ID
    windows: HashMap<WindowId, Window>,

    /// All outputs by ID
    outputs: HashMap<OutputId, Output>,

    /// All seats by ID
    seats: HashMap<SeatId, Seat>,

    /// Currently focused window
    focused_window: Option<WindowId>,

    /// Currently focused output
    focused_output: Option<OutputId>,

    /// Currently focused seat
    focused_seat: Option<SeatId>,

    /// Windows by output
    windows_by_output: HashMap<OutputId, HashSet<WindowId>>,

    /// Current layouts by output
    layouts: HashMap<OutputId, Box<dyn Layout + Send + Sync>>,

    /// Current layout name
    current_layout_name: String,

    /// Layout cycle order
    layout_order: Vec<String>,

    /// Window being moved/resized
    active_operation: Option<ActiveOperation>,

    /// Should quit
    should_quit: bool,

    /// Workspace count
    workspace_count: u32,

    /// Current workspace per output
    current_workspace: HashMap<OutputId, u32>,

    /// Window to workspace mapping
    window_workspace: HashMap<WindowId, u32>,

    /// Workspaces by output (HashMap<OutputId, HashMap<workspace_id, Arc<Mutex<Workspace>>>)
    workspaces: HashMap<OutputId, HashMap<u32, Arc<Mutex<Workspace>>>>,

    /// Configuration
    config: Config,

    /// River connection
    river: Option<RiverConnection>,

    /// IPC Server
    ipc_server: Option<IpcServer>,

    /// Binding manager
    binding_manager: Arc<BindingManager>,
}

#[derive(Debug, Clone, Copy)]
pub enum OperationType {
    Move,
    Resize,
    Swap,
}

#[derive(Debug, Clone)]
pub struct ActiveOperation {
    window_id: WindowId,
    seat_id: SeatId,
    operation_type: OperationType,
    initial_x: i32,
    initial_y: i32,
    initial_width: i32,
    initial_height: i32,
}

impl WindowManager {
    pub fn new() -> Self {
        let event_bus = Arc::new(EventBus::new());
        let focus_config = FocusManagerConfig::default();
        let focus_manager = Arc::new(FocusManager::new(focus_config));

        let mut layouts = HashMap::new();
        let layout_order = vec![
            "tile".to_string(),
            "grid".to_string(),
            "monocle".to_string(),
        ];

        layouts.insert(
            0,
            Box::new(TileLayout::new()) as Box<dyn Layout + Send + Sync>,
        );
        layouts.insert(
            1,
            Box::new(GridLayout::new()) as Box<dyn Layout + Send + Sync>,
        );
        layouts.insert(
            2,
            Box::new(MonocleLayout::new()) as Box<dyn Layout + Send + Sync>,
        );

        Self {
            event_bus,
            focus_manager,
            windows: HashMap::new(),
            outputs: HashMap::new(),
            seats: HashMap::new(),
            focused_window: None,
            focused_output: None,
            focused_seat: None,
            windows_by_output: HashMap::new(),
            layouts,
            current_layout_name: "tile".to_string(),
            layout_order,
            active_operation: None,
            should_quit: false,
            workspace_count: 3,
            current_workspace: HashMap::new(),
            window_workspace: HashMap::new(),
            workspaces: HashMap::new(),
            config: Config::default(),
            river: None,
            ipc_server: None,
            binding_manager: Arc::new(BindingManager::new()),
        }
    }

    /// Initialize the window manager
    pub fn init(&mut self) {
        info!("Initializing River PWM...");

        // Connect to River via Wayland
        match RiverConnection::connect() {
            Ok(conn) => {
                self.river = Some(conn);
                info!("Connected to River via Wayland");
            }
            Err(e) => {
                warn!(
                    "Failed to connect to River: {}. Running in headless mode.",
                    e
                );
            }
        }

        // Set up event handlers
        self.setup_event_handlers();

        info!("Window manager initialized");
    }

    /// Set up event handlers
    fn setup_event_handlers(&self) {
        // Command handlers are processed directly in the event loop
    }

    /// Run the main loop
    pub fn run(&mut self) {
        self.init();

        info!("Starting main event loop...");

        // Simple event loop for now - will be enhanced with River integration
        while !self.should_quit {
            // Process any pending operations
            self.process_operations();

            // Check if River connection is still valid
            if let Some(ref river_conn) = self.river {
                if !river_conn.is_running() {
                    break;
                }
            }

            // Sleep to avoid busy-waiting (will be replaced by proper Wayland event handling)
            std::thread::sleep(std::time::Duration::from_millis(10));
        }

        info!("Shutting down window manager...");
    }

    /// Process active operations
    fn process_operations(&mut self) {
        if let Some(ref _op) = self.active_operation {
            // Would update window position/size based on cursor
        }
    }

    // === Window Management ===

    pub fn add_window(&mut self, window: Window) -> WindowId {
        let id = window.id;
        self.windows.insert(id, window);

        // Add to current workspace of focused output (or first output)
        let output_id = self
            .focused_output
            .or_else(|| self.outputs.keys().next().copied());
        if let Some(output_id) = output_id {
            let workspace_id = self.current_workspace.get(&output_id).copied().unwrap_or(0);

            // Add window to workspace
            if let Some(output_workspaces) = self.workspaces.get_mut(&output_id) {
                if let Some(workspace) = output_workspaces.get_mut(&workspace_id) {
                    if let Ok(mut ws) = workspace.lock() {
                        ws.add_window(id);
                    }
                }
            }

            // Track which workspace this window belongs to
            self.window_workspace.insert(id, workspace_id);
        }

        id
    }

    pub fn remove_window(&mut self, window_id: WindowId) -> Option<Window> {
        // Remove from workspace
        if let Some(workspace_id) = self.window_workspace.remove(&window_id) {
            // Find the output this window belongs to
            for (output_id, output_workspaces) in &mut self.workspaces {
                if let Some(workspace) = output_workspaces.get_mut(&workspace_id) {
                    if let Ok(mut ws) = workspace.lock() {
                        ws.remove_window(window_id);
                    }
                    break;
                }
            }
        }

        self.windows.remove(&window_id)
    }

    pub fn get_window(&self, window_id: WindowId) -> Option<&Window> {
        self.windows.get(&window_id)
    }

    pub fn get_window_mut(&mut self, window_id: WindowId) -> Option<&mut Window> {
        self.windows.get_mut(&window_id)
    }

    pub fn windows_on_output(&self, output_id: OutputId) -> Vec<Window> {
        if let Some(ids) = self.windows_by_output.get(&output_id) {
            ids.iter()
                .filter_map(|id| self.windows.get(id))
                .cloned()
                .collect()
        } else {
            vec![]
        }
    }

    // === Output Management ===

    pub fn add_output(&mut self, output: Output) -> OutputId {
        let id = output.id;
        self.outputs.insert(id, output);
        self.windows_by_output.insert(id, HashSet::new());
        self.current_workspace.insert(id, 0);

        // Initialize workspaces for this output
        let mut output_workspaces = HashMap::new();
        for ws_id in 0..self.workspace_count {
            output_workspaces.insert(ws_id, Arc::new(Mutex::new(Workspace::new(ws_id))));
        }
        self.workspaces.insert(id, output_workspaces);

        id
    }

    pub fn remove_output(&mut self, output_id: OutputId) -> Option<Output> {
        self.windows_by_output.remove(&output_id);
        self.current_workspace.remove(&output_id);
        self.workspaces.remove(&output_id);
        self.layouts.remove(&output_id);
        self.outputs.remove(&output_id)
    }

    pub fn get_output(&self, output_id: OutputId) -> Option<&Output> {
        self.outputs.get(&output_id)
    }

    // === Seat Management ===

    pub fn add_seat(&mut self, seat: Seat) -> SeatId {
        let id = seat.id;
        self.seats.insert(id, seat);
        id
    }

    pub fn get_seat(&self, seat_id: SeatId) -> Option<&Seat> {
        self.seats.get(&seat_id)
    }

    // === Focus Management ===

    pub fn focused_window(&self) -> Option<WindowId> {
        self.focused_window
    }

    pub fn set_focused_window(&mut self, window_id: Option<WindowId>) {
        self.focused_window = window_id;
        // Sync to FocusManager
        self.focus_manager.set_focused_window(window_id);
    }

    pub fn focus_next(&mut self) {
        // Get current output and workspace
        let output_id = match self.focused_output {
            Some(id) => id,
            None => return,
        };

        let workspace_id = match self.current_workspace.get(&output_id).copied() {
            Some(id) => id,
            None => return,
        };

        // Get the workspace
        let workspace = match self.workspaces.get_mut(&output_id) {
            Some(ws) => match ws.get(&workspace_id) {
                Some(w) => w,
                None => return,
            },
            None => return,
        };

        // Use workspace's focus_next
        if let Ok(mut ws) = workspace.lock() {
            if !ws.windows.is_empty() {
                ws.focus_next();

                // Sync to FocusManager
                if let Some(new_focus) = ws.focused_window {
                    self.focus_manager.set_focused_window(Some(new_focus));
                }
            }
        }
    }

    pub fn focus_prev(&mut self) {
        // Get current output and workspace
        let output_id = match self.focused_output {
            Some(id) => id,
            None => return,
        };

        let workspace_id = match self.current_workspace.get(&output_id).copied() {
            Some(id) => id,
            None => return,
        };

        // Get the workspace
        let workspace = match self.workspaces.get(&output_id) {
            Some(ws) => match ws.get(&workspace_id) {
                Some(w) => w,
                None => return,
            },
            None => return,
        };

        // Use workspace's focus_prev
        if let Ok(mut ws) = workspace.lock() {
            if !ws.windows.is_empty() {
                ws.focus_prev();

                // Sync to FocusManager
                if let Some(new_focus) = ws.focused_window {
                    self.focus_manager.set_focused_window(Some(new_focus));
                }
            }
        }
    }

    // === Layout Management ===

    pub fn current_layout_name(&self) -> &str {
        &self.current_layout_name
    }

    pub fn cycle_layout(&mut self) {
        if let Some(current_index) = self
            .layout_order
            .iter()
            .position(|l| l == &self.current_layout_name)
        {
            let next_index = (current_index + 1) % self.layout_order.len();
            self.current_layout_name = self.layout_order[next_index].clone();

            if let Some(output_id) = self.focused_output {
                self.update_layout(output_id);
            }
        }
    }

    pub fn cycle_layout_reverse(&mut self) {
        if let Some(current_index) = self
            .layout_order
            .iter()
            .position(|l| l == &self.current_layout_name)
        {
            let prev_index = if current_index == 0 {
                self.layout_order.len() - 1
            } else {
                current_index - 1
            };
            self.current_layout_name = self.layout_order[prev_index].clone();

            if let Some(output_id) = self.focused_output {
                self.update_layout(output_id);
            }
        }
    }

    pub fn calculate_layout(&self, output_id: OutputId) -> Vec<(WindowId, LayoutGeometry)> {
        if let Some(output) = self.outputs.get(&output_id) {
            let windows = self.windows_on_output(output_id);
            let focused = self.focused_window.and_then(|id| self.windows.get(&id));

            let layout: Box<dyn Layout> = match self.current_layout_name.as_str() {
                "tile" => Box::new(TileLayout::new()),
                "grid" => Box::new(GridLayout::new()),
                "monocle" => Box::new(MonocleLayout::new()),
                "three-column" => Box::new(ThreeColumnLayout::new()),
                _ => Box::new(TileLayout::new()),
            };

            let area = crate::protocol::Area::new(output.x, output.y, output.width, output.height);
            let results = layout.calculate(&windows, area, focused);

            results.into_iter().map(|(w, g)| (w.id, g)).collect()
        } else {
            vec![]
        }
    }

    pub fn update_layout(&mut self, output_id: OutputId) {
        let _layout = self.calculate_layout(output_id);
        // Would apply the layout to windows here
    }

    // === Window Operations ===

    pub fn close_focused_window(&mut self) {
        if let Some(window_id) = self.focused_window {
            self.event_bus
                .publish(&Event::WindowClosed(crate::event::WindowClosedData {
                    window_id,
                }));
            self.focused_window = None;
        }
    }

    pub fn toggle_fullscreen(&mut self) {
        if let Some(window_id) = self.focused_window {
            if let Some(window) = self.windows.get_mut(&window_id) {
                window.is_fullscreen = !window.is_fullscreen;
                self.update_layout(window_id as OutputId);
            }
        }
    }

    pub fn toggle_floating(&mut self) {
        if let Some(window_id) = self.focused_window {
            if let Some(window) = self.windows.get_mut(&window_id) {
                window.is_floating = !window.is_floating;
                self.update_layout(window_id as OutputId);
            }
        }
    }

    pub fn swap_next(&mut self) {
        if let Some(output_id) = self.focused_output {
            if let Some(window_ids) = self.windows_by_output.get_mut(&output_id) {
                if let Some(focused_id) = self.focused_window {
                    let ids_vec: Vec<_> = window_ids.iter().cloned().collect();
                    if ids_vec.is_empty() {
                        return;
                    }

                    let focused_idx = match ids_vec.iter().position(|&id| id == focused_id) {
                        Some(idx) => idx,
                        None => return,
                    };

                    let next_idx = (focused_idx + 1) % ids_vec.len();
                    let next_id = ids_vec[next_idx];
                    window_ids.remove(&focused_id);
                    window_ids.remove(&next_id);
                    window_ids.insert(focused_id);
                    window_ids.insert(next_id);

                    log::info!("Swapped window {} with {}", focused_id, next_id);
                }
            }
        }
    }

    pub fn swap_prev(&mut self) {
        if let Some(output_id) = self.focused_output {
            if let Some(window_ids) = self.windows_by_output.get_mut(&output_id) {
                if let Some(focused_id) = self.focused_window {
                    let ids_vec: Vec<_> = window_ids.iter().cloned().collect();
                    if ids_vec.is_empty() {
                        return;
                    }

                    let focused_idx = match ids_vec.iter().position(|&id| id == focused_id) {
                        Some(idx) => idx,
                        None => return,
                    };

                    let prev_idx = if focused_idx == 0 {
                        ids_vec.len() - 1
                    } else {
                        focused_idx - 1
                    };

                    let prev_id = ids_vec[prev_idx];
                    window_ids.remove(&focused_id);
                    window_ids.remove(&prev_id);
                    window_ids.insert(focused_id);
                    window_ids.insert(prev_id);

                    log::info!("Swapped window {} with {}", focused_id, prev_id);
                }
            }
        }
    }

    pub fn promote(&mut self) {
        if let Some(output_id) = self.focused_output {
            if let Some(window_ids) = self.windows_by_output.get_mut(&output_id) {
                if let Some(focused_id) = self.focused_window {
                    window_ids.remove(&focused_id);
                    let master_id = window_ids.iter().next().copied();
                    window_ids.insert(focused_id);

                    if let Some(old_master) = master_id {
                        if old_master != focused_id {
                            window_ids.remove(&old_master);
                            window_ids.insert(old_master);
                        }
                    }

                    log::info!("Promoted window {} to master", focused_id);
                }
            }
        }
    }

    // === Interactive Operations ===

    pub fn start_move(&mut self, seat_id: SeatId) {
        if let Some(window_id) = self.focused_window {
            if let Some(window) = self.windows.get(&window_id) {
                self.active_operation = Some(ActiveOperation {
                    window_id,
                    seat_id,
                    operation_type: OperationType::Move,
                    initial_x: window.x,
                    initial_y: window.y,
                    initial_width: window.width,
                    initial_height: window.height,
                });
            }
        }
    }

    pub fn start_resize(&mut self, seat_id: SeatId) {
        if let Some(window_id) = self.focused_window {
            if let Some(window) = self.windows.get(&window_id) {
                self.active_operation = Some(ActiveOperation {
                    window_id,
                    seat_id,
                    operation_type: OperationType::Resize,
                    initial_x: window.x,
                    initial_y: window.y,
                    initial_width: window.width,
                    initial_height: window.height,
                });
            }
        }
    }

    pub fn end_operation(&mut self) {
        self.active_operation = None;
    }

    // === Workspace Management ===

    pub fn switch_workspace(&mut self, workspace_id: u32, output_id: OutputId) {
        let old_workspace = self.current_workspace.get(&output_id).copied().unwrap_or(0);

        if workspace_id < self.workspace_count {
            self.current_workspace.insert(output_id, workspace_id);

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

            self.update_layout(output_id);
        }
    }

    pub fn move_to_workspace(&mut self, workspace_id: u32) {
        if let Some(window_id) = self.focused_window {
            if let Some(output_id) = self.focused_output {
                if workspace_id < self.workspace_count {
                    self.window_workspace.insert(window_id, workspace_id);
                    self.update_layout(output_id);
                }
            }
        }
    }

    /// Get the active workspace for an output
    pub fn get_active_workspace(&self, output_id: OutputId) -> Option<Arc<Mutex<Workspace>>> {
        let workspace_id = self.current_workspace.get(&output_id)?;
        self.workspaces.get(&output_id)?.get(workspace_id).cloned()
    }

    // === Event Bus ===

    pub fn event_bus(&self) -> &Arc<EventBus> {
        &self.event_bus
    }
}

fn main() {
    env_logger::init();
    info!("River PWM starting...");

    let mut wm = WindowManager::new();
    wm.run();

    info!("River PWM exited");
}
