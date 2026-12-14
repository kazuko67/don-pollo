//! MMCSS (Multimedia Class Scheduler Service) - Pro Audio Priority

use anyhow::Result;
use windows::core::PCWSTR;
use windows::Win32::Foundation::*;
use windows::Win32::System::Threading::*;
use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;

/// MMCSS Manager for Pro Audio priority
pub struct MmcssManager {
    task_handle: HANDLE,
    enabled: bool,
}

impl MmcssManager {
    pub fn new(enable_pro_audio: bool) -> Result<Self> {
        if !enable_pro_audio {
            return Ok(Self {
                task_handle: HANDLE::default(),
                enabled: false,
            });
        }
        
        // Register with MMCSS as "Pro Audio" task
        let task_name: Vec<u16> = OsStr::new("Pro Audio").encode_wide().chain(Some(0)).collect();
        let mut task_index: u32 = 0;
        let task_handle = unsafe {
            AvSetMmThreadCharacteristicsW(PCWSTR(task_name.as_ptr()), &mut task_index)
                .map_err(|e| anyhow::anyhow!("AvSetMmThreadCharacteristicsW failed: {e}"))?
        };
        
        // Set thread priority to TIME_CRITICAL
        let thread = unsafe { GetCurrentThread() };
        let _ = unsafe { SetThreadPriority(thread, THREAD_PRIORITY_TIME_CRITICAL) };
        
        Ok(Self {
            task_handle,
            enabled: true,
        })
    }

    pub fn set_thread_priority(&self) {
        if self.enabled {
            let thread = unsafe { GetCurrentThread() };
            let _ = unsafe { SetThreadPriority(thread, THREAD_PRIORITY_TIME_CRITICAL) };
        }
    }

    pub fn unregister(&self) {
        if self.enabled && !self.task_handle.is_invalid() {
            let _ = unsafe { AvRevertMmThreadCharacteristics(self.task_handle) };
        }
    }
}

impl Drop for MmcssManager {
    fn drop(&mut self) {
        self.unregister();
    }
}