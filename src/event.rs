//! Event topics for River PWM
//!
//! All event topics defined here for type safety and discoverability.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// All event topics
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Topic {
    // Window lifecycle
    WindowCreated,
    WindowClosed,
    WindowFocused,

    // Output lifecycle
    OutputCreated,
    OutputRemoved,

    // Seat lifecycle
    SeatCreated,
    SeatRemoved,

    // Pointer events
    PointerEnter,
    PointerLeave,

    // Workspace events
    WorkspaceSwitched,

    // Operation events
    OperationStarted,
    OperationEnded,

    // Lifecycle events
    LifecycleManageStart,
    LifecycleRenderStart,
    LifecycleSessionLocked,
    LifecycleSessionUnlocked,

    // Command events
    CommandCloseWindow,
    CommandQuit,
    CommandToggleFullscreen,
    CommandFocusNext,
    CommandFocusPrev,
    CommandSwapNext,
    CommandSwapPrev,
    CommandPromote,
    CommandCycleLayout,
    CommandCycleLayoutReverse,
    CommandToggleFloating,
    CommandToggleAllFloating,
    CommandSwitchWorkspace { workspace_id: u32 },
    CommandMoveToWorkspace { workspace_id: u32 },
    CommandSpawnTerminal,
    CommandSpawnLauncher,
    CommandStartMove,
    CommandStartResize,

    // Focus state notifications
    FocusChanged,
    FocusOutputChanged,
    LayoutChanged,
}

/// Event data structures
#[derive(Debug, Clone, PartialEq)]
pub struct WindowCreatedData {
    pub window_id: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct WindowClosedData {
    pub window_id: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct OutputCreatedData {
    pub output_id: u32,
    pub name: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct OutputRemovedData {
    pub output_id: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SeatCreatedData {
    pub seat_id: u32,
    pub name: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SeatRemovedData {
    pub seat_id: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PointerEnterData {
    pub window_id: u32,
    pub in_operation: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FocusChangedData {
    pub window_id: Option<u32>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FocusedOutputChangedData {
    pub output_id: Option<u32>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct WorkspaceSwitchedData {
    pub current_workspace: u32,
    pub old_workspace: u32,
    pub output_name: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LayoutChangedData {
    pub layout_name: String,
}

/// Event with optional data
#[derive(Debug, Clone, PartialEq)]
pub enum LifecycleEvent {
    SessionLocked,
    SessionUnlocked,
}

/// Event with optional data
#[derive(Debug, Clone, PartialEq)]
pub enum Event {
    // Lifecycle
    LifecycleManageStart,
    LifecycleRenderStart,
    Lifecycle(LifecycleEvent),

    // Window lifecycle
    WindowCreated(WindowCreatedData),
    WindowClosed(WindowClosedData),

    // Output lifecycle
    OutputCreated(OutputCreatedData),
    OutputRemoved(OutputRemovedData),

    // Seat lifecycle
    SeatCreated(SeatCreatedData),
    SeatRemoved(SeatRemovedData),

    // Pointer events
    PointerEnter(PointerEnterData),
    PointerLeave,

    // Focus events
    FocusChanged(FocusChangedData),
    FocusedOutputChanged(FocusedOutputChangedData),

    // Workspace events
    WorkspaceSwitched(WorkspaceSwitchedData),

    // Layout events
    LayoutChanged(LayoutChangedData),

    // Command events
    CommandCloseWindow,
    CommandQuit,
    CommandToggleFullscreen,
    CommandFocusNext,
    CommandFocusPrev,
    CommandSwapNext,
    CommandSwapPrev,
    CommandPromote,
    CommandCycleLayout,
    CommandCycleLayoutReverse,
    CommandToggleFloating,
    CommandToggleAllFloating,
    CommandSwitchWorkspace { workspace_id: u32 },
    CommandMoveToWorkspace { workspace_id: u32 },
    CommandSpawnTerminal,
    CommandSpawnLauncher,
    CommandStartMove,
    CommandStartResize,

    // Operation events
    OperationStarted,
    OperationEnded,
}

/// Simple pub/sub event bus
#[derive(Default)]
pub struct EventBus {
    handlers: Arc<Mutex<HashMap<Topic, Vec<Box<dyn Fn(&Event) + Send + Sync>>>>>,
}

impl EventBus {
    pub fn new() -> Self {
        Self {
            handlers: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub fn subscribe<F>(&self, topic: Topic, handler: F)
    where
        F: Fn(&Event) + Send + Sync + 'static,
    {
        let mut handlers = self.handlers.lock().unwrap();
        handlers
            .entry(topic)
            .or_insert_with(Vec::new)
            .push(Box::new(handler));
    }

    pub fn publish(&self, event: &Event) {
        let topic = self.topic_from_event(event);
        {
            let handlers = self.handlers.lock().unwrap();
            if let Some(handler_list) = handlers.get(&topic) {
                for handler in handler_list.iter() {
                    handler(event);
                }
            }
        }
    }

    fn topic_from_event(&self, event: &Event) -> Topic {
        match event {
            Event::LifecycleManageStart => Topic::LifecycleManageStart,
            Event::LifecycleRenderStart => Topic::LifecycleRenderStart,
            Event::Lifecycle(LifecycleEvent::SessionLocked) => Topic::LifecycleSessionLocked,
            Event::Lifecycle(LifecycleEvent::SessionUnlocked) => Topic::LifecycleSessionUnlocked,
            Event::WindowCreated(_) => Topic::WindowCreated,
            Event::WindowClosed(_) => Topic::WindowClosed,
            Event::OutputCreated(_) => Topic::OutputCreated,
            Event::OutputRemoved(_) => Topic::OutputRemoved,
            Event::SeatCreated(_) => Topic::SeatCreated,
            Event::SeatRemoved(_) => Topic::SeatRemoved,
            Event::PointerEnter(_) => Topic::PointerEnter,
            Event::PointerLeave => Topic::PointerLeave,
            Event::FocusChanged(_) => Topic::FocusChanged,
            Event::FocusedOutputChanged(_) => Topic::FocusOutputChanged,
            Event::WorkspaceSwitched(_) => Topic::WorkspaceSwitched,
            Event::LayoutChanged(_) => Topic::LayoutChanged,
            Event::CommandCloseWindow => Topic::CommandCloseWindow,
            Event::CommandQuit => Topic::CommandQuit,
            Event::CommandToggleFullscreen => Topic::CommandToggleFullscreen,
            Event::CommandFocusNext => Topic::CommandFocusNext,
            Event::CommandFocusPrev => Topic::CommandFocusPrev,
            Event::CommandSwapNext => Topic::CommandSwapNext,
            Event::CommandSwapPrev => Topic::CommandSwapPrev,
            Event::CommandPromote => Topic::CommandPromote,
            Event::CommandCycleLayout => Topic::CommandCycleLayout,
            Event::CommandCycleLayoutReverse => Topic::CommandCycleLayoutReverse,
            Event::CommandToggleFloating => Topic::CommandToggleFloating,
            Event::CommandToggleAllFloating => Topic::CommandToggleAllFloating,
            Event::CommandSwitchWorkspace { .. } => {
                Topic::CommandSwitchWorkspace { workspace_id: 0 }
            }
            Event::CommandMoveToWorkspace { .. } => {
                Topic::CommandMoveToWorkspace { workspace_id: 0 }
            }
            Event::CommandSpawnTerminal => Topic::CommandSpawnTerminal,
            Event::CommandSpawnLauncher => Topic::CommandSpawnLauncher,
            Event::CommandStartMove => Topic::CommandStartMove,
            Event::CommandStartResize => Topic::CommandStartResize,
            Event::OperationStarted => Topic::OperationStarted,
            Event::OperationEnded => Topic::OperationEnded,
        }
    }
}
