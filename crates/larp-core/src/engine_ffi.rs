//! High-level FFI engine wrapper
//! Provides unified API over don-pollo.dll (C++)

#[cfg(feature = "ffi")]
use crate::ffi::{DonPolloDLL, DonPolloVRAMStats};
#[cfg(feature = "ffi")]
use anyhow::Result;
#[cfg(feature = "ffi")]
use std::path::Path;

#[cfg(feature = "ffi")]
pub struct FFICore {
    dll: DonPolloDLL,
    initialized: bool,
}

#[cfg(feature = "ffi")]
impl FFICore {
    /// Create and initialize the FFI core
    pub fn new<P: AsRef<Path>>(dll_path: P) -> Result<Self> {
        let mut dll = DonPolloDLL::load(dll_path)?;
        // h_module is 0 for dynamic loading, the DLL handles it internally
        dll.initialize(std::ptr::null_mut())?;
        Ok(Self { dll, initialized: true })
    }

    /// Get version
    pub fn version(&self) -> Result<String> {
        self.dll.version()
    }

    /// Set resolution
    pub fn set_resolution(&self, width: u32, height: u32) -> Result<()> {
        self.dll.set_resolution(width, height)
    }

    /// Set upscaler: "dlss", "fsr", "xess", "auto"
    pub fn set_upscaler(&self, upscaler: &str) -> Result<()> {
        self.dll.set_upscaler(upscaler)
    }

    /// Set frame generation: "off", "2x", "3x", "4x"
    pub fn set_frame_generation(&self, mode: &str) -> Result<()> {
        self.dll.set_frame_generation(mode)
    }

    /// Enable/disable Reflex
    pub fn set_reflex(&self, enabled: bool) -> Result<()> {
        self.dll.set_reflex(enabled)
    }

    /// Enable/disable HDR
    pub fn set_hdr(&self, enabled: bool) -> Result<()> {
        self.dll.set_hdr(enabled)
    }

    /// Enable/disable Ultrawide
    pub fn set_ultrawide(&self, enabled: bool) -> Result<()> {
        self.dll.set_ultrawide(enabled)
    }

    /// Enable/disable a specific hook
    pub fn set_hook_enabled(&self, name: &str, enabled: bool) -> Result<()> {
        self.dll.set_hook_enabled(name, enabled)
    }

    /// Check if hook is enabled
    pub fn is_hook_enabled(&self, name: &str) -> Result<bool> {
        self.dll.is_hook_enabled(name)
    }

    /// VRAM allocation
    pub fn vram_alloc(&self, size: usize, alignment: usize, heap_flags: u32) -> Result<*mut std::ffi::c_void> {
        self.dll.vram_alloc(size, alignment, heap_flags)
    }

    /// VRAM free
    pub fn vram_free(&self, ptr: *mut std::ffi::c_void) {
        self.dll.vram_free(ptr)
    }

    /// VRAM stats
    pub fn vram_stats(&self) -> Result<DonPolloVRAMStats> {
        self.dll.vram_stats()
    }

    /// Pipeline cache load
    pub fn pipeline_cache_load(&self, path: &str) -> Result<bool> {
        self.dll.pipeline_cache_load(path)
    }

    /// Pipeline cache save
    pub fn pipeline_cache_save(&self, path: &str) -> Result<bool> {
        self.dll.pipeline_cache_save(path)
    }

    /// Pipeline cache clear
    pub fn pipeline_cache_clear(&self) {
        self.dll.pipeline_cache_clear()
    }

    /// Frame generation initialize
    pub fn fg_initialize(&self, fg_type: &str) -> Result<bool> {
        self.dll.fg_initialize(fg_type)
    }

    /// Frame generation shutdown
    pub fn fg_shutdown(&self) {
        self.dll.fg_shutdown()
    }

    /// Frame generation set mode (1=2x, 2=3x, 3=4x)
    pub fn fg_set_mode(&self, mode: u32) {
        self.dll.fg_set_mode(mode)
    }

    /// Set log callback
    pub fn set_log_callback(&self, callback: crate::ffi::DonPolloLogCallback) {
        self.dll.set_log_callback(callback)
    }
}

#[cfg(feature = "ffi")]
impl Drop for FFICore {
    fn drop(&mut self) {
        if self.initialized {
            // DLL shutdown happens in Drop of DonPolloDLL
        }
    }
}

// Re-export for convenience
#[cfg(feature = "ffi")]
pub use crate::ffi::DonPolloLogCallback;
