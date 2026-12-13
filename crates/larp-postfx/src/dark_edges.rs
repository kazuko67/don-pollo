//! Dark Edges Shader Strip

use anyhow::Result;
use larp_core::device::Device;
use std::sync::Arc;
use d3d12::CommandList;

pub struct DarkEdgesStrip {
    device: Arc<Device>,
    shader: Option<Vec<u8>>,
}

impl DarkEdgesStrip {
    pub fn new(device: Arc<Device>) -> Result<Self> {
        Ok(Self {
            device,
            shader: None,
        })
    }

    pub fn apply(&self, _cmd_list: &dyn CommandList) -> Result<()> {
        // Replaces dark top/bottom/side gradients
        Ok(())
    }
}