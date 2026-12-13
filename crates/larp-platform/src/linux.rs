//! Linux/Proton Platform Implementation

use crate::{PlatformPaths, PlatformCapabilities};
use anyhow::Result;
use std::path::PathBuf;
use std::env;

pub fn get_platform_paths() -> Result<PlatformPaths> {
    let proj_dirs = directories::ProjectDirs::from("com", "don-pollo", "don-pollo")
        .ok_or_else(|| anyhow::anyhow!("Could not determine project directories"))?;
    
    // Proton prefix detection
    let proton_prefix = env::var("STEAM_COMPAT_DATA_PATH").ok()
        .map(PathBuf::from)
        .or_else(|| {
            dirs::home_dir().map(|h| h.join(".steam/steam/steamapps/compatdata/1234567890/pfx"))
        });
    
    let pressure_vessel_root = env::var("PRESSURE_VESSEL_ROOT").ok().map(PathBuf::from);
    
    Ok(PlatformPaths {
        data_dir: proj_dirs.data_local_dir().to_path_buf(),
        cache_dir: proj_dirs.cache_dir().to_path_buf(),
        config_dir: proj_dirs.config_dir().to_path_buf(),
        shader_cache_dir: proj_dirs.cache_dir().join("shaders"),
        pipeline_cache_dir: proj_dirs.cache_dir().join("pipelines"),
        game_dir: None,
        proton_prefix,
        pressure_vessel_root,
    })
}

pub fn get_capabilities() -> PlatformCapabilities {
    PlatformCapabilities {
        d3d12_native: false,
        dxvk: true,
        vkd3d: true,
        nvapi: PathBuf::from("/usr/lib/wine/nvapi64.dll").exists(),
        shader_model_6_6: true, // via vkd3d-proton
        ray_tracing: true,      // via vkd3d-proton
        frame_generation: true, // via vkd3d-proton + Streamline
    }
}

pub fn is_steamos() -> bool {
    // Check for SteamOS
    PathBuf::from("/etc/os-release").exists() && 
    std::fs::read_to_string("/etc/os-release")
        .map(|s| s.contains("steamos"))
        .unwrap_or(false)
}