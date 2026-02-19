//! Shared memory (SHM) for Wayland buffers

use std::collections::HashMap;

pub struct ShmPool {
    pub fd: i32,
    pub size: usize,
    pub data: Vec<u8>,
}

impl ShmPool {
    pub fn new(fd: i32, size: usize) -> Self {
        Self {
            fd,
            size,
            data: vec![0u8; size],
        }
    }

    pub fn resize(&mut self, new_size: usize) {
        self.size = new_size;
        self.data.resize(new_size, 0);
    }
}

pub struct ShmManager {
    pools: HashMap<u32, ShmPool>,
    next_id: u32,
}

impl ShmManager {
    pub fn new() -> Self {
        Self {
            pools: HashMap::new(),
            next_id: 1,
        }
    }

    pub fn create_pool(&mut self, fd: i32, size: usize) -> u32 {
        let id = self.next_id;
        self.next_id += 1;

        let pool = ShmPool::new(fd, size);
        self.pools.insert(id, pool);

        id
    }

    pub fn get_pool(&self, id: u32) -> Option<&ShmPool> {
        self.pools.get(&id)
    }

    pub fn get_pool_mut(&mut self, id: u32) -> Option<&mut ShmPool> {
        self.pools.get_mut(&id)
    }

    pub fn destroy_pool(&mut self, id: u32) {
        self.pools.remove(&id);
    }
}

impl Default for ShmManager {
    fn default() -> Self {
        Self::new()
    }
}
