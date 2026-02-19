//! Wayland socket connection and protocol handling
//!
//! This module provides low-level Wayland socket communication.

use std::collections::HashMap;
use std::io::{Read, Write};
use std::os::unix::io::{AsRawFd, RawFd};
use std::os::unix::net::UnixStream;
use std::sync::{Arc, Mutex};

use crate::protocol::{MessageDecoder, MessageEncoder, ProtocolObject, WaylandMessage};

#[derive(Debug, Clone)]
pub struct GlobalInfo {
    pub name: u32,
    pub interface: String,
    pub version: u32,
}

pub struct WaylandConnection {
    socket: Option<UnixStream>,
    recv_buffer: Vec<u8>,
    send_buffer: Vec<u8>,
    next_id: u32,
    objects: HashMap<u32, ProtocolObject>,
    registry_id: Option<u32>,
    pub globals: HashMap<u32, GlobalInfo>,
    pub compositor_id: Option<u32>,
    pub shm_id: Option<u32>,
    event_handlers: HashMap<String, HashMap<u32, Box<dyn Fn(&[u32]) + Send + Sync>>>,
    sync_callbacks: HashMap<u32, Box<dyn Fn(u32) + Send + Sync>>,
    #[allow(dead_code)]
    sync_serial: u32,
}

impl WaylandConnection {
    pub fn new() -> Self {
        Self {
            socket: None,
            recv_buffer: Vec::new(),
            send_buffer: Vec::new(),
            next_id: 2,
            objects: HashMap::new(),
            registry_id: None,
            globals: HashMap::new(),
            compositor_id: None,
            shm_id: None,
            event_handlers: HashMap::new(),
            sync_callbacks: HashMap::new(),
            sync_serial: 0,
        }
    }

    pub fn connect(&mut self, display_name: Option<String>) -> bool {
        let display = display_name.unwrap_or_else(|| {
            std::env::var("WAYLAND_DISPLAY").unwrap_or_else(|_| "wayland-0".to_string())
        });

        let runtime_dir = std::env::var("XDG_RUNTIME_DIR")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|_| std::path::PathBuf::from("/tmp"));

        let socket_path = runtime_dir.join(&display);

        match UnixStream::connect(socket_path) {
            Ok(stream) => {
                self.socket = Some(stream);
                true
            }
            Err(e) => {
                log::error!("Failed to connect to Wayland display: {}", e);
                false
            }
        }
    }

    pub fn disconnect(&mut self) {
        if let Some(socket) = self.socket.take() {
            let _ = socket.shutdown(std::net::Shutdown::Both);
        }
    }

    pub fn allocate_id(&mut self) -> u32 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    pub fn register_object(&mut self, obj: ProtocolObject) {
        self.objects.insert(obj.object_id, obj);
    }

    pub fn unregister_object(&mut self, obj_id: u32) {
        self.objects.remove(&obj_id);
    }

    pub fn get_object(&self, obj_id: u32) -> Option<&ProtocolObject> {
        self.objects.get(&obj_id)
    }

    pub fn send_message(&mut self, object_id: u32, opcode: u32, payload: &[u8]) {
        let msg = WaylandMessage::new(object_id, opcode, payload);
        self.send_buffer.extend_from_slice(&msg.encode());
    }

    pub fn flush(&mut self) -> bool {
        if self.socket.is_none() || self.send_buffer.is_empty() {
            return true;
        }

        if let Some(ref mut socket) = self.socket {
            match socket.write_all(&self.send_buffer) {
                Ok(_) => {
                    self.send_buffer.clear();
                    true
                }
                Err(e) => {
                    log::error!("Socket send error: {}", e);
                    false
                }
            }
        } else {
            false
        }
    }

    pub fn recv(&mut self) -> bool {
        if self.socket.is_none() {
            return false;
        }

        if let Some(ref mut socket) = self.socket {
            let mut buf = [0u8; 4096];
            match socket.read(&mut buf) {
                Ok(0) => false,
                Ok(n) => {
                    self.recv_buffer.extend_from_slice(&buf[..n]);
                    true
                }
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => true,
                Err(e) => {
                    log::error!("Socket recv error: {}", e);
                    false
                }
            }
        } else {
            false
        }
    }

    pub fn dispatch_events(&mut self) -> usize {
        let mut count = 0;
        while self.recv_buffer.len() >= 8 {
            match WaylandMessage::decode(&self.recv_buffer) {
                Ok((msg, remaining)) => {
                    self.recv_buffer = remaining.to_vec();
                    self.handle_event(msg);
                    count += 1;
                }
                Err(_) => break,
            }
        }
        count
    }

    fn handle_event(&mut self, msg: WaylandMessage) {
        if msg.object_id == 1 {
            if msg.opcode == 0 {
                let mut decoder = MessageDecoder::new(&msg.payload);
                let _obj_id = decoder.uint32();
                let code = decoder.uint32();
                let message = decoder.string();
                log::error!(
                    "Wayland error: object={}, code={}, message={}",
                    _obj_id,
                    code,
                    message
                );
            } else if msg.opcode == 1 {
                let mut decoder = MessageDecoder::new(&msg.payload);
                let obj_id = decoder.uint32();
                self.unregister_object(obj_id);
            }
            return;
        }

        if let Some(registry_id) = self.registry_id {
            if msg.object_id == registry_id {
                if msg.opcode == 0 {
                    let mut decoder = MessageDecoder::new(&msg.payload);
                    let name = decoder.uint32();
                    let interface = decoder.string();
                    let version = decoder.uint32();
                    if !interface.is_empty() {
                        self.globals.insert(
                            name,
                            GlobalInfo {
                                name,
                                interface: interface.clone(),
                                version,
                            },
                        );
                        self.dispatch_event(&interface, 0, &[name]);
                    }
                } else if msg.opcode == 1 {
                    let mut decoder = MessageDecoder::new(&msg.payload);
                    let name = decoder.uint32();
                    if let Some(global) = self.globals.remove(&name) {
                        self.dispatch_event(&global.interface, 1, &[name]);
                    }
                }
                return;
            }
        }

        if let Some(callback) = self.sync_callbacks.remove(&msg.object_id) {
            let mut decoder = MessageDecoder::new(&msg.payload);
            let serial = decoder.uint32();
            callback(serial);
            self.unregister_object(msg.object_id);
            return;
        }

        if let Some(obj) = self.objects.get(&msg.object_id) {
            if let Some(handler) = self
                .event_handlers
                .get(&obj.interface)
                .and_then(|h| h.get(&msg.opcode))
            {
                handler(&[]);
            }
        }
    }

    fn dispatch_event(&self, interface: &str, event: u32, args: &[u32]) {
        if let Some(handlers) = self.event_handlers.get(interface) {
            if let Some(handler) = handlers.get(&event) {
                handler(args);
            }
        }
    }

    pub fn on_event(
        &mut self,
        interface: String,
        event: u32,
        handler: Box<dyn Fn(&[u32]) + Send + Sync>,
    ) {
        self.event_handlers
            .entry(interface)
            .or_insert_with(HashMap::new)
            .insert(event, handler);
    }

    pub fn get_registry(&mut self) -> u32 {
        self.registry_id = Some(self.allocate_id());
        let encoder = MessageEncoder::new().new_id(self.registry_id.unwrap());
        self.send_message(1, 1, &encoder.bytes());
        self.registry_id.unwrap()
    }

    pub fn sync(&mut self, callback: Box<dyn Fn(u32) + Send + Sync>) -> u32 {
        let callback_id = self.allocate_id();
        self.sync_callbacks.insert(callback_id, callback);
        let encoder = MessageEncoder::new().new_id(callback_id);
        self.send_message(1, 0, &encoder.bytes());
        callback_id
    }

    pub fn bind_global(&mut self, name: u32, interface: &str, version: u32) -> u32 {
        let obj_id = self.allocate_id();
        let encoder = MessageEncoder::new()
            .uint32(name)
            .string(interface)
            .uint32(version)
            .new_id(obj_id);

        if let Some(registry_id) = self.registry_id {
            self.send_message(registry_id, 0, &encoder.bytes());
        }
        obj_id
    }

    pub fn roundtrip(&mut self, _timeout: f64) -> bool {
        let done = Arc::new(Mutex::new(false));
        let done_clone = done.clone();

        let callback = Box::new(move |_serial| {
            let mut guard = done_clone.lock().unwrap();
            *guard = true;
        });

        self.sync(callback);

        for _ in 0..1000 {
            {
                let guard = done.lock().unwrap();
                if *guard {
                    return true;
                }
            }

            self.flush();

            if !self.recv() {
                return false;
            }
            self.dispatch_events();
        }

        false
    }

    pub fn fileno(&self) -> RawFd {
        self.socket.as_ref().map(|s| s.as_raw_fd()).unwrap_or(-1)
    }
}

impl AsRawFd for WaylandConnection {
    fn as_raw_fd(&self) -> RawFd {
        self.fileno()
    }
}
