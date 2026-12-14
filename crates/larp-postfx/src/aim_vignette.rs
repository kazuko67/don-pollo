//! Aim Vignette Shader Strip

use anyhow::Result;
use larp_core::device::Device;
use std::sync::Arc;
use windows::Win32::Graphics::Direct3D12::ID3D12GraphicsCommandList7;

pub struct AimVignetteStrip {
    device: Arc<Device>,
    shader: Option<Vec<u8>>,
}

impl AimVignetteStrip {
    pub fn new(device: Arc<Device>) -> Result<Self> {
        Ok(Self {
            device,
            shader: None,
        })
    }

    pub fn apply(&self, _cmd_list: &ID3D12GraphicsCommandList7) -> Result<()> {
        // Replaces aim/speed vignette composite passes
        Ok(())
    }
}