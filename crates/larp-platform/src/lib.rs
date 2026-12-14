//! larp-platform: Platform abstraction
//! Windows (native), Linux/Proton (Wine), SteamOS (Pressure Vessel)

#![warn(missing_docs)]

#[cfg(target_os = "windows")]
pub mod windows;
#[cfg(target_os = "linux")]
pub mod linux;
pub mod steam;
pub mod paths;

use anyhow::Result;
use std::path::PathBuf;

/// Platform type
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Platform {
    Windows,
    LinuxProton,
    SteamOS,
}

impl Platform {
    pub fn current() -> Self {
        #[cfg(target_os = "windows")] { return Platform::Windows; }
        #[cfg(target_os = "linux")] {
            if steam::is_steamos() { Platform::SteamOS } else { Platform::LinuxProton }
        }
    }
}

/// Platform-specific paths
pub struct PlatformPaths {
    pub data_dir: PathBuf,
    pub cache_dir: PathBuf,
    pub config_dir: PathBuf,
    pub shader_cache_dir: PathBuf,
    pub pipeline_cache_dir: PathBuf,
    pub game_dir: Option<PathBuf>,
    pub proton_prefix: Option<PathBuf>,
    pub pressure_vessel_root: Option<PathBuf>,
}

impl PlatformPaths {
    pub fn new(platform: Platform) -> Result<Self> {
        match platform {
            Platform::Windows => Self::windows(),
            Platform::LinuxProton => Self::linux_proton(),
            Platform::SteamOS => Self::steamos(),
        }
    }
    
    #[cfg(target_os = "windows")]
    fn windows() -> Result<Self> {
        Ok(Self {
            data_dir: dirs::data_local_dir().unwrap().join("larp/data"),
            cache_dir: dirs::cache_dir().unwrap().join("larp"),
            config_dir: dirs::config_dir().unwrap().join("larp"),
            shader_cache_dir: dirs::cache_dir().unwrap().join("larp/shaders"),
            pipeline_cache_dir: dirs::cache_dir().unwrap().join("larp/pipelines"),
            game_dir: None,
            proton_prefix: None,
            pressure_vessel_root: None,
        })
    }
    
    #[cfg(target_os = "linux")]
    fn linux_proton() -> Result<Self> {
        let proton_prefix = std::env::var("STEAM_COMPAT_DATA_PATH").ok()
            .map(PathBuf::from)
            .or_else(|| dirs::home_dir().map(|h| h.join(".steam/steam/steamapps/compatdata/1234567890/pfx")));
        
        Ok(Self {
            data_dir: dirs::data_local_dir().unwrap().join("larp/data"),
            cache_dir: dirs::cache_dir().unwrap().join("larp"),
            config_dir: dirs::config_dir().unwrap().join("larp"),
            shader_cache_dir: dirs::cache_dir().unwrap().join("larp/shaders"),
            pipeline_cache_dir: dirs::cache_dir().unwrap().join("larp/pipelines"),
            game_dir: None,
            proton_prefix,
            pressure_vessel_root: std::env::var("PRESSURE_VESSEL_ROOT").ok().map(PathBuf::from),
        })
    }
    
    #[cfg(target_os = "linux")]
    fn steamos() -> Result<Self> {
        let mut paths = Self::linux_proton()?;
        paths.pressure_vessel_root = Some(PathBuf::from("/run/pressure-vessel"));
        Ok(paths)
    }

    // The `Platform` enum is shared by every target; on non-Linux builds the
    // Linux variants must still resolve, so they report a clear error instead
    // of failing to compile.
    #[cfg(not(target_os = "linux"))]
    fn linux_proton() -> Result<Self> {
        anyhow::bail!("Linux/Proton paths are only available on Linux")
    }

    #[cfg(not(target_os = "linux"))]
    fn steamos() -> Result<Self> {
        anyhow::bail!("SteamOS paths are only available on Linux")
    }
}

/// Platform capabilities
#[derive(Debug, Clone)]
pub struct PlatformCapabilities {
    pub d3d12_native: bool,
    pub dxvk: bool,
    pub vkd3d: bool,
    pub nvapi: bool,
    pub shader_model_6_6: bool,
    pub ray_tracing: bool,
    pub frame_generation: bool,
}

impl PlatformCapabilities {
    pub fn detect() -> Self {
        #[cfg(target_os = "windows")] {
            Self {
                d3d12_native: true,
                dxvk: false,
                vkd3d: false,
                nvapi: true,
                shader_model_6_6: true,
                ray_tracing: true,
                frame_generation: true,
            }
        }
        #[cfg(target_os = "linux")] {
            Self {
                d3d12_native: false,
                dxvk: true,
                vkd3d: true,
                nvapi: std::path::Path::new("/usr/lib/wine/nvapi64.dll").exists(),
                shader_model_6_6: true, // via vkd3d-proton
                ray_tracing: true, // via vkd3d-proton
                frame_generation: true, // via vkd3d-proton + Streamline
            }
        }
    }
}