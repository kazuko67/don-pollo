//! larp-postfx: Post-processing shader/hook strips
//! Motion blur, DoF, vignette, aim vignette, dark edges, heat haze

#![warn(missing_docs)]

pub mod motion_blur;
pub mod depth_of_field;
pub mod vignette;
pub mod aim_vignette;
pub mod dark_edges;
pub mod heat_haze;

use anyhow::Result;
use larp_core::device::Device;
use parking_lot::RwLock;
use std::sync::Arc;

/// Post-FX configuration (all ON by default - preserves original look)
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct PostFxConfig {
    pub motion_blur: bool,
    pub depth_of_field: bool,
    pub vignette: bool,
    pub aim_vignette: bool,
    pub dark_edges: bool,
    pub heat_haze: bool,
}

impl Default for PostFxConfig {
    fn default() -> Self {
        Self {
            motion_blur: true,
            depth_of_field: true,
            vignette: true,
            aim_vignette: true,
            dark_edges: true,
            heat_haze: true,
        }
    }
}

/// Post-FX manager
pub struct PostFxManager {
    config: RwLock<PostFxConfig>,
    device: Arc<Device>,
    motion_blur: motion_blur::MotionBlurStrip,
    depth_of_field: depth_of_field::DepthOfFieldStrip,
    vignette: vignette::VignetteStrip,
    aim_vignette: aim_vignette::AimVignetteStrip,
    dark_edges: dark_edges::DarkEdgesStrip,
    heat_haze: heat_haze::HeatHazeStrip,
}

impl PostFxManager {
    pub fn new(device: Arc<Device>, config: &PostFxConfig) -> Result<Self> {
        Ok(Self {
            config: RwLock::new(config.clone()),
            motion_blur: motion_blur::MotionBlurStrip::new(device.clone())?,
            depth_of_field: depth_of_field::DepthOfFieldStrip::new(device.clone())?,
            vignette: vignette::VignetteStrip::new(device.clone())?,
            aim_vignette: aim_vignette::AimVignetteStrip::new(device.clone())?,
            dark_edges: dark_edges::DarkEdgesStrip::new(device.clone())?,
            heat_haze: heat_haze::HeatHazeStrip::new(device.clone())?,
            device,
        })
    }

    pub fn set(&self, effect: PostFxEffect, enabled: bool) {
        let mut config = self.config.write();
        match effect {
            PostFxEffect::MotionBlur => config.motion_blur = enabled,
            PostFxEffect::DepthOfField => config.depth_of_field = enabled,
            PostFxEffect::Vignette => config.vignette = enabled,
            PostFxEffect::AimVignette => config.aim_vignette = enabled,
            PostFxEffect::DarkEdges => config.dark_edges = enabled,
            PostFxEffect::HeatHaze => config.heat_haze = enabled,
        }
    }

    pub fn get(&self, effect: PostFxEffect) -> bool {
        let config = self.config.read();
        match effect {
            PostFxEffect::MotionBlur => config.motion_blur,
            PostFxEffect::DepthOfField => config.depth_of_field,
            PostFxEffect::Vignette => config.vignette,
            PostFxEffect::AimVignette => config.aim_vignette,
            PostFxEffect::DarkEdges => config.dark_edges,
            PostFxEffect::HeatHaze => config.heat_haze,
        }
    }

    pub fn apply_all(&self, cmd_list: &windows::Win32::Graphics::Direct3D12::ID3D12GraphicsCommandList7) -> Result<()> {
        let config = self.config.read();
        
        if !config.motion_blur { self.motion_blur.apply(cmd_list)?; }
        if !config.depth_of_field { self.depth_of_field.apply(cmd_list)?; }
        if !config.vignette { self.vignette.apply(cmd_list)?; }
        if !config.aim_vignette { self.aim_vignette.apply(cmd_list)?; }
        if !config.dark_edges { self.dark_edges.apply(cmd_list)?; }
        if !config.heat_haze { self.heat_haze.apply(cmd_list)?; }
        
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PostFxEffect {
    MotionBlur,
    DepthOfField,
    Vignette,
    AimVignette,
    DarkEdges,
    HeatHaze,
}