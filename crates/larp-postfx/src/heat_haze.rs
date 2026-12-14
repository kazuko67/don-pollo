//! Heat Haze Shader Strip

use anyhow::Result;
use larp_core::device::Device;
use std::sync::Arc;
use windows::Win32::Graphics::Direct3D12::ID3D12GraphicsCommandList7;

pub struct HeatHazeStrip {
    device: Arc<Device>,
    shader: Option<Vec<u8>>,
}

impl HeatHazeStrip {
    pub fn new(device: Arc<Device>) -> Result<Self> {
        Ok(Self {
            device,
            shader: None,
        })
    }

    pub fn apply(&self, _cmd_list: &ID3D12GraphicsCommandList7) -> Result<()> {
        // Takes zero-heat-haze skip path in:
        // PS_EarlyComposite_HeatHaze_*
        // CS_*ApplyDiffusionInScattering_HeatHaze
        Ok(())
    }
}