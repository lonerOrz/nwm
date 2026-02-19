//! Event bus for pub/sub communication

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

pub type EventCallback = Box<dyn Fn(&str, &[&str]) + Send + Sync>;

pub struct EventBus {
    subscribers: Arc<Mutex<HashMap<String, Vec<EventCallback>>>>,
}

impl EventBus {
    pub fn new() -> Self {
        Self {
            subscribers: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub fn subscribe(&self, topic: &str, callback: EventCallback) {
        let mut subs = self.subscribers.lock().unwrap();
        subs.entry(topic.to_string())
            .or_insert_with(Vec::new)
            .push(callback);
    }

    pub fn publish(&self, topic: &str, args: &[&str]) {
        let subs = self.subscribers.lock().unwrap();
        if let Some(callbacks) = subs.get(topic) {
            for callback in callbacks {
                callback(topic, args);
            }
        }
    }
}

impl Default for EventBus {
    fn default() -> Self {
        Self::new()
    }
}

// Predefined event topics
pub mod topics {
    pub const WINDOW_CREATED: &str = "window::created";
    pub const WINDOW_CLOSED: &str = "window::closed";
    pub const OUTPUT_CREATED: &str = "output::created";
    pub const OUTPUT_REMOVED: &str = "output::removed";
    pub const SEAT_CREATED: &str = "seat::created";
    pub const SEAT_REMOVED: &str = "seat::removed";
    pub const WORKSPACE_CHANGED: &str = "workspace::changed";
    pub const LAYOUT_CHANGED: &str = "layout::changed";
    pub const FOCUS_CHANGED: &str = "focus::changed";
    pub const SESSION_LOCKED: &str = "session::locked";
    pub const SESSION_UNLOCKED: &str = "session::unlocked";
}
