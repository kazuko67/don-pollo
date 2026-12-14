//! larp-upscaler: Unified upscaler abstraction
//! Supports DLSS, FSR, XeSS, DittoSR, MVFG, Streamline

#![warn(missing_docs)]

pub mod dlss;
pub mod fsr;
pub mod xess;
pub mod dittosr;
pub mod mvfg;
pub mod streamline;
pub mod manager;

use async_trait::async_trait;
use larp_core::device::Device;
use anyhow::Result;
use std::sync::Arc;

/// Upscaler quality modes
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum UpscalerQuality {
    Native,        // DLAA / Native AA
    UltraQuality,
    Quality,
    Balanced,
    Performance,
    UltraPerformance,
}

impl UpscalerQuality {
    pub fn scale_factor(&self) -> f32 {
        match self {
            UpscalerQuality::Native => 1.0,
            UpscalerQuality::UltraQuality => 1.33,
            UpscalerQuality::Quality => 1.5,
            UpscalerQuality::Balanced => 1.7,
            UpscalerQuality::Performance => 2.0,
            UpscalerQuality::UltraPerformance => 3.0,
        }
    }
    
    pub fn render_size(&self, output: (u32, u32)) -> (u32, u32) {
        let scale = self.scale_factor();
        ((output.0 as f32 / scale).round() as u32, (output.1 as f32 / scale).round() as u32)
    }
}

/// Supported upscaler backends
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum UpscalerBackend {
    Auto,
    DLSS,
    FSR,
    XeSS,
    DittoSR,
    MVFG,
    Streamline,
    None,
}

/// Upscaler initialization parameters
#[derive(Debug, Clone)]
pub struct UpscalerInitParams {
    pub backend: UpscalerBackend,
    pub quality: UpscalerQuality,
    pub output_size: (u32, u32),
    pub hdr: bool,
    pub dlss_path: Option<std::path::PathBuf>,
    pub fsr_path: Option<std::path::PathBuf>,
    pub xess_path: Option<std::path::PathBuf>,
    pub streamline_path: Option<std::path::PathBuf>,
}

/// Upscaler frame parameters
#[derive(Debug, Clone)]
pub struct UpscalerFrameParams {
    pub color: windows::Win32::Graphics::Direct3D12::ID3D12Resource,
    pub depth: Option<windows::Win32::Graphics::Direct3D12::ID3D12Resource>,
    pub motion_vectors: Option<windows::Win32::Graphics::Direct3D12::ID3D12Resource>,
    pub exposure: Option<windows::Win32::Graphics::Direct3D12::ID3D12Resource>,
    pub jitter: (f32, f32),
    pub frame_index: u64,
    pub reset: bool,
}

/// Upscaler result
#[derive(Debug, Clone)]
pub struct UpscalerResult {
    pub output: windows::Win32::Graphics::Direct3D12::ID3D12Resource,
    pub render_size: (u32, u32),
    pub sharpeness: f32,
}

/// Trait for all upscaler backends
#[async_trait]
pub trait Upscaler: Send + Sync {
    fn name(&self) -> &'static str;
    fn backend(&self) -> UpscalerBackend;
    fn is_available(&self) -> bool;
    
    async fn initialize(&mut self, device: Arc<Device>, params: UpscalerInitParams) -> Result<()>;
    async fn upscale(&mut self, cmd_list: &windows::Win32::Graphics::Direct3D12::ID3D12GraphicsCommandList7, params: UpscalerFrameParams) -> Result<UpscalerResult>;
    fn set_quality(&mut self, quality: UpscalerQuality);
    fn quality(&self) -> UpscalerQuality;
    fn output_size(&self) -> (u32, u32);
    fn shutdown(&mut self) -> Result<()>;
}

/// Factory for creating upscaler instances
pub struct UpscalerFactory;

impl UpscalerFactory {
    pub fn create(backend: UpscalerBackend) -> Box<dyn Upscaler> {
        match backend {
            UpscalerBackend::DLSS => Box::new(dlss::DlssUpscaler::new()),
            UpscalerBackend::FSR => Box::new(fsr::FsrUpscaler::new()),
            UpscalerBackend::XeSS => Box::new(xess::XessUpscaler::new()),
            UpscalerBackend::DittoSR => Box::new(dittosr::DittoSrUpscaler::new()),
            UpscalerBackend::MVFG => Box::new(mvfg::MvfgUpscaler::new()),
            UpscalerBackend::Streamline => Box::new(streamline::StreamlineUpscaler::new()),
            UpscalerBackend::None => Box::new(NullUpscaler::new()),
            UpscalerBackend::Auto => Box::new(AutoUpscaler::new()),
        }
    }
}

/// Null upscaler (passthrough)
pub struct NullUpscaler;

impl NullUpscaler {
    pub fn new() -> Self { Self }
}

#[async_trait]
impl Upscaler for NullUpscaler {
    fn name(&self) -> &'static str { "None" }
    fn backend(&self) -> UpscalerBackend { UpscalerBackend::None }
    fn is_available(&self) -> bool { true }
    
    async fn initialize(&mut self, _: Arc<Device>, params: UpscalerInitParams) -> Result<()> { Ok(()) }
    async fn upscale(&mut self, _: &windows::Win32::Graphics::Direct3D12::ID3D12GraphicsCommandList7, params: UpscalerFrameParams) -> Result<UpscalerResult> {
        Ok(UpscalerResult { output: params.color, render_size: (0, 0), sharpeness: 0.0 })
    }
    fn set_quality(&mut self, _: UpscalerQuality) {}
    fn quality(&self) -> UpscalerQuality { UpscalerQuality::Native }
    fn output_size(&self) -> (u32, u32) { (0, 0) }
    fn shutdown(&mut self) -> Result<()> { Ok(()) }
}

/// Auto-detect best available upscaler
pub struct AutoUpscaler {
    inner: Box<dyn Upscaler>,
}

impl AutoUpscaler {
    pub fn new() -> Self {
        // Priority: DLSS > XeSS > FSR > DittoSR > None
        let backends = [
            UpscalerBackend::DLSS,
            UpscalerBackend::XeSS,
            UpscalerBackend::FSR,
            UpscalerBackend::DittoSR,
            UpscalerBackend::None,
        ];
        
        for backend in backends {
            let upscaler = UpscalerFactory::create(backend);
            if upscaler.is_available() {
                return Self { inner: upscaler };
            }
        }
        Self { inner: Box::new(NullUpscaler::new()) }
    }
}

#[async_trait]
impl Upscaler for AutoUpscaler {
    fn name(&self) -> &'static str { "Auto" }
    fn backend(&self) -> UpscalerBackend { UpscalerBackend::Auto }
    fn is_available(&self) -> bool { self.inner.is_available() }
    
    async fn initialize(&mut self, device: Arc<Device>, params: UpscalerInitParams) -> Result<()> {
        self.inner.initialize(device, params).await
    }
    async fn upscale(&mut self, cmd_list: &windows::Win32::Graphics::Direct3D12::ID3D12GraphicsCommandList7, params: UpscalerFrameParams) -> Result<UpscalerResult> {
        self.inner.upscale(cmd_list, params).await
    }
    fn set_quality(&mut self, quality: UpscalerQuality) { self.inner.set_quality(quality) }
    fn quality(&self) -> UpscalerQuality { self.inner.quality() }
    fn output_size(&self) -> (u32, u32) { self.inner.output_size() }
    fn shutdown(&mut self) -> Result<()> { self.inner.shutdown() }
}