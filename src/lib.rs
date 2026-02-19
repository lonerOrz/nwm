//! NWM Library
//!
//! A tiling window manager for River Wayland compositor, written in Rust.

pub mod application_launcher;
pub mod binding_manager;
pub mod compositor;
pub mod config;
pub mod decoration;
pub mod event_bus;
pub mod focus_manager;
pub mod ipc;
pub mod layer_shell;
pub mod layout;
pub mod layout_manager;
pub mod node;
pub mod operation_manager;
pub mod output;
pub mod protocol;
pub mod seat;
pub mod shm;
pub mod types;
pub mod wayland_connection;
pub mod window;
pub mod window_controller;

#[cfg(feature = "wayland")]
pub mod wayland;
