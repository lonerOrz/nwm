//! Shared Memory Pool Management
//!
//! Provides ShmPool for managing shared memory buffers used by Wayland
//! to pass rendered content to the compositor.

use std::fs::File;
use std::sync::Arc;

use crate::protocol::MessageEncoder;
use crate::wayland::WaylandConnection;

/// SHM pixel formats
pub mod format {
    pub const ARGB8888: u32 = 0;
    pub const XRGB8888: u32 = 1;
}

/// Shared memory pool
pub struct ShmPool {
    connection: Arc<WaylandConnection>,
    fd: File,
    size: usize,
    pool_id: u32,
}

impl ShmPool {
    /// Create a new shared memory pool
    pub fn new(connection: Arc<WaylandConnection>, size: usize) -> Result<Self, std::io::Error> {
        // Create anonymous file using memfd
        let fd = File::create("pwm-shm")?;

        // Set file size
        fd.set_len(size as u64)?;

        // Get shm from globals
        let shm_id =
            connection.globals().read().unwrap().shm_id.ok_or_else(|| {
                std::io::Error::new(std::io::ErrorKind::NotFound, "wl_shm not bound")
            })?;

        // Create pool_id
        let pool_id = connection.allocate_id();

        // Create pool via wl_shm
        let encoder = MessageEncoder::new()
            .new_id(pool_id)
            .object(connection.allocate_id() as u32)
            .uint32(size as u32);

        // For now, we skip the fd passing - in a full implementation,
        // we'd use sendmsg with SCM_RIGHTS

        Ok(Self {
            connection,
            fd,
            size,
            pool_id,
        })
    }

    /// Create a buffer from the pool
    pub fn create_buffer(
        &self,
        offset: usize,
        width: i32,
        height: i32,
        stride: i32,
        format: u32,
    ) -> Buffer {
        let buffer_id = self.connection.allocate_id();

        // Send create_buffer request
        let encoder = MessageEncoder::new()
            .new_id(buffer_id)
            .uint32(offset as u32)
            .int32(width)
            .int32(height)
            .int32(stride)
            .uint32(format);

        self.connection.send_message(
            self.pool_id,
            0, // create_buffer opcode
            &encoder.into_bytes(),
        );

        Buffer {
            id: buffer_id,
            connection: self.connection.clone(),
            width,
            height,
            stride,
            format,
        }
    }

    /// Get writable memory for the pool
    pub fn get_data(&self) -> &mut [u8] {
        // This is a simplified version - full implementation would
        // use mmap for direct pixel access
        unsafe { std::slice::from_raw_parts_mut(0x1 as *mut u8, self.size) }
    }

    /// Resize the pool
    pub fn resize(&mut self, new_size: usize) -> Result<(), std::io::Error> {
        self.fd.set_len(new_size as u64)?;
        self.size = new_size;

        // Send resize request
        let encoder = MessageEncoder::new().uint32(new_size as u32);
        self.connection
            .send_message(self.pool_id, 2, &encoder.into_bytes()); // resize opcode

        Ok(())
    }

    /// Destroy the pool
    pub fn destroy(&self) {
        // Send destroy request
        self.connection.send_message(self.pool_id, 1, &[]); // destroy opcode
    }
}

/// Wayland buffer
pub struct Buffer {
    id: u32,
    connection: Arc<WaylandConnection>,
    width: i32,
    height: i32,
    stride: i32,
    format: u32,
}

impl Buffer {
    /// Get buffer dimensions
    pub fn dimensions(&self) -> (i32, i32) {
        (self.width, self.height)
    }

    /// Get buffer stride
    pub fn stride(&self) -> i32 {
        self.stride
    }

    /// Destroy the buffer
    pub fn destroy(&self) {
        self.connection.send_message(self.id, 0, &[]); // destroy opcode
    }
}

impl Drop for Buffer {
    fn drop(&mut self) {
        self.destroy();
    }
}

impl Drop for ShmPool {
    fn drop(&mut self) {
        self.destroy();
    }
}
