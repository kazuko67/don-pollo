//! FFI bindings for don-pollo.dll (C++)
//! Auto-generated from cpp/include/don_pollo_exports.h

use std::ffi::{c_void, CStr, CString};
use std::os::raw::{c_char, c_int, c_uint, c_ulonglong};
use libloading::{Library, Symbol};

#[repr(C)]
pub struct DonPolloVRAMStats {
    pub used: u64,
    pub free: u64,
    pub total: u64,
}

pub type DonPolloLogCallback = extern "C" fn(level: c_int, message: *const c_char);

macro_rules! ffi_fn {
    ($lib:expr, $name:expr) => {
        unsafe { $lib.get::<$name>(($name).as_bytes()) }
    };
}

pub struct DonPolloDLL {
    lib: Library,
    initialized: bool,
}

impl DonPolloDLL {
    /// Load the don-pollo.dll from the given path
    pub fn load<P: AsRef<std::path::Path>>(path: P) -> anyhow::Result<Self> {
        let lib = unsafe { Library::new(path)? };
        Ok(Self { lib, initialized: false })
    }

    /// Initialize the DLL
    pub fn initialize(&mut self, h_module: *mut c_void) -> anyhow::Result<bool> {
        type Fn = unsafe extern "C" fn(*mut c_void) -> bool;
        let func: Symbol<Fn> = ffi_fn!(self.lib, "DonPollo_Initialize")?;
        let result = unsafe { func(h_module) };
        self.initialized = result;
        Ok(result)
    }

    /// Shutdown the DLL
    pub fn shutdown(&mut self) {
        if self.initialized {
            type Fn = unsafe extern "C" fn();
            if let Ok(func) = ffi_fn!(self.lib, "DonPollo_Shutdown") {
                unsafe { func() };
            }
            self.initialized = false;
        }
    }

    /// Get version string
    pub fn version(&self) -> anyhow::Result<String> {
        type Fn = unsafe extern "C" fn() -> *const c_char;
        let func: Symbol<Fn> = ffi_fn!(self.lib, "DonPollo_GetVersion")?;
        let ptr = unsafe { func() };
        if ptr.is_null() {
            return Ok("unknown".to_string());
        }
        Ok(unsafe { CStr::from_ptr(ptr) }.to_string_lossy().into_owned())
    }

    /// Set hook enabled/disabled
    pub fn set_hook_enabled(&self, name: &str, enabled: bool) -> anyhow::Result<()> {
        type Fn = unsafe extern "C" fn(*const c_char, bool);
        let func: Symbol<Fn> = ffi_fn!(self.lib, "DonPollo_SetHookEnabled")?;
        let c_name = CString::new(name)?;
        unsafe { func(c_name.as_ptr(), enabled) };
        Ok(())
    }

    /// Check if hook is enabled
    pub fn is_hook_enabled(&self, name: &str) -> anyhow::Result<bool> {
        type Fn = unsafe extern "C" fn(*const c_char) -> bool;
        let func: Symbol<Fn> = ffi_fn!(self.lib, "DonPollo_IsHookEnabled")?;
        let c_name = CString::new(name)?;
        let result = unsafe { func(c_name.as_ptr()) };
        Ok(result)
    }

    /// Set resolution
    pub fn set_resolution(&self, width: u32, height: u32) -> anyhow::Result<()> {
        type Fn = unsafe extern "C" fn(c_uint, c_uint);
        let func: Symbol<Fn> = ffi_fn!(self.lib, "DonPollo_SetResolution")?;
        unsafe { func(width, height) };
        Ok(())
    }

    /// Set upscaler
    pub fn set_upscaler(&self, upscaler: &str) -> anyhow::Result<()> {
        type Fn = unsafe extern "C" fn(*const c_char);
        let func: Symbol<Fn> = ffi_fn!(self.lib, "DonPollo_SetUpscaler")?;
        let c_up = CString::new(upscaler)?;
        unsafe { func(c_up.as_ptr()) };
        Ok(())
    }

    /// Set frame generation mode
    pub fn set_frame_generation(&self, mode: &str) -> anyhow::Result<()> {
        type Fn = unsafe extern "C" fn(*const c_char);
        let func: Symbol<Fn> = ffi_fn!(self.lib, "DonPollo_SetFrameGeneration")?;
        let c_mode = CString::new(mode)?;
        unsafe { func(c_mode.as_ptr()) };
        Ok(())
    }

    /// Set Reflex
    pub fn set_reflex(&self, enabled: bool) -> anyhow::Result<()> {
        type Fn = unsafe extern "C" fn(bool);
        let func: Symbol<Fn> = ffi_fn!(self.lib, "DonPollo_SetReflex")?;
        unsafe { func(enabled) };
        Ok(())
    }

    /// Set HDR
    pub fn set_hdr(&self, enabled: bool) -> anyhow::Result<()> {
        type Fn = unsafe extern "C" fn(bool);
        let func: Symbol<Fn> = ffi_fn!(self.lib, "DonPollo_SetHDR")?;
        unsafe { func(enabled) };
        Ok(())
    }

    /// Set Ultrawide
    pub fn set_ultrawide(&self, enabled: bool) -> anyhow::Result<()> {
        type Fn = unsafe extern "C" fn(bool);
        let func: Symbol<Fn> = ffi_fn!(self.lib, "DonPollo_SetUltrawide")?;
        unsafe { func(enabled) };
        Ok(())
    }

    /// VRAM allocation
    pub fn vram_alloc(&self, size: usize, alignment: usize, heap_flags: u32) -> anyhow::Result<*mut c_void> {
        type Fn = unsafe extern "C" fn(usize, usize, u32) -> *mut c_void;
        let func: Symbol<Fn> = ffi_fn!(self.lib, "DonPollo_VRAM_Alloc")?;
        let ptr = unsafe { func(size, alignment, heap_flags) };
        if ptr.is_null() {
            anyhow::bail!("VRAM allocation failed");
        }
        Ok(ptr)
    }

    /// VRAM free
    pub fn vram_free(&self, ptr: *mut c_void) {
        type Fn = unsafe extern "C" fn(*mut c_void);
        if let Ok(func) = ffi_fn!(self.lib, "DonPollo_VRAM_Free") {
            unsafe { func(ptr) };
        }
    }

    /// VRAM stats
    pub fn vram_stats(&self) -> anyhow::Result<DonPolloVRAMStats> {
        type Fn = unsafe extern "C" fn(*mut u64, *mut u64, *mut u64);
        let func: Symbol<Fn> = ffi_fn!(self.lib, "DonPollo_VRAM_GetStats")?;
        let mut used = 0u64;
        let mut free = 0u64;
        let mut total = 0u64;
        unsafe { func(&mut used, &mut free, &mut total) };
        Ok(DonPolloVRAMStats { used, free, total })
    }

    /// Pipeline cache load
    pub fn pipeline_cache_load(&self, path: &str) -> anyhow::Result<bool> {
        type Fn = unsafe extern "C" fn(*const c_char) -> bool;
        let func: Symbol<Fn> = ffi_fn!(self.lib, "DonPollo_PipelineCache_Load")?;
        let c_path = CString::new(path)?;
        Ok(unsafe { func(c_path.as_ptr()) })
    }

    /// Pipeline cache save
    pub fn pipeline_cache_save(&self, path: &str) -> anyhow::Result<bool> {
        type Fn = unsafe extern "C" fn(*const c_char) -> bool;
        let func: Symbol<Fn> = ffi_fn!(self.lib, "DonPollo_PipelineCache_Save")?;
        let c_path = CString::new(path)?;
        Ok(unsafe { func(c_path.as_ptr()) })
    }

    /// Pipeline cache clear
    pub fn pipeline_cache_clear(&self) {
        type Fn = unsafe extern "C" fn();
        if let Ok(func) = ffi_fn!(self.lib, "DonPollo_PipelineCache_Clear") {
            unsafe { func() };
        }
    }

    /// Frame generation initialize
    pub fn fg_initialize(&self, fg_type: &str) -> anyhow::Result<bool> {
        type Fn = unsafe extern "C" fn(*const c_char) -> bool;
        let func: Symbol<Fn> = ffi_fn!(self.lib, "DonPollo_FG_Initialize")?;
        let c_type = CString::new(fg_type)?;
        Ok(unsafe { func(c_type.as_ptr()) })
    }

    /// Frame generation shutdown
    pub fn fg_shutdown(&self) {
        type Fn = unsafe extern "C" fn();
        if let Ok(func) = ffi_fn!(self.lib, "DonPollo_FG_Shutdown") {
            unsafe { func() };
        }
    }

    /// Frame generation set mode
    pub fn fg_set_mode(&self, mode: u32) {
        type Fn = unsafe extern "C" fn(u32);
        if let Ok(func) = ffi_fn!(self.lib, "DonPollo_FG_SetMode") {
            unsafe { func(mode) };
        }
    }

    /// Set log callback
    pub fn set_log_callback(&self, callback: DonPolloLogCallback) {
        type Fn = unsafe extern "C" fn(DonPolloLogCallback);
        if let Ok(func) = ffi_fn!(self.lib, "DonPollo_SetLogCallback") {
            unsafe { func(callback) };
        }
    }
}

impl Drop for DonPolloDLL {
    fn drop(&mut self) {
        self.shutdown();
    }
}
