//! FSR Upscaler backend (FFX FSR2/3)

use super::{Upscaler, UpscalerBackend, UpscalerQuality, UpscalerInitParams, UpscalerFrameParams, UpscalerResult};
use async_trait::async_trait;
use larp_core::device::Device;
use anyhow::Result;
use std::sync::Arc;
use std::ffi::c_void;
use libloading::{Library, Symbol};
use windows::Win32::Graphics::Direct3D12::ID3D12Resource;

pub struct FsrUpscaler {
    lib: Option<Library>,
    context: *mut c_void,
    initialized: bool,
    quality: UpscalerQuality,
    output_size: (u32, u32),
}

// The FSR2 context is opaque state owned by the FFX library; every call that
// touches it goes through `&mut self` behind the manager's write lock.
unsafe impl Send for FsrUpscaler {}
unsafe impl Sync for FsrUpscaler {}

impl FsrUpscaler {
    pub fn new() -> Self {
        Self {
            lib: None,
            context: std::ptr::null_mut(),
            initialized: false,
            quality: UpscalerQuality::Quality,
            output_size: (0, 0),
        }
    }
    
    fn load_library(&mut self, path: Option<&std::path::Path>) -> Result<()> {
        let lib_path = if let Some(p) = path {
            p.join("ffx_fsr2.dll")
        } else {
            std::path::PathBuf::from("ffx_fsr2.dll")
        };
        
        unsafe {
            self.lib = Some(Library::new(&lib_path)?);
        }
        Ok(())
    }

    pub async fn check_availability(_device: &Device) -> bool {
        std::path::Path::new("ffx_fsr2.dll").exists()
            || std::path::Path::new("bin/fsr/ffx_fsr2.dll").exists()
    }
}

impl Default for FsrUpscaler {
    fn default() -> Self { Self::new() }
}

#[async_trait]
impl Upscaler for FsrUpscaler {
    fn name(&self) -> &'static str { "FSR" }
    fn backend(&self) -> UpscalerBackend { UpscalerBackend::FSR }
    fn is_available(&self) -> bool { self.lib.is_some() }
    
    async fn initialize(&mut self, _device: Arc<Device>, params: UpscalerInitParams) -> Result<()> {
        self.load_library(params.fsr_path.as_deref())?;
        
        // Initialize FSR2 context
        // ffxFsr2ContextCreate
        // ffxFsr2ContextSetParameters
        
        self.quality = params.quality;
        self.output_size = params.output_size;
        self.initialized = true;
        
        tracing::info!("FSR initialized: quality={:?}, output={:?}", self.quality, self.output_size);
        Ok(())
    }
    
    async fn upscale(&mut self, _cmd_list: &windows::Win32::Graphics::Direct3D12::ID3D12GraphicsCommandList7, params: UpscalerFrameParams) -> Result<UpscalerResult> {
        if !self.initialized {
            return Ok(UpscalerResult { output: params.color, render_size: self.output_size, sharpeness: 0.0 });
        }
        
        // ffxFsr2ContextDispatch
        // Requires: color, depth, motion vectors, exposure, jitter
        
        let render_size = self.quality.render_size(self.output_size);
        
        Ok(UpscalerResult {
            output: params.color, // Placeholder
            render_size,
            sharpeness: 0.0,
        })
    }
    
    fn set_quality(&mut self, quality: UpscalerQuality) {
        self.quality = quality;
    }
    
    fn quality(&self) -> UpscalerQuality { self.quality }
    fn output_size(&self) -> (u32, u32) { self.output_size }
    
    fn shutdown(&mut self) -> Result<()> {
        if self.initialized {
            // ffxFsr2ContextDestroy
            self.context = std::ptr::null_mut();
        }
        if let Some(lib) = self.lib.take() {
            drop(lib);
        }
        self.initialized = false;
        Ok(())
    }
}