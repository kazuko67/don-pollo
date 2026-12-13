//! Audio Buffer Pool (Gimzzy v3)

use std::sync::Mutex;
use std::collections::VecDeque;

/// Pooled audio buffers to avoid allocations
pub struct BufferPool {
    pools: Mutex<Vec<VecDeque<Vec<f32>>>>,
    buffer_size: usize,
    pool_count: usize,
}

impl BufferPool {
    pub fn new(pool_size: usize) -> Self {
        let mut pools = Vec::new();
        for _ in 0..pool_size {
            pools.push(VecDeque::new());
        }
        
        Self {
            pools: Mutex::new(pools),
            buffer_size: 4096,
            pool_count: pool_size,
        }
    }

    pub fn get_buffer(&self) -> Vec<f32> {
        let mut pools = self.pools.lock().unwrap();
        for pool in pools.iter_mut() {
            if let Some(buf) = pool.pop_front() {
                return buf;
            }
        }
        vec![0.0; self.buffer_size]
    }

    pub fn return_buffer(&self, mut buf: Vec<f32>) {
        buf.fill(0.0);
        let mut pools = self.pools.lock().unwrap();
        if let Some(pool) = pools.first_mut() {
            if pool.len() < self.pool_count {
                pool.push_back(buf);
            }
        }
    }
}