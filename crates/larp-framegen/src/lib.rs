//! larp-framegen: Unified Frame Generation abstraction
//! DLSS FG + MFG-Unlocker built-in, FSR FG + larp pacing, XeSS FG, MVFG, Streamline FG

#![warn(missing_docs)]

pub mod dlss_fg;
pub mod fsr_fg;
pub mod xess_fg;
pub mod mvfg;
pub mod streamline_fg;
pub mod manager;
pub mod pacing;

use async_trait::async_trait;
use larp_core::device::Device;
use anyhow::Result;
use std::sync::Arc;
use d3d12::Resource;

/// Frame Generation modes
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum FrameGenMode {
    Off,
    X2,
    X3,
    X4,
}

impl FrameGenMode {
    pub fn multiplier(&self) -> u32 {
        match self {
            FrameGenMode::Off => 1,
            FrameGenMode::X2 => 2,
            FrameGenMode::X3 => 3,
            FrameGenMode::X4 => 4,
        }
    }
    
    pub fn from_str(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "off" | "0" | "false" => FrameGenMode::Off,
            "2x" | "2" => FrameGenMode::X2,
            "3x" | "3" => FrameGenMode::X3,
            "4x" | "4" => FrameGenMode::X4,
            _ => FrameGenMode::X2,
        }
    }
}

/// Frame Generation backends
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum FrameGenBackend {
    Auto,
    DLSS_FG,      // NVIDIA DLSS Frame Gen + MFG-Unlocker
    FSR_FG,       // AMD FSR Frame Gen + larp pacing
    XeSS_FG,      // Intel XeSS Frame Gen
    MVFG,         // Multi-vendor Frame Gen
    Streamline_FG, // NVIDIA Streamline Frame Gen
    None,
}

/// Frame Gen initialization params
#[derive(Debug, Clone)]
pub struct FrameGenInitParams {
    pub backend: FrameGenBackend,
    pub mode: FrameGenMode,
    pub output_size: (u32, u32),
    pub hdr: bool,
    pub reflex: bool,
    pub mfg_unlocker_path: Option<std::path::PathBuf>,
    pub fsr_path: Option<std::path::PathBuf>,
    pub xess_path: Option<std::path::PathBuf>,
    pub streamline_path: Option<std::path::PathBuf>,
}

/// Frame Gen frame params
#[derive(Debug, Clone)]
pub struct FrameGenFrameParams {
    pub color: Resource,
    pub depth: Option<Resource>,
    pub motion_vectors: Option<Resource>,
    pub exposure: Option<Resource>,
    pub jitter: (f32, f32),
    pub frame_index: u64,
    pub reset: bool,
}

/// Frame Gen result
#[derive(Debug, Clone)]
pub struct FrameGenResult {
    pub output: Resource,
    pub generated_frames: u32,
    pub latency_ms: f32,
}

/// Trait for all frame gen backends
#[async_trait]
pub trait FrameGenerator: Send + Sync {
    fn name(&self) -> &'static str;
    fn backend(&self) -> FrameGenBackend;
    fn is_available(&self) -> bool;
    fn mode(&self) -> FrameGenMode;
    
    async fn initialize(&mut self, device: Arc<Device>, params: FrameGenInitParams) -> Result<()>;
    async fn generate(&mut self, cmd_list: &d3d12::CommandList, params: FrameGenFrameParams) -> Result<FrameGenResult>;
    fn set_mode(&mut self, mode: FrameGenMode);
    fn shutdown(&mut self) -> Result<()>;
}

/// Auto-selection logic for best frame gen backend
pub fn select_best_backend(device: &Device) -> FrameGenBackend {
    let vendor = device.options.wave_lane_count; // Simplified - need actual vendor ID
    
    // Priority for NVIDIA RTX 20/30/40/50
    if cfg!(target_os = "windows") {
        // Check for RTX (MFG support)
        if has_rtx_gpu() {
            return FrameGenBackend::DLSS_FG;
        }
    }
    
    // AMD RDNA2+
    if has_amd_rdna2() {
        return FrameGenBackend::FSR_FG;
    }
    
    // Intel Arc
    if has_intel_arc() {
        return FrameGenBackend::XeSS_FG;
    }
    
    // Fallback
    FrameGenBackend::MVFG
}

fn has_rtx_gpu() -> bool {
    // Query GPU vendor/device ID
    true // Placeholder
}

fn has_amd_rdna2() -> bool { false }
fn has_intel_arc() -> bool { false }

/// Factory
pub struct FrameGenFactory;

impl FrameGenFactory {
    pub fn create(backend: FrameGenBackend) -> Box<dyn FrameGenerator> {
        match backend {
            FrameGenBackend::DLSS_FG => Box::new(dlss_fg::DlssFrameGen::new()),
            FrameGenBackend::FSR_FG => Box::new(fsr_fg::FsrFrameGen::new()),
            FrameGenBackend::XeSS_FG => Box::new(xess_fg::XessFrameGen::new()),
            FrameGenBackend::MVFG => Box::new(mvfg::MvfgFrameGen::new()),
            FrameGenBackend::Streamline_FG => Box::new(streamline_fg::StreamlineFrameGen::new()),
            FrameGenBackend::None => Box::new(NullFrameGen::new()),
            FrameGenBackend::Auto => Box::new(AutoFrameGen::new()),
        }
    }
}

/// Null frame gen (passthrough)
pub struct NullFrameGen;

impl NullFrameGen {
    pub fn new() -> Self { Self }
}

#[async_trait]
impl FrameGenerator for NullFrameGen {
    fn name(&self) -> &'static str { "None" }
    fn backend(&self) -> FrameGenBackend { FrameGenBackend::None }
    fn is_available(&self) -> bool { true }
    fn mode(&self) -> FrameGenMode { FrameGenMode::Off }
    
    async fn initialize(&mut self, _: Arc<Device>, _: FrameGenInitParams) -> Result<()> { Ok(()) }
    async fn generate(&mut self, _: &d3d12::CommandList, params: FrameGenFrameParams) -> Result<FrameGenResult> {
        Ok(FrameGenResult { output: params.color, generated_frames: 0, latency_ms: 0.0 })
    }
    fn set_mode(&mut self, _: FrameGenMode) {}
    fn shutdown(&mut self) -> Result<()> { Ok(()) }
}

/// Auto-detect
pub struct AutoFrameGen {
    inner: Box<dyn FrameGenerator>,
}

impl AutoFrameGen {
    pub fn new() -> Self {
        // Will be initialized with device in manager
        Self { inner: Box::new(NullFrameGen::new()) }
    }
    
    pub fn initialize_with_device(&mut self, device: &Device) {
        self.inner = FrameGenFactory::create(select_best_backend(device));
    }
}

#[async_trait]
impl FrameGenerator for AutoFrameGen {
    fn name(&self) -> &'static str { "Auto" }
    fn backend(&self) -> FrameGenBackend { FrameGenBackend::Auto }
    fn is_available(&self) -> bool { self.inner.is_available() }
    fn mode(&self) -> FrameGenMode { self.inner.mode() }
    
    async fn initialize(&mut self, device: Arc<Device>, params: FrameGenInitParams) -> Result<()> {
        self.inner.initialize(device, params).await
    }
    async fn generate(&mut self, cmd_list: &d3d12::CommandList, params: FrameGenFrameParams) -> Result<FrameGenResult> {
        self.inner.generate(cmd_list, params).await
    }
    fn set_mode(&mut self, mode: FrameGenMode) { self.inner.set_mode(mode) }
    fn shutdown(&mut self) -> Result<()> { self.inner.shutdown() }
}