//! larp-ultrawide: VI-Ultrawide built-in
//! 21:9, 32:9, any aspect. HUD/menu scaling. No dxgi.dll needed.

#![warn(missing_docs)]

pub mod shader_patches;
pub mod hud_scaling;
pub mod resolution;
pub mod options;

use anyhow::Result;
use std::path::PathBuf;
use larp_core::device::Device;
use parking_lot::RwLock;
use std::sync::Arc;

/// Ultrawide configuration
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct UltrawideConfig {
    pub enabled: bool,
    pub fixed_resolution: Option<(u32, u32)>,
    pub fov_scale: f32,
    pub hud_scale: f32,
    pub disable_upscaling: bool,
    pub aspect_ratio: AspectRatio,
    pub options_path: PathBuf,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum AspectRatio {
    Auto,
    R16_9,
    R16_10,
    R21_9,
    R32_9,
    R48_9,
    Custom(f32),
}

impl Default for UltrawideConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            fixed_resolution: None,
            fov_scale: 1.0,
            hud_scale: 1.0,
            disable_upscaling: false,
            aspect_ratio: AspectRatio::Auto,
            options_path: dirs::config_dir().unwrap_or_default().join("larp/ultrawide/uw-options.ini"),
        }
    }
}

/// Ultrawide manager
pub struct UltrawideManager {
    config: RwLock<UltrawideConfig>,
    device: Arc<Device>,
    shader_patches: shader_patches::ShaderPatches,
    hud_scaler: hud_scaling::HudScaler,
    active: bool,
}

impl UltrawideManager {
    pub fn new(device: Arc<Device>, config: &UltrawideConfig) -> Result<Self> {
        let shader_patches = shader_patches::ShaderPatches::new(device.clone())?;
        let hud_scaler = hud_scaling::HudScaler::new(device.clone())?;
        
        Ok(Self {
            config: RwLock::new(config.clone()),
            device,
            shader_patches,
            hud_scaler,
            active: config.enabled,
        })
    }

    pub fn set_enabled(&mut self, enabled: bool) {
        self.active = enabled;
        self.config.write().enabled = enabled;
    }

    pub fn is_active(&self) -> bool { self.active }

    pub fn apply(&mut self, output_size: (u32, u32), render_size: (u32, u32)) -> Result<()> {
        if !self.active { return Ok(()); }
        
        let config = self.config.read();
        
        // Calculate aspect ratio
        let aspect = match config.aspect_ratio {
            AspectRatio::Auto => output_size.0 as f32 / output_size.1 as f32,
            AspectRatio::R16_9 => 16.0/9.0,
            AspectRatio::R16_10 => 16.0/10.0,
            AspectRatio::R21_9 => 21.0/9.0,
            AspectRatio::R32_9 => 32.0/9.0,
            AspectRatio::R48_9 => 48.0/9.0,
            AspectRatio::Custom(a) => a,
        };
        
        // Apply shader patches (projection matrix, FOV, HUD)
        self.shader_patches.apply(
            aspect,
            config.fov_scale,
            config.hud_scale,
            render_size,
            output_size,
        )?;
        
        // Apply HUD/menu scaling
        self.hud_scaler.apply(config.hud_scale, output_size)?;
        
        Ok(())
    }

    pub fn save_options(&self) -> Result<()> {
        let config = self.config.read();
        let mut ini = ini::Ini::new();
        ini.with_section(Some("Ultrawide"))
            .set("Enabled", config.enabled.to_string())
            .set("FixedResolutionX", config.fixed_resolution.map(|r| r.0.to_string()).unwrap_or_default())
            .set("FixedResolutionY", config.fixed_resolution.map(|r| r.1.to_string()).unwrap_or_default())
            .set("FOVScale", config.fov_scale.to_string())
            .set("HUDScale", config.hud_scale.to_string())
            .set("DisableUpscaling", config.disable_upscaling.to_string());
        ini.write_to_file(&config.options_path)?;
        Ok(())
    }

    pub fn load_options(&mut self) -> Result<()> {
        let path = self.config.read().options_path.clone();
        if path.exists() {
            let ini = ini::Ini::load_from_file(&path)?;
            let mut config = self.config.write();
            if let Some(sec) = ini.section(Some("Ultrawide")) {
                config.enabled = sec.get("Enabled").and_then(|v| v.parse().ok()).unwrap_or(false);
                config.fov_scale = sec.get("FOVScale").and_then(|v| v.parse().ok()).unwrap_or(1.0);
                config.hud_scale = sec.get("HUDScale").and_then(|v| v.parse().ok()).unwrap_or(1.0);
                config.disable_upscaling = sec.get("DisableUpscaling").and_then(|v| v.parse().ok()).unwrap_or(false);
            }
        }
        Ok(())
    }
}