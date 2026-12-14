//! DLSS Upscaler backend (nvngx_dlss.dll)

use super::{Upscaler, UpscalerBackend, UpscalerQuality, UpscalerInitParams, UpscalerFrameParams, UpscalerResult};
use async_trait::async_trait;
use larp_core::device::Device;
use anyhow::Result;
use std::sync::Arc;
use std::ffi::c_void;
use libloading::{Library, Symbol};
use windows::Win32::Graphics::Direct3D12::ID3D12Resource;

pub struct DlssUpscaler {
    lib: Option<Library>,
    initialized: bool,
    quality: UpscalerQuality,
    output_size: (u32, u32),
    feature: *mut c_void,
    params: *mut c_void,
}

// The NGX feature/param blocks are only dereferenced through `&mut self`,
// which the manager guards with a write lock. Marking the wrapper movable
// between threads is therefore sound; the raw pointers are opaque NGX state.
unsafe impl Send for DlssUpscaler {}
unsafe impl Sync for DlssUpscaler {}

impl DlssUpscaler {
    pub fn new() -> Self {
        Self {
            lib: None,
            initialized: false,
            quality: UpscalerQuality::Quality,
            output_size: (0, 0),
            feature: std::ptr::null_mut(),
            params: std::ptr::null_mut(),
        }
    }
    
    fn load_library(&mut self, path: Option<&std::path::Path>) -> Result<()> {
        let lib_path = if let Some(p) = path {
            p.join("nvngx_dlss.dll")
        } else {
            std::path::PathBuf::from("nvngx_dlss.dll")
        };
        
        unsafe {
            self.lib = Some(Library::new(&lib_path)?);
        }
        Ok(())
    }

    pub async fn check_availability(_device: &Device) -> bool {
        // NGX ships with the NVIDIA driver; the redistributable DLL can also
        // be dropped next to the launcher.
        std::path::Path::new("nvngx_dlss.dll").exists()
            || std::path::Path::new("bin/nvngx/nvngx_dlss.dll").exists()
    }
}

impl Default for DlssUpscaler {
    fn default() -> Self { Self::new() }
}

#[async_trait]
impl Upscaler for DlssUpscaler {
    fn name(&self) -> &'static str { "DLSS" }
    fn backend(&self) -> UpscalerBackend { UpscalerBackend::DLSS }
    fn is_available(&self) -> bool { self.lib.is_some() }
    
    async fn initialize(&mut self, _device: Arc<Device>, params: UpscalerInitParams) -> Result<()> {
        self.load_library(params.dlss_path.as_deref())?;
        
        // Initialize NGX DLSS
        // This is a simplified version - real implementation needs:
        // 1. NVSDK_NGX_D3D12_Init
        // 2. NVSDK_NGX_D3D12_CreateFeature (NVSDK_NGX_Feature_SuperResolution)
        // 3. Set parameters: quality, output size, HDR, etc.
        
        self.quality = params.quality;
        self.output_size = params.output_size;
        self.initialized = true;
        
        tracing::info!("DLSS initialized: quality={:?}, output={:?}", self.quality, self.output_size);
        Ok(())
    }
    
    async fn upscale(&mut self, _cmd_list: &windows::Win32::Graphics::Direct3D12::ID3D12GraphicsCommandList7, params: UpscalerFrameParams) -> Result<UpscalerResult> {
        if !self.initialized {
            return Ok(UpscalerResult { output: params.color, render_size: self.output_size, sharpeness: 0.0 });
        }
        
        // Evaluate DLSS
        // NVSDK_NGX_D3D12_EvaluateFeature
        
        let render_size = self.quality.render_size(self.output_size);
        
        Ok(UpscalerResult {
            output: params.color, // Placeholder - real impl returns upscaled resource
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
        if let Some(lib) = self.lib.take() {
            // NVSDK_NGX_D3D12_Shutdown
            drop(lib);
        }
        self.initialized = false;
        Ok(())
    }
}