//! larp-core: Core D3D12 engine
//! Pipeline compiler, VRAM management, command submission, descriptor heaps
//!
//! With the `ffi` feature, this crate bridges to don-pollo.dll (C++) which combines
//! VODKA, LarpCity, larp-amd, and MFG-Unlocker techniques.

#![warn(missing_docs)]
#![cfg_attr(docsrs, feature(doc_cfg))]

pub mod device;
pub mod vram;
pub mod descriptor;
pub mod command;
pub mod shader;
pub mod raytracing;
pub mod resources;
pub mod sync;
pub mod profiler;
mod stubs;

#[cfg(feature = "ffi")]
pub mod ffi;
#[cfg(feature = "ffi")]
pub mod engine_ffi;

// pub use stubs::*; // Re-export selectively to avoid conflicts with windows crate
// Re-export only the types that don't exist in windows crate
// Modules that need stub types should import them directly: use crate::stubs::*;

use anyhow::Result;
use std::sync::Arc;

/// Core engine configuration
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CoreConfig {
    pub vram_budget_mb: usize,
    pub series_preset: SeriesPreset,
    pub pipeline_workers: usize,
    pub enable_ray_tracing: bool,
    pub enable_fast_trace: bool,
    pub descriptor_heap_size: DescriptorHeapSizes,
    pub shader_cache_dir: std::path::PathBuf,
    pub pipeline_cache_dir: std::path::PathBuf,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum SeriesPreset {
    SeriesS,
    SeriesX,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct DescriptorHeapSizes {
    pub cbv_srv_uav: usize,
    pub sampler: usize,
    pub rtv: usize,
    pub dsv: usize,
}

impl Default for DescriptorHeapSizes {
    fn default() -> Self {
        Self {
            cbv_srv_uav: 1_000_000, // VODKA: 1M descriptors
            sampler: 2048,
            rtv: 1024,
            dsv: 1024,
        }
    }
}

impl Default for CoreConfig {
    fn default() -> Self {
        Self {
            vram_budget_mb: 8192,
            series_preset: SeriesPreset::SeriesS,
            pipeline_workers: 8,
            enable_ray_tracing: true,
            enable_fast_trace: true,
            descriptor_heap_size: DescriptorHeapSizes {
                cbv_srv_uav: 1_000_000,
                sampler: 2048,
                rtv: 1024,
                dsv: 1024,
            },
            shader_cache_dir: dirs::cache_dir().unwrap_or_default().join("don-pollo/shaders"),
            pipeline_cache_dir: dirs::cache_dir().unwrap_or_default().join("don-pollo/pipelines"),
        }
    }
}

/// Main engine handle
pub struct LarpCore {
    device: Arc<device::Device>,
    vram_manager: Arc<vram::VramManager>,
    descriptor_manager: descriptor::DescriptorManager,
    command_queue: command::CommandQueue,
    shader_translator: shader::ShaderTranslator,
    rt_manager: raytracing::RayTracingManager,
    profiler: profiler::Profiler,
}

impl LarpCore {
    /// Initialize the core engine
    pub async fn new(config: CoreConfig) -> Result<Self> {
        let device = device::Device::new(&config).await?;
        let profiler = profiler::Profiler::new();

        let vram_manager = Arc::new(vram::VramManager::new(
            device.clone(),
            config.vram_budget_mb,
            config.series_preset,
        )?);
        
        let descriptor_manager = descriptor::DescriptorManager::new(
            device.clone(),
            config.descriptor_heap_size,
        )?;
        
        let command_queue = command::CommandQueue::new(device.clone())?;
        
        let shader_translator = shader::ShaderTranslator::new(
            device.clone(),
            &config.shader_cache_dir,
        ).await?;
        
        let rt_manager = raytracing::RayTracingManager::new(
            device.clone(),
            vram_manager.clone(),
            config.enable_ray_tracing,
            config.enable_fast_trace,
        )?;

        Ok(Self {
            device,
            vram_manager,
            descriptor_manager,
            command_queue,
            shader_translator,
            rt_manager,
            profiler,
        })
    }

    pub fn device(&self) -> &Arc<device::Device> { &self.device }
    pub fn vram_manager(&self) -> &vram::VramManager { &self.vram_manager }
    pub fn descriptor_manager(&self) -> &descriptor::DescriptorManager { &self.descriptor_manager }
    pub fn command_queue(&self) -> &command::CommandQueue { &self.command_queue }
    pub fn shader_translator(&self) -> &shader::ShaderTranslator { &self.shader_translator }
    pub fn rt_manager(&self) -> &raytracing::RayTracingManager { &self.rt_manager }
    pub fn profiler(&self) -> &profiler::Profiler { &self.profiler }

    /// Prepare shaders offline (prewarm)
    pub async fn prepare_shaders(&self, game_path: &std::path::Path, pipelines: bool) -> Result<()> {
        self.shader_translator.prewarm(game_path, pipelines).await
    }

    /// Begin a new frame
    pub fn begin_frame(&mut self) -> command::FrameContext {
        self.command_queue.begin_frame()
    }

    /// End frame and present
    pub fn end_frame(&mut self, ctx: command::FrameContext) -> Result<()> {
        self.command_queue.end_frame(ctx)
    }
}
