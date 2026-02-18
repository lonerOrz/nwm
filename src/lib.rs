//! NWM Library
//!
//! A tiling window manager for River Wayland compositor, written in Rust.

pub mod application_launcher;
pub mod bindings;
pub mod decoration;
pub mod event;
pub mod event_loop;
pub mod focus_manager;
pub mod ipc;
pub mod layout_manager;
pub mod layouts;
pub mod objects;
pub mod operation_manager;
pub mod protocol;
pub mod river;
pub mod river_protocol;
pub mod river_state;
pub mod shm;
pub mod wayland;
pub mod window_controller;
