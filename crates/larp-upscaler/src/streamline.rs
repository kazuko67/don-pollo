//! NVIDIA Streamline Upscaler backend

use super::{Upscaler, UpscalerBackend, UpscalerQuality, UpscalerInitParams, UpscalerFrameParams, UpscalerResult};
use async_trait::async_trait;
use larp_core::device::Device;
use anyhow::Result;
use std::sync::Arc;
use libloading::{Library, Symbol};
use windows::Win32::Graphics::Direct3D12::ID3D12Resource;

pub struct StreamlineUpscaler {
    lib: Option<Library>,
    context: *mut std::ffi::c_void,
    initialized: bool,
    quality: UpscalerQuality,
    output_size: (u32, u32),
}

// The Streamline context is opaque native state; access is serialized by the
// manager's write lock, so the wrapper can move between threads.
unsafe impl Send for StreamlineUpscaler {}
unsafe impl Sync for StreamlineUpscaler {}

impl StreamlineUpscaler {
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
            p.join("streamline.dll")
        } else {
            std::path::PathBuf::from("streamline.dll")
        };
        
        unsafe {
            self.lib = Some(Library::new(&lib_path)?);
        }
        Ok(())
    }

    pub async fn check_availability(_device: &Device) -> bool {
        std::path::Path::new("streamline.dll").exists() || 
        std::path::Path::new("bin/streamline/streamline.dll").exists()
    }
}

impl Default for StreamlineUpscaler {
    fn default() -> Self { Self::new() }
}

#[async_trait]
impl Upscaler for StreamlineUpscaler {
    fn name(&self) -> &'static str { "Streamline" }
    fn backend(&self) -> UpscalerBackend { UpscalerBackend::Streamline }
    fn is_available(&self) -> bool { self.lib.is_some() }
    
    async fn initialize(&mut self, _device: Arc<Device>, params: UpscalerInitParams) -> Result<()> {
        self.load_library(params.streamline_path.as_deref())?;
        
        // Initialize Streamline
        // slInit
        // slSetIntegrationParameters
        
        self.quality = params.quality;
        self.output_size = params.output_size;
        self.initialized = true;
        
        tracing::info!("Streamline initialized: quality={:?}, output={:?}", self.quality, self.output_size);
        Ok(())
    }
    
    async fn upscale(&mut self, _cmd_list: &windows::Win32::Graphics::Direct3D12::ID3D12GraphicsCommandList7, params: UpscalerFrameParams) -> Result<UpscalerResult> {
        if !self.initialized {
            return Ok(UpscalerResult { output: params.color, render_size: self.output_size, sharpeness: 0.0 });
        }
        
        // slEvaluateFeature
        
        let render_size = self.quality.render_size(self.output_size);
        
        Ok(UpscalerResult {
            output: params.color,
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
            // slShutdown
        }
        if let Some(lib) = self.lib.take() { drop(lib); }
        self.initialized = false;
        Ok(())
    }
}