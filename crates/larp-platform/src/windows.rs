//! Windows Platform Implementation

use crate::{PlatformPaths, PlatformCapabilities};
use anyhow::Result;
use std::path::PathBuf;
use directories::ProjectDirs;

pub fn get_platform_paths() -> Result<PlatformPaths> {
    let proj_dirs = ProjectDirs::from("com", "don-pollo", "don-pollo")
        .ok_or_else(|| anyhow::anyhow!("Could not determine project directories"))?;
    
    Ok(PlatformPaths {
        data_dir: proj_dirs.data_local_dir().to_path_buf(),
        cache_dir: proj_dirs.cache_dir().to_path_buf(),
        config_dir: proj_dirs.config_dir().to_path_buf(),
        shader_cache_dir: proj_dirs.cache_dir().join("shaders"),
        pipeline_cache_dir: proj_dirs.cache_dir().join("pipelines"),
        game_dir: None,
        proton_prefix: None,
        pressure_vessel_root: None,
    })
}

pub fn get_capabilities() -> PlatformCapabilities {
    PlatformCapabilities {
        d3d12_native: true,
        dxvk: false,
        vkd3d: false,
        nvapi: true,
        shader_model_6_6: true,
        ray_tracing: true,
        frame_generation: true,
    }
}