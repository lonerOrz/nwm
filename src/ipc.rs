//! IPC Server Module
//!
//! i3-compatible IPC server for external tools like Waybar.

use std::collections::HashMap;
use std::io::{Read, Write};
use std::os::unix::net::UnixListener;
use std::os::unix::net::UnixStream;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

/// i3 IPC magic bytes
const MAGIC: &[u8] = b"i3-ipc";

/// Message types (matches i3 IPC protocol)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MessageType {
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

/// Event types (matches i3 IPC protocol)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventType {
    Workspace = 0x80000000,
    Output = 0x80000001,
    Mode = 0x80000002,
    Window = 0x80000003,
    BarConfigUpdate = 0x80000004,
    Binding = 0x80000005,
    Shutdown = 0x80000006,
    Tick = 0x80000007,
}

/// IPC client connection
#[derive(Clone)]
pub struct IpcClient {
    socket: Arc<Mutex<std::os::unix::net::UnixStream>>,
    subscribed_events: Arc<Mutex<Vec<String>>>,
}

impl IpcClient {
    fn new(socket: std::os::unix::net::UnixStream) -> Self {
        Self {
            socket: Arc::new(Mutex::new(socket)),
            subscribed_events: Arc::new(Mutex::new(Vec::new())),
        }
    }

    fn is_subscribed(&self, event: &str) -> bool {
        let events = self.subscribed_events.lock().unwrap();
        events.iter().any(|e| e == event || e == "*")
    }

    fn send_message(&self, msg_type: u32, payload: &[u8]) -> Result<(), std::io::Error> {
        let mut socket = self.socket.lock().unwrap();
        let data_len = payload.len() as u32;

        // Header: magic (6 bytes) + length (4 bytes) + type (4 bytes)
        let mut header = [0u8; 14];
        header[..6].copy_from_slice(MAGIC);
        header[6..10].copy_from_slice(&data_len.to_le_bytes());
        header[10..14].copy_from_slice(&msg_type.to_le_bytes());

        socket.write_all(&header)?;
        if !payload.is_empty() {
            socket.write_all(payload)?;
        }
        Ok(())
    }

    fn recv_message(&self) -> Result<Option<(u32, Vec<u8>)>, std::io::Error> {
        let mut socket = self.socket.lock().unwrap();
        let mut header = [0u8; 14];

        match socket.read_exact(&mut header) {
            Ok(()) => {}
            Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => return Ok(None),
            Err(e) => return Err(e),
        }

        // Verify magic
        if &header[..6] != MAGIC {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "Invalid IPC magic bytes",
            ));
        }

        let len = u32::from_le_bytes(header[6..10].try_into().unwrap());
        let msg_type = u32::from_le_bytes(header[10..14].try_into().unwrap());

        let mut payload = vec![0u8; len as usize];
        socket.read_exact(&mut payload)?;

        Ok(Some((msg_type, payload)))
    }
}

/// IPC server state
pub struct IpcServer {
    running: Arc<AtomicBool>,
    socket_path: String,
    workspace_count: Arc<Mutex<u32>>,
    current_workspace: Arc<Mutex<HashMap<String, u32>>>,
}

impl Default for IpcServer {
    fn default() -> Self {
        Self::new()
    }
}

impl IpcServer {
    /// Create a new IPC server
    pub fn new() -> Self {
        let runtime_dir = std::env::var("XDG_RUNTIME_DIR").unwrap_or("/tmp".to_string());
        let wayland_display = std::env::var("WAYLAND_DISPLAY").unwrap_or("wayland-0".to_string());
        let socket_path = format!("{}/pwm-{}.sock", runtime_dir, wayland_display);

        Self {
            running: Arc::new(AtomicBool::new(false)),
            socket_path,
            workspace_count: Arc::new(Mutex::new(9)),
            current_workspace: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    /// Set workspace count
    pub fn set_workspace_count(&self, count: u32) {
        *self.workspace_count.lock().unwrap() = count;
    }

    /// Set current workspace for an output
    pub fn set_current_workspace(&self, output: &str, workspace: u32) {
        let mut map = self.current_workspace.lock().unwrap();
        map.insert(output.to_string(), workspace);
    }

    /// Start the IPC server (simplified - polling based)
    pub fn start(&mut self) -> Result<UnixListener, std::io::Error> {
        // Remove existing socket
        let _ = std::fs::remove_file(&self.socket_path);

        // Create listener
        let listener = UnixListener::bind(&self.socket_path)?;
        listener.set_nonblocking(true)?;

        self.running.store(true, Ordering::SeqCst);

        Ok(listener)
    }

    /// Check for client connections (call this in the event loop)
    pub fn check_connections(&self, listener: &UnixListener) -> Vec<IpcClient> {
        let mut new_clients = Vec::new();

        match listener.accept() {
            Ok((stream, _addr)) => {
                stream.set_nonblocking(true).ok();
                let client = IpcClient::new(stream);
                new_clients.push(client);
                println!("IPC: New client connected");
            }
            Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                // No pending connections, that's fine
            }
            Err(e) => {
                println!("IPC: Accept error: {}", e);
            }
        }

        new_clients
    }

    /// Process client messages
    pub fn process_messages(&self, clients: &[IpcClient]) {
        for client in clients {
            while let Some((msg_type, payload)) = client.recv_message().unwrap_or(None) {
                if let Err(e) = self.handle_message(client, msg_type as u32, &payload) {
                    println!("IPC: Error handling message: {}", e);
                }
            }
        }
    }

    /// Handle IPC message
    fn handle_message(
        &self,
        client: &IpcClient,
        msg_type: u32,
        payload: &[u8],
    ) -> Result<(), std::io::Error> {
        let msg_type = MessageType::from_u32(msg_type);

        match msg_type {
            Some(MessageType::GetVersion) => {
                let response = serde_json::json!({
                    "human_readable": "pwm 0.1.0",
                    "loaded_config_file_name": "",
                    "minor": 1,
                    "patch": 0,
                    "major": 0,
                });
                let data = response.to_string().as_bytes().to_vec();
                client.send_message(7, &data)?;
            }
            Some(MessageType::GetWorkspaces) => {
                let workspaces = self.get_workspaces_json();
                let data = workspaces.to_string().as_bytes().to_vec();
                client.send_message(1, &data)?;
            }
            Some(MessageType::GetOutputs) => {
                let outputs = self.get_outputs_json();
                let data = outputs.to_string().as_bytes().to_vec();
                client.send_message(3, &data)?;
            }
            Some(MessageType::Subscribe) => {
                let events: Vec<String> = serde_json::from_slice(payload)?;
                let mut subscribed = client.subscribed_events.lock().unwrap();
                for event in events {
                    if !subscribed.contains(&event) {
                        subscribed.push(event);
                    }
                }
                let response = serde_json::json!({"success": true});
                client.send_message(2, &response.to_string().as_bytes().to_vec())?;
            }
            Some(MessageType::RunCommand) => {
                let command = String::from_utf8_lossy(payload).trim().to_string();
                let result = self.run_command(&command);
                let data = serde_json::json!(result).to_string().as_bytes().to_vec();
                client.send_message(0, &data)?;
            }
            _ => {
                let response =
                    serde_json::json!([{"success": false, "error": "Unsupported message type"}]);
                client.send_message(0, &response.to_string().as_bytes().to_vec())?;
            }
            None => {
                let response =
                    serde_json::json!([{"success": false, "error": "Unknown message type"}]);
                client.send_message(0, &response.to_string().as_bytes().to_vec())?;
            }
        }

        Ok(())
    }

    /// Get workspaces as JSON
    fn get_workspaces_json(&self) -> serde_json::Value {
        let count = *self.workspace_count.lock().unwrap();
        let current_ws = self.current_workspace.lock().unwrap();

        let workspaces: Vec<serde_json::Value> = (1..=count)
            .map(|i| {
                let is_active = current_ws.values().any(|&w| w == i);
                serde_json::json!({
                    "num": i,
                    "name": i.to_string(),
                    "visible": is_active,
                    "focused": is_active,
                    "urgent": false,
                    "rect": {"x": 0, "y": 0, "width": 1920, "height": 1080},
                    "output": "unknown",
                })
            })
            .collect();

        serde_json::Value::Array(workspaces)
    }

    /// Get outputs as JSON
    fn get_outputs_json(&self) -> serde_json::Value {
        serde_json::json!([{
            "name": "primary",
            "active": true,
            "current_workspace": "1",
            "rect": {"x": 0, "y": 0, "width": 1920, "height": 1080},
        }])
    }

    /// Run a command
    fn run_command(&self, command: &str) -> Vec<serde_json::Value> {
        let parts: Vec<&str> = command.split_whitespace().collect();

        if parts.is_empty() {
            return vec![serde_json::json!({"success": false, "error": "Empty command"})];
        }

        match parts[0] {
            "workspace" | "ws" => {
                if parts.len() >= 2 {
                    if let Ok(num) = parts[1].parse::<u32>() {
                        if num > 0 && num <= *self.workspace_count.lock().unwrap() {
                            // Would trigger workspace switch
                            return vec![serde_json::json!({"success": true})];
                        }
                    }
                }
                vec![serde_json::json!({"success": false, "error": "Invalid workspace"})]
            }
            "kill" | "close" => {
                // Would close focused window
                vec![serde_json::json!({"success": true})]
            }
            "fullscreen" | "toggle" => {
                // Would toggle fullscreen
                vec![serde_json::json!({"success": true})]
            }
            _ => vec![
                serde_json::json!({"success": false, "error": format!("Unknown command: {}", command)}),
            ],
        }
    }

    /// Broadcast event to subscribed clients
    pub fn broadcast_event(
        &self,
        event_name: &str,
        payload: &serde_json::Value,
        clients: &[IpcClient],
    ) {
        let event_map: HashMap<&str, u32> = [
            ("workspace", 0x80000000),
            ("output", 0x80000001),
            ("window", 0x80000003),
        ]
        .iter()
        .cloned()
        .collect();

        let msg_type = match event_map.get(event_name) {
            Some(&t) => t,
            None => return,
        };

        let data = payload.to_string().as_bytes().to_vec();

        for client in clients.iter() {
            if client.is_subscribed(event_name) {
                if let Err(e) = client.send_message(msg_type, &data) {
                    println!("IPC: Broadcast error: {}", e);
                }
            }
        }
    }

    /// Stop the server
    pub fn stop(&self) {
        self.running.store(false, Ordering::SeqCst);

        // Remove socket file
        let _ = std::fs::remove_file(&self.socket_path);

        println!("IPC server stopped");
    }

    /// Check if running
    pub fn is_running(&self) -> bool {
        self.running.load(Ordering::Relaxed)
    }
}

impl MessageType {
    fn from_u32(v: u32) -> Option<Self> {
        match v {
            0 => Some(MessageType::RunCommand),
            1 => Some(MessageType::GetWorkspaces),
            2 => Some(MessageType::Subscribe),
            3 => Some(MessageType::GetOutputs),
            4 => Some(MessageType::GetTree),
            5 => Some(MessageType::GetMarks),
            6 => Some(MessageType::GetBarConfig),
            7 => Some(MessageType::GetVersion),
            8 => Some(MessageType::GetBindingModes),
            9 => Some(MessageType::GetConfig),
            10 => Some(MessageType::SendTick),
            11 => Some(MessageType::Sync),
            12 => Some(MessageType::GetBindingState),
            _ => None,
        }
    }
}
