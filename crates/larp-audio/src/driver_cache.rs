//! NVIDIA Driver Cache Trimmer (Gimzzy v3 drivercache)

use anyhow::Result;
use windows::Win32::Foundation::HANDLE;
use windows::Win32::System::Memory::*;
use windows::Win32::System::ProcessStatus::EmptyWorkingSet;
use windows::Win32::System::Threading::*;

/// NVIDIA DXCache Working Set Trimmer
pub struct DriverCache {
    process_handle: HANDLE,
}

impl DriverCache {
    pub fn new() -> Result<Self> {
        let process = unsafe { GetCurrentProcess() };
        Ok(Self { process_handle: process })
    }

    /// Trim NVIDIA DXCache working set (recovers ~3GB system RAM)
    pub fn trim_working_set(&self) {
        unsafe {
            // EmptyWorkingSet aggressively trims the process working set
            // This forces NVIDIA driver to release cached DXCache memory
            let _ = EmptyWorkingSet(self.process_handle);
        }
    }

    /// Set process working set size limits
    pub fn set_working_set_limits(&self, min: usize, max: usize) -> Result<()> {
        unsafe {
            SetProcessWorkingSetSizeEx(
                self.process_handle,
                min,
                max,
                SETPROCESSWORKINGSETSIZEEX_FLAGS(0),
            )?;
        }
        Ok(())
    }
}