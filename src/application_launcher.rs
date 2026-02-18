//! Application Launcher Module
//!
//! Spawns applications in response to command events.

use std::process::Command;
use std::sync::Arc;

use crate::event::EventBus;

/// Application launcher for spawning programs
pub struct ApplicationLauncher {
    event_bus: Arc<EventBus>,
    terminal: String,
    launcher: String,
}

impl ApplicationLauncher {
    pub fn new(event_bus: Arc<EventBus>, terminal: String, launcher: String) -> Self {
        let launcher = Self {
            event_bus,
            terminal,
            launcher,
        };
        launcher.setup_subscriptions();
        launcher
    }

    fn setup_subscriptions(&self) {
        // Subscribe to spawn commands
    }

    /// Spawn terminal
    pub fn spawn_terminal(&self) {
        self.spawn(&self.terminal);
    }

    /// Spawn launcher
    pub fn spawn_launcher(&self) {
        self.spawn(&self.launcher);
    }

    /// Spawn a program
    fn spawn(&self, command: &str) {
        match Command::new("sh").arg("-c").arg(command).spawn() {
            Ok(_child) => {
                log::info!("Spawned: {}", command);
            }
            Err(e) => {
                log::error!("Failed to spawn {}: {}", command, e);
            }
        }
    }

    /// Update terminal command
    pub fn set_terminal(&mut self, terminal: String) {
        self.terminal = terminal;
    }

    /// Update launcher command
    pub fn set_launcher(&mut self, launcher: String) {
        self.launcher = launcher;
    }
}

impl Default for ApplicationLauncher {
    fn default() -> Self {
        Self::new(
            Arc::new(EventBus::new()),
            "foot".to_string(),
            "fuzzel".to_string(),
        )
    }
}
