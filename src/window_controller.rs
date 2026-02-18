//! Window Controller Module
//!
//! Handles window lifecycle commands (close, fullscreen, quit).

use std::sync::{Arc, RwLock};

use crate::event::{Event, EventBus};
use crate::objects::{OutputId, WindowId};

/// Window controller for handling window lifecycle commands
pub struct WindowController {
    event_bus: Arc<EventBus>,
    focused_window: RwLock<Option<WindowId>>,
    focused_output: RwLock<Option<OutputId>>,
}

impl WindowController {
    pub fn new(event_bus: Arc<EventBus>) -> Self {
        let controller = Self {
            event_bus,
            focused_window: RwLock::new(None),
            focused_output: RwLock::new(None),
        };
        controller.setup_subscriptions();
        controller
    }

    fn setup_subscriptions(&self) {
        // Subscribe to focus changes
        // These would be set up with actual event handlers
        // For now, we provide the interface
    }

    pub fn set_focused_window(&self, window_id: Option<WindowId>) {
        *self.focused_window.write().unwrap() = window_id;
    }

    pub fn set_focused_output(&self, output_id: Option<OutputId>) {
        *self.focused_output.write().unwrap() = output_id;
    }

    /// Handle close window command
    pub fn close_window(&self) {
        if let Some(window_id) = *self.focused_window.read().unwrap() {
            self.event_bus
                .publish(&Event::WindowClosed(crate::event::WindowClosedData {
                    window_id,
                }));
        }
    }

    /// Handle toggle fullscreen command
    pub fn toggle_fullscreen(&self) {
        if let Some(window_id) = *self.focused_window.read().unwrap() {
            self.event_bus.publish(&Event::CommandToggleFullscreen);
        }
    }

    /// Handle quit command
    pub fn quit(&self) {
        self.event_bus.publish(&Event::CommandQuit);
    }

    /// Get current focused window
    pub fn focused_window(&self) -> Option<WindowId> {
        *self.focused_window.read().unwrap()
    }

    /// Get current focused output
    pub fn focused_output(&self) -> Option<OutputId> {
        *self.focused_output.read().unwrap()
    }
}

impl Default for WindowController {
    fn default() -> Self {
        Self::new(Arc::new(EventBus::new()))
    }
}
