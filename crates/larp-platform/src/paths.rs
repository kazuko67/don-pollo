//! Platform-independent path utilities

use std::path::PathBuf;

/// Get platform-specific paths
pub fn get_data_dir() -> PathBuf {
    directories::ProjectDirs::from("com", "don-pollo", "don-pollo")
        .map(|d| d.data_local_dir().to_path_buf())
        .unwrap_or_else(|| PathBuf::from("data"))
}

pub fn get_cache_dir() -> PathBuf {
    directories::ProjectDirs::from("com", "don-pollo", "don-pollo")
        .map(|d| d.cache_dir().to_path_buf())
        .unwrap_or_else(|| PathBuf::from("cache"))
}

pub fn get_config_dir() -> PathBuf {
    directories::ProjectDirs::from("com", "don-pollo", "don-pollo")
        .map(|d| d.config_dir().to_path_buf())
        .unwrap_or_else(|| PathBuf::from("config"))
}

pub fn get_shader_cache_dir() -> PathBuf {
    get_cache_dir().join("shaders")
}

pub fn get_pipeline_cache_dir() -> PathBuf {
    get_cache_dir().join("pipelines")
}