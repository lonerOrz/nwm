//! Wayland Connection Module
//!
//! Low-level Wayland socket connection and event handling.

use std::collections::HashMap;
use std::io::{Read, Write};
use std::os::unix::io::AsRawFd;
use std::os::unix::net::UnixStream;
use std::sync::{
    atomic::{AtomicBool, AtomicU32, Ordering},
    Arc, Mutex, RwLock,
};
use std::{io, thread, time};

use crate::protocol::{
    MessageDecoder, MessageEncoder, ProtocolObject, ProtocolObjectData, WaylandMessage,
};

/// Type alias for globals storage
type GlobalsRef = Arc<RwLock<WaylandGlobals>>;

/// Wayland globals storage
#[derive(Debug, Default, Clone)]
pub struct WaylandGlobals {
    /// Globals by name
    pub by_name: HashMap<u32, GlobalInfo>,
    /// Compositor object ID
    pub compositor_id: Option<u32>,
    /// SHM object ID
    pub shm_id: Option<u32>,
    /// River window manager ID
    pub river_wm_id: Option<u32>,
    /// River XKB bindings ID
    pub river_xkb_id: Option<u32>,
    /// River layer shell ID
    pub river_layer_shell_id: Option<u32>,
}

/// Information about a Wayland global
#[derive(Debug, Clone)]
pub struct GlobalInfo {
    /// Global name
    pub name: u32,
    /// Interface name
    pub interface: String,
    /// Interface version
    pub version: u32,
}

impl GlobalInfo {
    /// Create new global info
    pub fn new(name: u32, interface: String, version: u32) -> Self {
        Self {
            name,
            interface,
            version,
        }
    }
}

/// Event handler type
pub type EventHandler = Box<dyn Fn(WaylandMessage) + Send + Sync>;

/// Wayland connection state
#[derive(Clone)]
pub struct WaylandConnection {
    /// Socket connection
    socket: Arc<Mutex<Option<UnixStream>>>,
    /// Display name
    display_name: String,
    /// Next available object ID
    next_id: Arc<AtomicU32>,
    /// Registered objects
    objects: Arc<RwLock<HashMap<u32, ProtocolObjectData>>>,
    /// Registry object ID
    registry_id: Option<u32>,
    /// Wayland globals
    globals: Arc<RwLock<WaylandGlobals>>,
    /// Event handlers: (interface, opcode) -> handler
    event_handlers: Arc<RwLock<HashMap<(String, u32), EventHandler>>>,
    /// Send buffer
    send_buffer: Arc<Mutex<Vec<u8>>>,
    /// Receive buffer
    recv_buffer: Arc<Mutex<Vec<u8>>>,
    /// Running flag
    running: Arc<AtomicBool>,
    /// Sync callbacks
    sync_callbacks: Arc<RwLock<HashMap<u32, Box<dyn Fn(u32) + Send + Sync>>>>,
    /// Next sync serial
    next_sync_serial: Arc<AtomicU32>,
}

impl Default for WaylandConnection {
    fn default() -> Self {
        Self::new()
    }
}

impl WaylandConnection {
    /// Create new connection
    pub fn new() -> Self {
        Self {
            socket: Arc::new(Mutex::new(None)),
            display_name: "wayland-0".to_string(),
            next_id: Arc::new(AtomicU32::new(2)), // 1 is reserved for wl_display
            objects: Arc::new(RwLock::new(HashMap::new())),
            registry_id: None,
            globals: Arc::new(RwLock::new(WaylandGlobals::default())),
            event_handlers: Arc::new(RwLock::new(HashMap::new())),
            send_buffer: Arc::new(Mutex::new(Vec::new())),
            recv_buffer: Arc::new(Mutex::new(Vec::new())),
            running: Arc::new(AtomicBool::new(false)),
            sync_callbacks: Arc::new(RwLock::new(HashMap::new())),
            next_sync_serial: Arc::new(AtomicU32::new(0)),
        }
    }

    /// Connect to the Wayland display
    pub fn connect(&mut self) -> Result<(), String> {
        // Get display name from environment
        self.display_name = std::env::var("WAYLAND_DISPLAY").unwrap_or("wayland-0".to_string());

        // Get socket path
        let runtime_dir = std::env::var("XDG_RUNTIME_DIR").unwrap_or("/tmp".to_string());
        let socket_path = format!("{}/{}", runtime_dir, self.display_name);

        // Connect to socket
        match UnixStream::connect(&socket_path) {
            Ok(stream) => {
                stream.set_nonblocking(true).map_err(|e| e.to_string())?;
                *self.socket.lock().unwrap() = Some(stream);
                self.running.store(true, Ordering::SeqCst);
                Ok(())
            }
            Err(e) => {
                log::error!(
                    "Failed to connect to Wayland display {}: {}",
                    socket_path,
                    e
                );
                Err(format!("Failed to connect: {}", e))
            }
        }
    }

    /// Disconnect from the display
    pub fn disconnect(&mut self) {
        self.running.store(false, Ordering::SeqCst);
        if let Some(mut stream) = self.socket.lock().unwrap().take() {
            let _ = stream.shutdown(std::net::Shutdown::Both);
        }
        self.objects.write().unwrap().clear();
        self.globals.write().unwrap().by_name.clear();
    }

    /// Check if connected
    pub fn is_connected(&self) -> bool {
        self.socket.lock().unwrap().is_some()
    }

    /// Allocate a new object ID
    pub fn allocate_id(&self) -> u32 {
        self.next_id.fetch_add(1, Ordering::SeqCst)
    }

    /// Register a protocol object
    pub fn register_object(&self, obj: &dyn ProtocolObject) {
        let data = ProtocolObjectData::new(
            obj.object_id(),
            obj.interface_name().to_string(),
            1, // Default version
        );
        self.objects.write().unwrap().insert(obj.object_id(), data);
    }

    /// Unregister an object
    pub fn unregister_object(&self, object_id: u32) {
        self.objects.write().unwrap().remove(&object_id);
    }

    /// Get a registered object
    pub fn get_object(&self, object_id: u32) -> Option<ProtocolObjectData> {
        self.objects.read().unwrap().get(&object_id).cloned()
    }

    /// Send a message
    pub fn send_message(&self, object_id: u32, opcode: u16, payload: &[u8]) {
        let msg = WaylandMessage::new(object_id, opcode, payload.to_vec());
        let encoded = msg.encode();
        self.send_buffer.lock().unwrap().extend_from_slice(&encoded);
    }

    /// Flush pending messages
    pub fn flush(&mut self) -> Result<bool, io::Error> {
        let mut socket = self.socket.lock().unwrap();
        let stream = match socket.as_mut() {
            Some(s) => s,
            None => return Ok(false),
        };

        let buffer = self.send_buffer.lock().unwrap();
        if buffer.is_empty() {
            return Ok(true);
        }

        match stream.write(&buffer) {
            Ok(n) => {
                // Clear written data from buffer
                let mut buf = self.send_buffer.lock().unwrap();
                if n >= buf.len() {
                    buf.clear();
                } else {
                    buf.drain(0..n);
                }
                Ok(true)
            }
            Err(ref e) if e.kind() == io::ErrorKind::WouldBlock => Ok(false),
            Err(e) => Err(e),
        }
    }

    /// Receive data from socket
    pub fn recv(&mut self) -> Result<bool, io::Error> {
        let mut socket = self.socket.lock().unwrap();
        let stream = match socket.as_mut() {
            Some(s) => s,
            None => return Ok(false),
        };

        let mut buf = [0u8; 4096];
        match stream.read(&mut buf) {
            Ok(0) => {
                // Connection closed
                return Ok(false);
            }
            Ok(n) => {
                let mut buffer = self.recv_buffer.lock().unwrap();
                buffer.extend_from_slice(&buf[..n]);
                Ok(true)
            }
            Err(ref e) if e.kind() == io::ErrorKind::WouldBlock => Ok(true),
            Err(e) => Err(e),
        }
    }

    /// Process received events
    /// Returns number of events processed
    pub fn dispatch_events(&mut self) -> usize {
        let mut buffer = self.recv_buffer.lock().unwrap();
        let mut count = 0;

        while buffer.len() >= 8 {
            match WaylandMessage::decode(&buffer) {
                Ok((msg, remaining)) => {
                    // Update buffer
                    let len = buffer.len() - remaining.len();
                    buffer.drain(..len);

                    // Handle the event
                    self.handle_event(msg);
                    count += 1;
                }
                Err(_) => {
                    // Not enough data, wait for more
                    break;
                }
            }
        }

        count
    }

    /// Handle an incoming event
    fn handle_event(&self, msg: WaylandMessage) {
        // Handle wl_display events
        if msg.object_id == 1 {
            self.handle_display_event(msg);
            return;
        }

        // Handle wl_registry events
        if msg.object_id == self.registry_id.unwrap_or(0) {
            self.handle_registry_event(msg);
            return;
        }

        // Handle sync callbacks
        if msg.object_id == 0 {
            // Sync callback from wl_display
            let mut decoder = MessageDecoder::new(&msg.payload);
            if let Ok(serial) = decoder.uint32() {
                let mut callbacks = self.sync_callbacks.write().unwrap();
                if let Some(callback) = callbacks.remove(&serial) {
                    // Callback removed and called
                    callback(serial);
                }
            }
            return;
        }

        // Dispatch to registered handlers
        let objects = self.objects.read().unwrap();
        if let Some(obj) = objects.get(&msg.object_id) {
            let key = (obj.interface.clone(), msg.opcode as u32);
            let handlers = self.event_handlers.read().unwrap();
            if let Some(handler) = handlers.get(&key) {
                handler(msg);
            }
        }
    }

    /// Handle wl_display events
    fn handle_display_event(&self, msg: WaylandMessage) {
        let mut decoder = MessageDecoder::new(&msg.payload);

        match msg.opcode {
            0 => {
                // Error
                if let Ok(obj_id) = decoder.object_id() {
                    let code = decoder.uint32().unwrap_or(0);
                    let message = decoder.string().unwrap_or(None).unwrap_or_default();
                    log::error!(
                        "Wayland error: object={}, code={}, message={}",
                        obj_id,
                        code,
                        message
                    );
                }
            }
            1 => {
                // Delete ID
                if let Ok(obj_id) = decoder.uint32() {
                    self.unregister_object(obj_id);
                }
            }
            _ => {}
        }
    }

    /// Handle wl_registry events
    fn handle_registry_event(&self, msg: WaylandMessage) {
        let mut decoder = MessageDecoder::new(&msg.payload);

        match msg.opcode {
            0 => {
                // Global
                if let Ok(name) = decoder.uint32() {
                    if let Some(interface) = decoder.string().unwrap_or(None) {
                        if let Ok(version) = decoder.uint32() {
                            let global = GlobalInfo::new(name, interface.clone(), version);
                            self.globals
                                .write()
                                .unwrap()
                                .by_name
                                .insert(name, global.clone());

                            // Store specific globals
                            match interface.as_str() {
                                "wl_compositor" => {
                                    self.globals.write().unwrap().compositor_id = Some(name);
                                }
                                "wl_shm" => {
                                    self.globals.write().unwrap().shm_id = Some(name);
                                }
                                "river_window_manager_v1" => {
                                    self.globals.write().unwrap().river_wm_id = Some(name);
                                }
                                "river_xkb_bindings_v1" => {
                                    self.globals.write().unwrap().river_xkb_id = Some(name);
                                }
                                "river_layer_shell_v1" => {
                                    self.globals.write().unwrap().river_layer_shell_id = Some(name);
                                }
                                _ => {}
                            }

                            log::debug!("Global: {} v{} (name={})", interface, version, name);
                        }
                    }
                }
            }
            1 => {
                // Global remove
                if let Ok(name) = decoder.uint32() {
                    self.globals.write().unwrap().by_name.remove(&name);
                    log::debug!("Global removed: {}", name);
                }
            }
            _ => {}
        }
    }

    /// Register an event handler
    pub fn on_event<F>(&self, interface: &str, opcode: u32, handler: F)
    where
        F: Fn(WaylandMessage) + 'static + Send + Sync,
    {
        let mut handlers = self.event_handlers.write().unwrap();
        handlers.insert((interface.to_string(), opcode), Box::new(handler));
    }

    /// Get the wl_registry object
    pub fn get_registry(&mut self) -> Result<u32, String> {
        let registry_id = self.allocate_id();

        let encoder = MessageEncoder::new().new_id(registry_id);
        self.send_message(1, 1, &encoder.into_bytes()); // wl_display.get_registry

        self.registry_id = Some(registry_id);
        Ok(registry_id)
    }

    /// Perform a roundtrip (blocking sync)
    pub fn roundtrip(&mut self, timeout_secs: u64) -> Result<bool, String> {
        let done = Arc::new(AtomicBool::new(false));
        let done_clone = done.clone();

        let serial = self.next_sync_serial.fetch_add(1, Ordering::SeqCst);

        // Register sync callback
        {
            let mut callbacks = self.sync_callbacks.write().unwrap();
            callbacks.insert(
                serial,
                Box::new(move |_| {
                    done_clone.store(true, Ordering::SeqCst);
                }),
            );
        }

        // Send sync request
        let encoder = MessageEncoder::new().new_id(serial);
        self.send_message(1, 0, &encoder.into_bytes()); // wl_display.sync
        self.flush().map_err(|e| e.to_string())?;

        // Wait for sync
        let start = std::time::Instant::now();
        while !done.load(Ordering::SeqCst) {
            if start.elapsed().as_secs() > timeout_secs {
                return Err("Roundtrip timeout".to_string());
            }

            // Try to receive
            if let Err(e) = self.recv() {
                return Err(format!("Receive failed: {}", e));
            }

            // Process events
            self.dispatch_events();

            // Small sleep to avoid busy loop
            thread::sleep(time::Duration::from_millis(1));
        }

        Ok(true)
    }

    /// Bind to a global interface
    pub fn bind_global(&self, name: u32, interface: &str, version: u32) -> Result<u32, String> {
        let registry_id = match self.registry_id {
            Some(id) => id,
            None => return Err("Registry not initialized".to_string()),
        };

        let obj_id = self.allocate_id();
        let encoder = MessageEncoder::new()
            .uint32(name)
            .string(interface)
            .uint32(version)
            .new_id(obj_id);
        self.send_message(registry_id, 0, &encoder.into_bytes()); // wl_registry.bind

        Ok(obj_id)
    }

    /// Get globals
    pub fn globals(&self) -> &GlobalsRef {
        &self.globals
    }

    /// Get mutable globals reference
    pub fn globals_mut(&self) -> &GlobalsRef {
        &self.globals
    }

    /// Get socket file descriptor for event loop integration
    pub fn raw_fd(&self) -> Option<std::os::unix::io::RawFd> {
        let socket_ref = self.socket.lock().unwrap();
        match socket_ref.as_ref() {
            Some(stream) => Some(stream.as_raw_fd()),
            None => Some(-1),
        }
    }

    /// Check if still running
    pub fn is_running(&self) -> bool {
        self.running.load(Ordering::SeqCst)
    }

    /// Stop the connection
    pub fn stop(&self) {
        self.running.store(false, Ordering::SeqCst);
    }
}
