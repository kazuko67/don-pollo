//! HUD/UI Scaling for Ultrawide

use anyhow::Result;
use larp_core::device::Device;
use std::sync::Arc;
use d3d12::CommandList;

pub struct HudScaler {
    device: Arc<Device>,
    scale: f32,
}

impl HudScaler {
    pub fn new(device: Arc<Device>) -> Result<Self> {
        Ok(Self {
            device,
            scale: 1.0,
        })
    }

    pub fn apply(&mut self, scale: f32, output_size: (u32, u32)) -> Result<()> {
        self.scale = scale;
        // Scale HUD vertex positions
        // Scale menu UI
        // Scale loading screen art
        Ok(())
    }
}