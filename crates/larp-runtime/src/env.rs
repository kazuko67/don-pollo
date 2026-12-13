//! Environment variable handling

use std::collections::HashMap;

/// All LARP_* environment variables
pub struct EnvVars;

impl EnvVars {
    // Core
    pub const DATA_DIR: &str = "LARP_DATA_DIR";
    pub const CACHE_DIR: &str = "LARP_CACHE_DIR";
    pub const SHADER_REPLACE: &str = "LARP_SHADER_REPLACE";
    pub const PIPELINE_CACHE_DIR: &str = "LARP_PIPELINE_CACHE_DIR";
    
    // Graphics
    pub const RESOLUTION: &str = "LARP_RESOLUTION";
    pub const FRAME_RATE: &str = "LARP_FRAME_RATE";
    pub const UPSCALER: &str = "LARP_UPSCALER";
    pub const UPSCALER_MODE: &str = "LARP_UPSCALER_MODE";
    pub const FRAME_GENERATION: &str = "LARP_FRAME_GENERATION";
    pub const REFLEX: &str = "LARP_REFLEX";
    pub const HDR: &str = "LARP_HDR";
    pub const ULTRAWIDE: &str = "LARP_ULTRAWIDE";
    
    // Upscaler paths
    pub const DLSS_PATH: &str = "LARP_DLSS_PATH";
    pub const FSR_PATH: &str = "LARP_FSR_PATH";
    pub const XESS_PATH: &str = "LARP_XESS_PATH";
    pub const STREAMLINE_DIR: &str = "LARP_STREAMLINE_DIR";
    pub const MFG_UNLOCKER: &str = "LARP_MFG_UNLOCKER";
    
    // Frame Gen
    pub const FG_BACKEND: &str = "LARP_FG_BACKEND";
    pub const FG_MODE: &str = "LARP_FG_MODE";
    
    // Input
    pub const CONTROLS: &str = "LARP_CONTROLS";
    pub const PROMPTS: &str = "LARP_PROMPTS";
    pub const DUALSENSE: &str = "LARP_DUALSENSE";
    pub const DS_LIGHTBAR: &str = "LARP_DS_LIGHTBAR";
    pub const DS_TRIGGERS: &str = "LARP_DS_TRIGGERS";
    pub const HIDE_PAD_CURSOR: &str = "LARP_HIDE_PAD_CURSOR";
    pub const SDL_PATH: &str = "LARP_SDL_PATH";
    
    // Post-FX
    pub const MOTION_BLUR: &str = "LARP_MOTION_BLUR";
    pub const DEPTH_OF_FIELD: &str = "LARP_DEPTH_OF_FIELD";
    pub const VIGNETTE: &str = "LARP_VIGNETTE";
    pub const AIM_VIGNETTE: &str = "LARP_AIM_VIGNETTE";
    pub const DARK_EDGES: &str = "LARP_DARK_EDGES";
    pub const HEAT_HAZE: &str = "LARP_HEAT_HAZE";
    
    // Mods
    pub const MODS_DIR: &str = "LARP_MODS_DIR";
    pub const NO_MODS: &str = "LARP_NO_MODS";
    pub const TRAINER: &str = "LARP_TRAINER";
    
    // Diagnostics
    pub const HITCH_MS: &str = "LARP_HITCH_MS";
    pub const THIN_PRIORITY: &str = "LARP_THIN_PRIORITY";
    pub const BG_ECORES: &str = "LARP_BG_ECORES";
    pub const IN_WORLD_PIPELINE_WORKERS: &str = "LARP_IN_WORLD_PIPELINE_WORKERS";
    pub const LAZY_PIPELINES: &str = "LARP_LAZY_PIPELINES";
    pub const PIPELINE_BANNER: &str = "LARP_PIPELINE_BANNER";
    pub const KEEP_GRAPHICS_PIPELINES: &str = "LARP_KEEP_GRAPHICS_PIPELINES";
    pub const RR_PREWARM_SR: &str = "LARP_RR_PREWARM_SR";
    pub const DLSS_KEEP_SR: &str = "LARP_DLSS_KEEP_SR";
    
    // Language
    pub const LANGUAGE: &str = "LARP_LANGUAGE";
    
    // Stream Budget
    pub const STREAM_BUDGET: &str = "LARP_STREAM_BUDGET";
    
    /// Get all known env vars with descriptions
    pub fn all() -> HashMap<&'static str, &'static str> {
        let mut map = HashMap::new();
        map.insert(Self::DATA_DIR, "Data directory (saves, settings)");
        map.insert(Self::CACHE_DIR, "Cache directory (shaders, pipelines)");
        map.insert(Self::RESOLUTION, "Output resolution (e.g. 1920x1080)");
        map.insert(Self::FRAME_RATE, "Frame rate cap");
        map.insert(Self::UPSCALER, "Upscaler: dlss, fsr, xess, auto");
        map.insert(Self::UPSCALER_MODE, "Upscaler quality mode");
        map.insert(Self::FRAME_GENERATION, "Frame generation: on, off, 2x, 3x, 4x");
        map.insert(Self::REFLEX, "NVIDIA Reflex low latency");
        map.insert(Self::HDR, "HDR10 output");
        map.insert(Self::ULTRAWIDE, "Ultrawide mode");
        map.insert(Self::DLSS_PATH, "Path to DLSS DLLs");
        map.insert(Self::FSR_PATH, "Path to FSR DLLs");
        map.insert(Self::XESS_PATH, "Path to XeSS DLLs");
        map.insert(Self::STREAMLINE_DIR, "Path to Streamline");
        map.insert(Self::MFG_UNLOCKER, "Path to MFG-Unlocker.dll");
        map.insert(Self::FG_BACKEND, "Frame gen backend: dlss, fsr, xess, mvfg, streamline");
        map.insert(Self::CONTROLS, "Input mode: auto, mnk, pad");
        map.insert(Self::PROMPTS, "Button prompts: auto, playstation, keys, xbox");
        map.insert(Self::DUALSENSE, "Enable DualSense HID");
        map.insert(Self::DS_LIGHTBAR, "DualSense lightbar");
        map.insert(Self::DS_TRIGGERS, "DualSense adaptive triggers");
        map.insert(Self::MOTION_BLUR, "Motion blur toggle");
        map.insert(Self::DEPTH_OF_FIELD, "Depth of field toggle");
        map.insert(Self::VIGNETTE, "Vignette toggle");
        map.insert(Self::AIM_VIGNETTE, "Aim vignette toggle");
        map.insert(Self::DARK_EDGES, "Dark edges toggle");
        map.insert(Self::HEAT_HAZE, "Heat haze toggle");
        map.insert(Self::MODS_DIR, "Additional mods directory");
        map.insert(Self::NO_MODS, "Disable mods");
        map.insert(Self::TRAINER, "Enable trainer");
        map.insert(Self::HITCH_MS, "Log frames >= N ms");
        map.insert(Self::LANGUAGE, "UI language");
        map.insert(Self::STREAM_BUDGET, "Streaming budget (MB)");
        map
    }
    
    /// Apply env vars to config
    pub fn apply_to_config(config: &mut crate::RuntimeConfig) {
        if let Ok(v) = std::env::var(Self::RESOLUTION) {
            if let Some((w, h)) = v.split_once('x') {
                config.resolution = (w.parse().unwrap_or(1920), h.parse().unwrap_or(1080));
            }
        }
        if let Ok(v) = std::env::var(Self::FRAME_RATE) {
            config.fps_limit = v.parse().ok();
        }
        if let Ok(v) = std::env::var(Self::UPSCALER) {
            config.upscaler = v;
        }
        if let Ok(v) = std::env::var(Self::UPSCALER_MODE) {
            config.upscaler_mode = v;
        }
        if let Ok(v) = std::env::var(Self::FRAME_GENERATION) {
            config.frame_gen = !matches!(v.as_str(), "off" | "0" | "false");
            config.frame_gen_mode = v;
        }
        if let Ok(v) = std::env::var(Self::REFLEX) {
            config.reflex = v != "0" && v != "false";
        }
        if let Ok(v) = std::env::var(Self::HDR) {
            config.hdr = v != "0" && v != "false";
        }
        if let Ok(v) = std::env::var(Self::ULTRAWIDE) {
            config.ultrawide = v != "0" && v != "false";
        }
        if let Ok(v) = std::env::var(Self::LANGUAGE) {
            config.language = v;
        }
    }
}