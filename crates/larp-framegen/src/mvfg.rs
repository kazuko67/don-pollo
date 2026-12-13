//! MVFG Frame Generation backend

use super::{FrameGenerator, FrameGenBackend, FrameGenMode, FrameGenInitParams, FrameGenFrameParams, FrameGenResult};
use async_trait::async_trait;
use larp_core::device::Device;
use anyhow::Result;
use std::sync::Arc;
use d3d12::Resource;

pub struct MvfgFrameGen {
    initialized: bool,
    mode: FrameGenMode,
    output_size: (u32, u32),
}

impl MvfgFrameGen {
    pub fn new() -> Self {
        Self {
            initialized: false,
            mode: FrameGenMode::X2,
            output_size: (0, 0),
        }
    }

    pub async fn check_availability(_device: &Device) -> bool {
        false // Not implemented
    }
}

impl Default for MvfgFrameGen {
    fn default() -> Self { Self::new() }
}

#[async_trait]
impl FrameGenerator for MvfgFrameGen {
    fn name(&self) -> &'static str { "MVFG Frame Gen" }
    fn backend(&self) -> FrameGenBackend { FrameGenBackend::MVFG }
    fn is_available(&self) -> bool { self.initialized }
    fn mode(&self) -> FrameGenMode { self.mode }
    
    async fn initialize(&mut self, _device: Arc<Device>, params: FrameGenInitParams) -> Result<()> {
        self.mode = params.mode;
        self.output_size = params.output_size;
        self.initialized = true;
        Ok(())
    }
    
    async fn generate(&mut self, _cmd_list: &dyn d3d12::CommandList, params: FrameGenFrameParams) -> Result<FrameGenResult> {
        if !self.initialized || self.mode == FrameGenMode::Off {
            return Ok(FrameGenResult { output: params.color, generated_frames: 0, latency_ms: 0.0 });
        }
        
        let generated = self.mode.multiplier() - 1;
        
        Ok(FrameGenResult {
            output: params.color,
            generated_frames: generated,
            latency_ms: 0.0,
        })
    }
    
    fn set_mode(&mut self, mode: FrameGenMode) {
        self.mode = mode;
    }
    
    fn shutdown(&mut self) -> Result<()> {
        self.initialized = false;
        Ok(())
    }
}