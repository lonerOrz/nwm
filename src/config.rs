//! Configuration module for NWM
//!
//! Loads and manages window manager configuration.

use serde::Deserialize;
use std::path::PathBuf;

#[derive(Debug, Clone, Deserialize)]
pub struct Config {
    pub terminal: String,
    pub launcher: String,
    pub gap: i32,
    pub border_width: i32,
    pub layouts: Vec<String>,
    pub colors: Colors,
    pub decoration: DecorationConfig,
    pub workspaces: u32,
    pub focus_follows_mouse: bool,
    pub mouse_follows_focus: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Colors {
    pub unfocused: [u8; 4],
    pub focused: [u8; 4],
    pub urgent: [u8; 4],
    pub background: [u8; 4],
}

#[derive(Debug, Clone, Deserialize)]
pub struct DecorationConfig {
    pub border_width: i32,
    pub border_radius: i32,
    pub title_height: i32,
    pub font_family: String,
    pub font_size: i32,
    pub show_title: bool,
    pub repeat_delay: i32,
    pub repeat_rate: i32,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            terminal: "foot".into(),
            launcher: "fuzzel".into(),
            gap: 4,
            border_width: 2,
            layouts: vec!["tile".into(), "grid".into(), "monocle".into()],
            colors: Colors::default(),
            decoration: DecorationConfig::default(),
            workspaces: 9,
            focus_follows_mouse: true,
            mouse_follows_focus: false,
        }
    }
}

impl Default for Colors {
    fn default() -> Self {
        Self {
            unfocused: [0x4C, 0x4C, 0x4C, 0xFF],
            focused: [0x52, 0x94, 0xE2, 0xFF],
            urgent: [0xFF, 0x55, 0x55, 0xFF],
            background: [0x1E, 0x1E, 0x1E, 0xFF],
        }
    }
}

impl Default for DecorationConfig {
    fn default() -> Self {
        Self {
            border_width: 2,
            border_radius: 0,
            title_height: 24,
            font_family: "sans-serif".into(),
            font_size: 12,
            show_title: true,
            repeat_delay: 600,
            repeat_rate: 25,
        }
    }
}

impl Config {
    pub fn load(path: Option<PathBuf>) -> Self {
        let path = path.unwrap_or_else(|| {
            let mut p = dirs::config_dir().unwrap_or_else(|| PathBuf::from("."));
            p.push("nwm");
            p.push("config.toml");
            p
        });

        if path.exists() {
            match std::fs::read_to_string(&path) {
                Ok(content) => toml::from_str(&content).unwrap_or_default(),
                Err(_) => Self::default(),
            }
        } else {
            Self::default()
        }
    }
}
