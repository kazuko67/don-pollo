//! Motion Blur Shader Strip

use anyhow::Result;
use larp_core::device::Device;
use std::sync::Arc;
use windows::Win32::Graphics::Direct3D12::ID3D12GraphicsCommandList7;

pub struct MotionBlurStrip {
    device: Arc<Device>,
    shader: Option<Vec<u8>>,
}

impl MotionBlurStrip {
    pub fn new(device: Arc<Device>) -> Result<Self> {
        Ok(Self {
            device,
            shader: None,
        })
    }

    pub fn apply(&self, _cmd_list: &ID3D12GraphicsCommandList7) -> Result<()> {
        // This would bind the zero-motion-blur shader
        // The shader replaces the motion blur composite pass
        // PS_EarlyComposite_MotionBlur_* -> returns original color
        Ok(())
    }
}