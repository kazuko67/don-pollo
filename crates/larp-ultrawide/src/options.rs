//! UltraWide Options (uw-options.ini)

use anyhow::Result;
use std::path::PathBuf;
use ini::Ini;

#[derive(Debug, Clone)]
pub struct UltraWideOptions {
    pub enabled: bool,
    pub fixed_resolution_x: Option<u32>,
    pub fixed_resolution_y: Option<u32>,
    pub fov_scale: f32,
    pub hud_scale: f32,
    pub disable_upscaling: bool,
    pub path: PathBuf,
}

impl Default for UltraWideOptions {
    fn default() -> Self {
        Self {
            enabled: false,
            fixed_resolution_x: None,
            fixed_resolution_y: None,
            fov_scale: 1.0,
            hud_scale: 1.0,
            disable_upscaling: false,
            path: PathBuf::from("ultrawide/uw-options.ini"),
        }
    }
}

impl UltraWideOptions {
    pub fn load(path: &PathBuf) -> Result<Self> {
        if !path.exists() {
            return Ok(Self::default());
        }
        
        let ini = Ini::load_from_file(path)?;
        let mut opts = Self::default();
        opts.path = path.clone();
        
        if let Some(sec) = ini.section(Some("Ultrawide")) {
            opts.enabled = sec.get("Enabled").and_then(|v| v.parse().ok()).unwrap_or(false);
            opts.fixed_resolution_x = sec.get("FixedResolutionX").and_then(|v| v.parse().ok());
            opts.fixed_resolution_y = sec.get("FixedResolutionY").and_then(|v| v.parse().ok());
            opts.fov_scale = sec.get("FOVScale").and_then(|v| v.parse().ok()).unwrap_or(1.0);
            opts.hud_scale = sec.get("HUDScale").and_then(|v| v.parse().ok()).unwrap_or(1.0);
            opts.disable_upscaling = sec.get("DisableUpscaling").and_then(|v| v.parse().ok()).unwrap_or(false);
        }
        
        Ok(opts)
    }

    pub fn save(&self) -> Result<()> {
        let mut ini = Ini::new();
        ini.with_section(Some("Ultrawide"))
            .set("Enabled", self.enabled.to_string())
            .set("FixedResolutionX", self.fixed_resolution_x.map(|v| v.to_string()).unwrap_or_default())
            .set("FixedResolutionY", self.fixed_resolution_y.map(|v| v.to_string()).unwrap_or_default())
            .set("FOVScale", self.fov_scale.to_string())
            .set("HUDScale", self.hud_scale.to_string())
            .set("DisableUpscaling", self.disable_upscaling.to_string());
        
        ini.write_to_file(&self.path)?;
        Ok(())
    }
}