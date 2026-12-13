//! Synchronization Primitives - Fences, Semaphores, Events

use crate::device::Device;
use anyhow::Result;
use d3d12::*;
use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Foundation::*;
use windows::Win32::System::Threading::*;
use std::sync::Arc;
use std::time::Duration;

/// GPU Fence wrapper
pub struct Fence {
    fence: ID3D12Fence,
    event: HANDLE,
    current_value: u64,
}

impl Fence {
    pub fn new(device: &Device) -> Result<Self> {
        let fence: ID3D12Fence = unsafe { device.device.CreateFence(0, D3D12_FENCE_FLAG_NONE)? };
        let event = unsafe { CreateEventW(None, false, false, None)? };
        
        Ok(Self {
            fence,
            event,
            current_value: 0,
        })
    }

    pub fn signal(&mut self, queue: &ID3D12CommandQueue, value: u64) -> Result<()> {
        unsafe { queue.Signal(&self.fence, value)? };
        self.current_value = value;
        Ok(())
    }

    pub fn wait(&self, value: u64, timeout: Option<Duration>) -> Result<bool> {
        unsafe {
            if self.fence.GetCompletedValue() >= value {
                return Ok(true);
            }
            
            self.fence.SetEventOnCompletion(value, self.event)?;
            
            let wait_time = timeout.map(|d| d.as_millis() as u32).unwrap_or(u32::MAX);
            let result = WaitForSingleObject(self.event, wait_time);
            
            Ok(result == WAIT_OBJECT_0)
        }
    }

    pub fn get_completed_value(&self) -> u64 {
        unsafe { self.fence.GetCompletedValue() }
    }

    pub fn set_event_on_completion(&self, value: u64) -> Result<()> {
        unsafe { Ok(self.fence.SetEventOnCompletion(value, self.event)?) }
    }
}

/// Timeline semaphore for GPU-GPU synchronization
pub struct TimelineSemaphore {
    fence: ID3D12Fence,
    current_value: std::sync::atomic::AtomicU64,
}

impl TimelineSemaphore {
    pub fn new(device: &Device, initial_value: u64) -> Result<Self> {
        let fence: ID3D12Fence = unsafe { 
            device.device.CreateFence(initial_value, D3D12_FENCE_FLAG_SHARED)? 
        };
        
        Ok(Self {
            fence,
            current_value: std::sync::atomic::AtomicU64::new(initial_value),
        })
    }

    pub fn signal(&self, queue: &ID3D12CommandQueue, value: u64) -> Result<()> {
        unsafe { queue.Signal(&self.fence, value)? };
        self.current_value.store(value, std::sync::atomic::Ordering::Release);
        Ok(())
    }

    pub fn wait(&self, queue: &ID3D12CommandQueue, value: u64) -> Result<()> {
        unsafe { queue.Wait(&self.fence, value)? };
        Ok(())
    }

    pub fn get_value(&self) -> u64 {
        self.current_value.load(std::sync::atomic::Ordering::Acquire)
    }
}

/// CPU-GPU synchronization point
pub struct SyncPoint {
    fence: Fence,
    value: u64,
}

impl SyncPoint {
    pub fn new(device: &Device) -> Result<Self> {
        Ok(Self {
            fence: Fence::new(device)?,
            value: 0,
        })
    }

    pub fn signal(&mut self, queue: &ID3D12CommandQueue) -> Result<()> {
        self.value += 1;
        self.fence.signal(queue, self.value)
    }

    pub fn wait(&self, timeout: Option<Duration>) -> Result<bool> {
        self.fence.wait(self.value, timeout)
    }

    pub fn is_complete(&self) -> bool {
        self.fence.get_completed_value() >= self.value
    }
}