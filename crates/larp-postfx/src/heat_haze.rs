//! Heat Haze Shader Strip

use anyhow::Result;
use larp_core::device::Device;
use std::sync::Arc;
use d3d12::CommandList;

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

    pub fn apply(&self, _cmd_list: &dyn CommandList) -> Result<()> {
        // Takes zero-heat-haze skip path in:
        // PS_EarlyComposite_HeatHaze_*
        // CS_*ApplyDiffusionInScattering_HeatHaze
        Ok(())
    }
}