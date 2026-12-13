//! Post-FX Manager - coordinates all post-processing strips

use crate::{PostFxConfig, PostFxEffect, PostFxManager};
use crate::motion_blur::MotionBlurStrip;
use crate::depth_of_field::DepthOfFieldStrip;
use crate::vignette::VignetteStrip;
use crate::aim_vignette::AimVignetteStrip;
use crate::dark_edges::DarkEdgesStrip;
use crate::heat_haze::HeatHazeStrip;
use anyhow::Result;
use larp_core::device::Device;
use std::sync::Arc;
use parking_lot::RwLock;
use d3d12::CommandList;

impl PostFxManager {
    pub fn new(device: Arc<Device>, config: &PostFxConfig) -> Result<Self> {
        Ok(Self {
            config: RwLock::new(config.clone()),
            motion_blur: MotionBlurStrip::new(device.clone())?,
            depth_of_field: DepthOfFieldStrip::new(device.clone())?,
            vignette: VignetteStrip::new(device.clone())?,
            aim_vignette: AimVignetteStrip::new(device.clone())?,
            dark_edges: DarkEdgesStrip::new(device.clone())?,
            heat_haze: HeatHazeStrip::new(device.clone())?,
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

    pub fn apply_all(&self, cmd_list: &dyn CommandList) -> Result<()> {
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