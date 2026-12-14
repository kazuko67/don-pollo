//! Depth of Field Shader Strip

use anyhow::Result;
use larp_core::device::Device;
use std::sync::Arc;
use windows::Win32::Graphics::Direct3D12::ID3D12GraphicsCommandList7;

pub struct DepthOfFieldStrip {
    device: Arc<Device>,
    shader: Option<Vec<u8>>,
}

impl DepthOfFieldStrip {
    pub fn new(device: Arc<Device>) -> Result<Self> {
        Ok(Self {
            device,
            shader: None,
        })
    }

    pub fn apply(&self, _cmd_list: &ID3D12GraphicsCommandList7) -> Result<()> {
        // Replaces PS_EarlyComposite_DepthOfField_* with pass-through
        Ok(())
    }
}