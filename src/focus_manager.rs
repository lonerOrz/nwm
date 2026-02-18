//! Focus Manager Module
//!
//! Handles window and output focus tracking and management.

use crate::objects::{OutputId, WindowId, Workspace};
use std::collections::HashMap;
use std::fmt;
use std::sync::{Arc, Mutex, RwLock};

/// Callback to get the active workspace for an output
pub type GetActiveWorkspaceFn =
    Box<dyn Fn(OutputId) -> Option<Arc<Mutex<dyn WorkspaceFocus + Send + Sync>>> + Send + Sync>;

/// Trait for workspaces that support focus navigation
pub trait WorkspaceFocus {
    /// Get the currently focused window in this workspace
    fn focused_window(&self) -> Option<WindowId>;

    /// Focus the next window in this workspace
    fn focus_next(&mut self);

    /// Focus the previous window in this workspace
    fn focus_prev(&mut self);

    /// Get all window IDs in this workspace
    fn windows(&self) -> Vec<WindowId>;
}

/// Focus manager configuration
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FocusManagerConfig {
    pub focus_follows_mouse: bool,
}

impl Default for FocusManagerConfig {
    fn default() -> Self {
        Self {
            focus_follows_mouse: true,
        }
    }
}

/// Focus manager state
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FocusState {
    pub focused_window: Option<WindowId>,
    pub focused_output: Option<OutputId>,
}

/// Focus manager for tracking window and output focus
#[derive(Default)]
pub struct FocusManager {
    /// Callbacks for focus changes
    callbacks: Arc<RwLock<HashMap<&'static str, Vec<Arc<dyn Fn(&FocusState) + Send + Sync>>>>>,
    /// Configuration
    config: FocusManagerConfig,
    /// Current focus state
    state: Mutex<FocusState>,
    /// Window to workspace mapping
    window_workspaces: Mutex<HashMap<WindowId, u32>>,
    /// Output workspaces
    output_workspaces: Mutex<HashMap<OutputId, u32>>,
    /// Callback to get active workspace for an output
    get_active_workspace: Option<GetActiveWorkspaceFn>,
}

impl FocusManager {
    /// Create new focus manager
    pub fn new(config: FocusManagerConfig) -> Self {
        Self {
            callbacks: Arc::new(RwLock::new(HashMap::new())),
            config,
            state: Mutex::new(FocusState {
                focused_window: None,
                focused_output: None,
            }),
            window_workspaces: Mutex::new(HashMap::new()),
            output_workspaces: Mutex::new(HashMap::new()),
            get_active_workspace: None,
        }
    }

    /// Set the callback for getting active workspace
    pub fn set_get_active_workspace(&mut self, callback: GetActiveWorkspaceFn) {
        self.get_active_workspace = Some(callback);
    }

    /// Subscribe to focus changes
    pub fn subscribe(&self, name: &'static str, callback: Arc<dyn Fn(&FocusState) + Send + Sync>) {
        let mut subs = self.callbacks.write().unwrap();
        subs.entry(name).or_insert_with(Vec::new).push(callback);
    }

    /// Notify subscribers of focus change
    fn notify(&self) {
        let state = self.state.lock().unwrap();
        let subs = self.callbacks.read().unwrap();
        for callbacks in subs.values() {
            for callback in callbacks {
                callback(&state);
            }
        }
    }

    /// Set the focused window
    pub fn set_focused_window(&self, window_id: Option<WindowId>) {
        let mut state = self.state.lock().unwrap();
        state.focused_window = window_id;
        self.notify();
    }

    /// Set the focused output
    pub fn set_focused_output(&self, output_id: Option<OutputId>) {
        let mut state = self.state.lock().unwrap();
        state.focused_output = output_id;
        self.notify();
    }

    /// Handle pointer enter event (focus follows mouse)
    pub fn on_pointer_enter(&self, window_id: WindowId, in_operation: bool) {
        if self.config.focus_follows_mouse && !in_operation {
            self.set_focused_window(Some(window_id));
        }
    }

    /// Handle window created event
    pub fn on_window_created(&self, window_id: WindowId, workspace_id: u32) {
        // Track window's workspace
        let mut mapping = self.window_workspaces.lock().unwrap();
        mapping.insert(window_id, workspace_id);

        // Focus the new window
        self.set_focused_window(Some(window_id));
    }

    /// Handle window closed event
    pub fn on_window_closed(&self, window_id: WindowId) {
        // Remove from workspace mapping
        let mut mapping = self.window_workspaces.lock().unwrap();
        mapping.remove(&window_id);

        // Update focus if this was the focused window
        let mut state = self.state.lock().unwrap();
        if state.focused_window == Some(window_id) {
            state.focused_window = None;
            self.notify();
        }
    }

    /// Handle output created event
    pub fn on_output_created(&self, output_id: OutputId, initial_workspace: u32) {
        let mut state = self.state.lock().unwrap();

        // Track output's workspace
        let mut workspaces = self.output_workspaces.lock().unwrap();
        workspaces.insert(output_id, initial_workspace);

        // Set as focused if none
        if state.focused_output.is_none() {
            state.focused_output = Some(output_id);
            self.notify();
        }
    }

    /// Handle output removed event
    pub fn on_output_removed(&self, output_id: OutputId) {
        let mut state = self.state.lock().unwrap();
        let mut workspaces = self.output_workspaces.lock().unwrap();

        workspaces.remove(&output_id);

        if state.focused_output == Some(output_id) {
            state.focused_output = None;
            self.notify();
        }
    }

    /// Handle focus next command - returns whether focus changed
    pub fn focus_next(&mut self) -> bool {
        let state = self.state.lock().unwrap();

        let output_id = match state.focused_output {
            Some(id) => id,
            None => return false,
        };

        let workspace_cb = match &self.get_active_workspace {
            Some(cb) => cb,
            None => return false,
        };

        if let Some(workspace) = workspace_cb(output_id) {
            let mut workspace = workspace.lock().unwrap();
            workspace.focus_next();

            if let Some(new_focus) = workspace.focused_window() {
                drop(state);
                self.set_focused_window(Some(new_focus));
                return true;
            }
        }

        false
    }

    /// Handle focus prev command - returns whether focus changed
    pub fn focus_prev(&mut self) -> bool {
        let state = self.state.lock().unwrap();

        let output_id = match state.focused_output {
            Some(id) => id,
            None => return false,
        };

        let workspace_cb = match &self.get_active_workspace {
            Some(cb) => cb,
            None => return false,
        };

        if let Some(workspace) = workspace_cb(output_id) {
            let mut workspace = workspace.lock().unwrap();
            workspace.focus_prev();

            if let Some(new_focus) = workspace.focused_window() {
                drop(state);
                self.set_focused_window(Some(new_focus));
                return true;
            }
        }

        false
    }

    /// Handle workspace switch
    pub fn on_workspace_switched(&self, output_id: OutputId, new_workspace: u32) {
        let mut workspaces = self.output_workspaces.lock().unwrap();
        workspaces.insert(output_id, new_workspace);
        self.notify();
    }

    /// Get the currently focused window
    pub fn get_focused_window(&self) -> Option<WindowId> {
        self.state.lock().unwrap().focused_window
    }

    /// Get the currently focused output
    pub fn get_focused_output(&self) -> Option<OutputId> {
        self.state.lock().unwrap().focused_output
    }

    /// Get current state
    pub fn state(&self) -> FocusState {
        self.state.lock().unwrap().clone()
    }
}

impl fmt::Debug for FocusManager {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let state = self.state.lock().unwrap();
        f.debug_struct("FocusManager")
            .field("focused_window", &state.focused_window)
            .field("focused_output", &state.focused_output)
            .finish()
    }
}

impl WorkspaceFocus for Workspace {
    fn focused_window(&self) -> Option<WindowId> {
        self.focused_window
    }

    fn focus_next(&mut self) {
        if !self.windows.is_empty() {
            let current_idx = self
                .focused_window
                .and_then(|fw| self.windows.iter().position(|&w| w == fw));

            let next_idx = match current_idx {
                Some(idx) => (idx + 1) % self.windows.len(),
                None => 0,
            };

            self.focused_window = Some(self.windows[next_idx]);
        }
    }

    fn focus_prev(&mut self) {
        if !self.windows.is_empty() {
            let current_idx = self
                .focused_window
                .and_then(|fw| self.windows.iter().position(|&w| w == fw));

            let prev_idx = match current_idx {
                Some(0) => self.windows.len() - 1,
                Some(idx) => idx - 1,
                None => self.windows.len() - 1,
            };

            self.focused_window = Some(self.windows[prev_idx]);
        }
    }

    fn windows(&self) -> Vec<WindowId> {
        self.windows.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::{FocusManager, FocusManagerConfig, WorkspaceFocus};
    use std::sync::{Arc, Mutex};

    /// Mock workspace for testing focus navigation
    struct MockWorkspace {
        windows: Vec<u32>,
        focused_index: usize,
    }

    impl MockWorkspace {
        fn new(windows: Vec<u32>) -> Self {
            Self {
                windows,
                focused_index: 0,
            }
        }
    }

    impl WorkspaceFocus for MockWorkspace {
        fn focused_window(&self) -> Option<u32> {
            self.windows.get(self.focused_index).copied()
        }

        fn focus_next(&mut self) {
            if !self.windows.is_empty() {
                self.focused_index = (self.focused_index + 1) % self.windows.len();
            }
        }

        fn focus_prev(&mut self) {
            if !self.windows.is_empty() {
                self.focused_index = if self.focused_index == 0 {
                    self.windows.len() - 1
                } else {
                    self.focused_index - 1
                };
            }
        }

        fn windows(&self) -> Vec<u32> {
            self.windows.clone()
        }
    }

    fn create_workspace(windows: Vec<u32>) -> Arc<Mutex<dyn WorkspaceFocus + Send + Sync>> {
        Arc::new(Mutex::new(MockWorkspace::new(windows)))
    }

    #[test]
    fn test_focus_next_with_no_output() {
        let config = FocusManagerConfig::default();
        let mut fm = FocusManager::new(config);

        // No output focused, should return false
        assert_eq!(fm.focus_next(), false);
        assert_eq!(fm.focus_prev(), false);
    }

    #[test]
    fn test_focus_next_with_empty_workspace() {
        let config = FocusManagerConfig::default();
        let mut fm = FocusManager::new(config);

        // Set up workspace callback that returns None (empty workspace)
        let empty_workspace = create_workspace(vec![]);

        fm.set_get_active_workspace(Box::new(move |_| Some(empty_workspace.clone())));
        fm.set_focused_output(Some(1));

        // No windows to focus, should return false
        assert_eq!(fm.focus_next(), false);
    }

    #[test]
    fn test_focus_next_with_windows() {
        let config = FocusManagerConfig::default();
        let mut fm = FocusManager::new(config);

        // Create workspace with 3 windows
        let workspace = create_workspace(vec![1, 2, 3]);

        fm.set_get_active_workspace(Box::new(move |_| Some(workspace.clone())));
        fm.set_focused_output(Some(1));

        // Initially focused on window 1 (index 0)
        assert_eq!(fm.get_focused_window(), Some(1));

        // Focus next should move to window 2
        assert_eq!(fm.focus_next(), true);
        assert_eq!(fm.get_focused_window(), Some(2));

        // Focus next should move to window 3
        assert_eq!(fm.focus_next(), true);
        assert_eq!(fm.get_focused_window(), Some(3));

        // Focus next should wrap to window 1
        assert_eq!(fm.focus_next(), true);
        assert_eq!(fm.get_focused_window(), Some(1));
    }

    #[test]
    fn test_focus_prev_with_windows() {
        let config = FocusManagerConfig::default();
        let mut fm = FocusManager::new(config);

        // Create workspace with 3 windows
        let workspace = create_workspace(vec![1, 2, 3]);

        fm.set_get_active_workspace(Box::new(move |_| Some(workspace.clone())));
        fm.set_focused_output(Some(1));

        // Initially focused on window 1 (index 0)
        assert_eq!(fm.get_focused_window(), Some(1));

        // Focus prev should wrap to window 3
        assert_eq!(fm.focus_prev(), true);
        assert_eq!(fm.get_focused_window(), Some(3));

        // Focus prev should move to window 2
        assert_eq!(fm.focus_prev(), true);
        assert_eq!(fm.get_focused_window(), Some(2));

        // Focus prev should move to window 1
        assert_eq!(fm.focus_prev(), true);
        assert_eq!(fm.get_focused_window(), Some(1));
    }

    #[test]
    fn test_focus_with_single_window() {
        let config = FocusManagerConfig::default();
        let mut fm = FocusManager::new(config);

        // Create workspace with 1 window
        let workspace = create_workspace(vec![42]);

        fm.set_get_active_workspace(Box::new(move |_| Some(workspace.clone())));
        fm.set_focused_output(Some(1));

        // Focus next should stay on the same window
        assert_eq!(fm.focus_next(), true);
        assert_eq!(fm.get_focused_window(), Some(42));

        // Focus prev should stay on the same window
        assert_eq!(fm.focus_prev(), true);
        assert_eq!(fm.get_focused_window(), Some(42));
    }
}
