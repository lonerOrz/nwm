//! Configuration module for NWM
//!
//! Loads and manages window manager configuration.

use serde::Deserialize;
use std::path::PathBuf;

#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct Config {
    /// Terminal emulator command
    pub terminal: String,
    /// Application launcher command
    pub launcher: String,
    /// Gap between windows in pixels
    pub gap: i32,
    /// Border width in pixels
    pub border_width: i32,
    /// Layouts to cycle through
    pub layouts: Vec<String>,
    /// Color configuration
    pub colors: Colors,
    /// Decoration configuration
    pub decoration: DecorationConfig,
    /// Number of workspaces
    pub workspaces: u32,
    /// Focus follows mouse pointer
    pub focus_follows_mouse: bool,
    /// Mouse follows focus
    pub mouse_follows_focus: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            terminal: "foot".to_string(),
            launcher: "fuzzel".to_string(),
            gap: 4,
            border_width: 2,
            layouts: vec![
                "tile".to_string(),
                "grid".to_string(),
                "monocle".to_string(),
                "three-column".to_string(),
                "centered-master".to_string(),
                "tabbed".to_string(),
            ],
            colors: Colors::default(),
            decoration: DecorationConfig::default(),
            workspaces: 9,
            focus_follows_mouse: true,
            mouse_follows_focus: false,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct Colors {
    /// Unfocused window border color
    pub unfocused: [u8; 4],
    /// Focused window border color
    pub focused: [u8; 4],
    /// Urgent window border color
    pub urgent: [u8; 4],
    /// Background color
    pub background: [u8; 4],
}

impl Default for Colors {
    fn default() -> Self {
        Self {
            unfocused: [76, 76, 76, 255],
            focused: [82, 148, 226, 255],
            urgent: [255, 85, 85, 255],
            background: [30, 30, 30, 255],
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct DecorationConfig {
    /// Border width in pixels
    pub border_width: i32,
    /// Border corner radius
    pub border_radius: i32,
    /// Title bar height in pixels
    pub title_height: i32,
    /// Font family for title bar
    pub font_family: String,
    /// Font size in pixels
    pub font_size: i32,
    /// Show title bar
    pub show_title: bool,
    /// Keyboard repeat delay in milliseconds
    pub repeat_delay: i32,
    /// Keyboard repeat rate in Hz
    pub repeat_rate: i32,
}

impl Default for DecorationConfig {
    fn default() -> Self {
        Self {
            border_width: 2,
            border_radius: 0,
            title_height: 24,
            font_family: "sans-serif".to_string(),
            font_size: 12,
            show_title: true,
            repeat_delay: 600,
            repeat_rate: 25,
        }
    }
}

impl Config {
    /// Load configuration from file
    ///
    /// Search order:
    /// 1. User-specified path
    /// 2. ~/.config/nwm/config.toml
    /// 3. Built-in default (resources/config.toml)
    pub fn load(path: Option<PathBuf>) -> Self {
        // Start with default config
        let mut config = Self::default();

        // Try user-specified path first
        if let Some(p) = path {
            if p.exists() {
                if let Ok(content) = std::fs::read_to_string(&p) {
                    if let Ok(user_config) = toml::from_str::<Config>(&content) {
                        log::info!("Loaded config from: {:?}", p);
                        config.merge(user_config);
                        return config;
                    }
                }
            }
        }

        // Try ~/.config/nwm/config.toml
        if let Some(config_dir) = dirs::config_dir() {
            let user_config_path = config_dir.join("nwm").join("config.toml");
            if user_config_path.exists() {
                if let Ok(content) = std::fs::read_to_string(&user_config_path) {
                    if let Ok(user_config) = toml::from_str::<Config>(&content) {
                        log::info!("Loaded config from: {:?}", user_config_path);
                        config.merge(user_config);
                        return config;
                    }
                }
            }
        }

        // Fall back to built-in default
        log::info!("Using built-in default configuration");
        config
    }

    /// Merge another config into this one (user config overrides defaults)
    fn merge(&mut self, other: Config) {
        *self = other;
    }
}
