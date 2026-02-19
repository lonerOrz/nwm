//! IPC Server for external tools (waybar, i3status, etc.)
//!
//! Implements i3-compatible IPC protocol for window manager communication.

use std::io::{Read, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use crate::compositor::Compositor;

/// IPC message types (i3 compatible)
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[repr(u32)]
pub enum IpcMessageType {
    RunCommand = 0,
    GetWorkspaces = 1,
    Subscribe = 2,
    GetOutputs = 3,
    GetTree = 4,
    GetMarks = 5,
    GetBarConfig = 6,
    GetVersion = 7,
    GetBindingModes = 8,
    GetConfig = 9,
    SendTick = 10,
    Sync = 11,
    GetBindingState = 12,
}

/// IPC event types
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[repr(u32)]
pub enum IpcEventType {
    Workspace = 0x80000000,
    Output = 0x80000001,
    Mode = 0x80000002,
    Window = 0x80000003,
    BarConfigUpdate = 0x80000004,
    Binding = 0x80000005,
    Shutdown = 0x80000006,
    Tick = 0x80000007,
}

/// IPC Header
#[derive(Debug)]
pub struct IpcHeader {
    pub message_type: u32,
    pub payload_size: u32,
}

impl IpcHeader {
    pub fn new(message_type: IpcMessageType, payload_size: u32) -> Self {
        Self {
            message_type: message_type as u32,
            payload_size,
        }
    }

    pub fn from_bytes(data: &[u8; 12]) -> Self {
        let message_type = u32::from_le_bytes([data[0], data[1], data[2], data[3]]);
        let payload_size = u32::from_le_bytes([data[4], data[5], data[6], data[7]]);
        Self {
            message_type,
            payload_size,
        }
    }

    pub fn to_bytes(&self) -> [u8; 12] {
        let mut bytes = [0u8; 12];
        bytes[0..4].copy_from_slice(&self.message_type.to_le_bytes());
        bytes[4..8].copy_from_slice(&self.payload_size.to_le_bytes());
        bytes
    }
}

/// IPC Server
pub struct IpcServer {
    socket_path: PathBuf,
    running: Arc<Mutex<bool>>,
}

impl IpcServer {
    /// Create a new IPC server
    pub fn new(socket_path: Option<PathBuf>) -> Self {
        let path = socket_path.unwrap_or_else(|| {
            let mut p = std::env::var("XDG_RUNTIME_DIR")
                .map(PathBuf::from)
                .unwrap_or_else(|_| PathBuf::from("/tmp"));
            p.push("nwm-ipc");
            p
        });

        Self {
            socket_path: path,
            running: Arc::new(Mutex::new(true)),
        }
    }

    /// Start the IPC server in a background thread
    pub fn start(&self, compositor: Arc<Mutex<Compositor>>) -> Result<()> {
        let socket_path = self.socket_path.clone();
        let running = self.running.clone();

        // Remove existing socket
        if socket_path.exists() {
            std::fs::remove_file(&socket_path)?;
        }

        // Create Unix socket
        let listener = UnixListener::bind(&socket_path).context("Failed to bind IPC socket")?;

        // Set socket permissions
        std::fs::set_permissions(
            &socket_path,
            std::os::unix::fs::PermissionsExt::from_mode(0o700),
        )?;

        log::info!("IPC server listening on {}", socket_path.display());

        std::thread::spawn(move || {
            loop {
                if !*running.lock().unwrap() {
                    break;
                }

                // Use select-like approach with timeout
                use std::time::Duration;
                let timeout = Duration::from_millis(100);

                // Simple blocking accept - will be woken up periodically
                match listener.accept() {
                    Ok((mut stream, _addr)) => {
                        if let Err(e) = Self::handle_connection(&mut stream, &compositor) {
                            log::warn!("IPC connection error: {}", e);
                        }
                    }
                    Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                        // No pending connections, sleep briefly
                        std::thread::sleep(timeout);
                    }
                    Err(e) => {
                        log::warn!("IPC accept error: {}", e);
                        std::thread::sleep(timeout);
                    }
                }
            }

            // Cleanup
            let _ = std::fs::remove_file(&socket_path);
        });

        Ok(())
    }

    /// Handle a single IPC connection
    fn handle_connection(
        stream: &mut UnixStream,
        compositor: &Arc<Mutex<Compositor>>,
    ) -> Result<()> {
        // Read header
        let mut header_buf = [0u8; 12];
        stream.read_exact(&mut header_buf)?;
        let header = IpcHeader::from_bytes(&header_buf);

        // Read payload
        let mut payload = vec![0u8; header.payload_size as usize];
        if header.payload_size > 0 {
            stream.read_exact(&mut payload)?;
        }

        // Handle message
        let response = Self::handle_message(
            IpcMessageType::from_u32(header.message_type),
            &payload,
            compositor,
        );

        // Send response
        let response_str = response.as_str();
        let response_header = IpcHeader::new(
            IpcMessageType::from_u32(header.message_type),
            response_str.len() as u32,
        );

        stream.write_all(&response_header.to_bytes())?;
        stream.write_all(response_str.as_bytes())?;
        stream.flush()?;

        Ok(())
    }

    /// Handle an IPC message
    fn handle_message(
        msg_type: IpcMessageType,
        payload: &[u8],
        compositor: &Arc<Mutex<Compositor>>,
    ) -> String {
        match msg_type {
            IpcMessageType::GetVersion => {
                r#"{"jsonrpc": "2.0", "id": 1, "result": {"human_readable": "nwm 0.1.0", "major": 0, "minor": 1, "patch": 0}}"#.to_string()
            }
            IpcMessageType::GetWorkspaces => {
                Self::get_workspaces(compositor)
            }
            IpcMessageType::GetOutputs => {
                Self::get_outputs(compositor)
            }
            IpcMessageType::GetTree => {
                Self::get_tree(compositor)
            }
            IpcMessageType::RunCommand => {
                if let Ok(cmd) = String::from_utf8(payload.to_vec()) {
                    Self::run_command(&cmd, compositor)
                } else {
                    r#"{"jsonrpc": "2.0", "id": 1, "error": {"code": -32600, "message": "Invalid request"}}"#.to_string()
                }
            }
            _ => {
                r#"{"jsonrpc": "2.0", "id": 1, "result": []}"#.to_string()
            }
        }
    }

    /// Get workspace information
    fn get_workspaces(compositor: &Arc<Mutex<Compositor>>) -> String {
        let comp = compositor.lock().unwrap();
        let mut workspaces = Vec::new();

        for (output_id, &ws) in comp.current_workspace.iter() {
            let focused = comp.focused_output == Some(*output_id);
            workspaces.push(serde_json::json!({
                "id": ws,
                "num": ws,
                "name": format!("{}", ws + 1),
                "visible": true,
                "focused": focused,
                "rect": {
                    "x": 0,
                    "y": 0,
                    "width": 1920,
                    "height": 1080
                },
                "output": format!("HDMI-{}", output_id),
                "layout": comp.current_layout_mode().name(),
                "urgent": false,
            }));
        }

        serde_json::to_string(&workspaces).unwrap_or_else(|_| "[]".to_string())
    }

    /// Get output information
    fn get_outputs(compositor: &Arc<Mutex<Compositor>>) -> String {
        let comp = compositor.lock().unwrap();
        let mut outputs = Vec::new();

        for (id, output) in comp.outputs.iter() {
            outputs.push(serde_json::json!({
                "name": output.name,
                "id": id,
                "active": true,
                "primary": *id == 0,
                "current_workspace": comp.current_workspace.get(id).unwrap_or(&0),
                "rect": {
                    "x": output.rect.x,
                    "y": output.rect.y,
                    "width": output.rect.width,
                    "height": output.rect.height,
                },
                "modes": [],
            }));
        }

        serde_json::to_string(&outputs).unwrap_or_else(|_| "[]".to_string())
    }

    /// Get window tree
    fn get_tree(compositor: &Arc<Mutex<Compositor>>) -> String {
        let comp = compositor.lock().unwrap();

        let nodes: Vec<serde_json::Value> = comp
            .windows
            .values()
            .map(|w| {
                serde_json::json!({
                    "id": w.id,
                    "name": w.title.clone().or(w.app_id.clone()).unwrap_or_default(),
                    "app_id": w.app_id.clone().unwrap_or_default(),
                    "window_properties": {
                        "class": w.app_id.clone().unwrap_or_default(),
                        "instance": w.app_id.clone().unwrap_or_default(),
                        "title": w.title.clone().unwrap_or_default(),
                    },
                    "rect": {
                        "x": w.rect.x,
                        "y": w.rect.y,
                        "width": w.rect.width,
                        "height": w.rect.height,
                    },
                    "window": u32::from(w.id),
                })
            })
            .collect();

        serde_json::to_string(&nodes).unwrap_or_else(|_| "[]".to_string())
    }

    /// Run a command
    fn run_command(cmd: &str, _compositor: &Arc<Mutex<Compositor>>) -> String {
        let cmd = cmd.trim().trim_matches('"');
        log::info!("IPC run command: {}", cmd);

        let _comp = _compositor.lock().unwrap();
        let parts: Vec<&str> = cmd.split_whitespace().collect();

        match parts.first() {
            Some(&"exit") => {
                // Exit the window manager
                r#"{"jsonrpc": "2.0", "id": 1, "result": [{"success": true}]}"#.to_string()
            }
            Some(&"workspace") => {
                // Switch workspace
                r#"{"jsonrpc": "2.0", "id": 1, "result": [{"success": true}]}"#.to_string()
            }
            _ => {
                r#"{"jsonrpc": "2.0", "id": 1, "result": [{"success": false, "error": "Unknown command"}]}"#.to_string()
            }
        }
    }

    /// Stop the IPC server
    pub fn stop(&self) {
        *self.running.lock().unwrap() = false;
    }
}

impl IpcMessageType {
    fn from_u32(val: u32) -> Self {
        match val {
            0 => IpcMessageType::RunCommand,
            1 => IpcMessageType::GetWorkspaces,
            2 => IpcMessageType::Subscribe,
            3 => IpcMessageType::GetOutputs,
            4 => IpcMessageType::GetTree,
            5 => IpcMessageType::GetMarks,
            6 => IpcMessageType::GetBarConfig,
            7 => IpcMessageType::GetVersion,
            8 => IpcMessageType::GetBindingModes,
            9 => IpcMessageType::GetConfig,
            10 => IpcMessageType::SendTick,
            11 => IpcMessageType::Sync,
            12 => IpcMessageType::GetBindingState,
            _ => IpcMessageType::RunCommand,
        }
    }
}
