//! CLI argument parsing

use clap::{Parser, Subcommand, ValueEnum};
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "don-pollo", version, about = "Don Pollo - Xbox Series Compatibility Layer")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,

    #[arg(long, global = true, help = "Enable verbose logging")]
    pub verbose: bool,

    #[arg(long, global = true, help = "Config file path")]
    pub config: Option<PathBuf>,

    #[arg(long, global = true, help = "Data directory")]
    pub data_dir: Option<PathBuf>,

    #[arg(long, global = true, help = "Cache directory")]
    pub cache_dir: Option<PathBuf>,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Run the game
    Run {
        #[arg(help = "Path to game_scarlett_master.exe")]
        game_exe: PathBuf,
        
        #[arg(long, help = "Execute immediately without launcher")]
        execute: bool,
        
        #[arg(long, value_enum, help = "Console preset")]
        console: Option<ConsolePreset>,
        
        #[arg(long, help = "Resolution (WxH)")]
        resolution: Option<String>,
        
        #[arg(long, help = "Upscaler (dlss, fsr, xess, auto)")]
        upscaler: Option<String>,
        
        #[arg(long, help = "Frame generation (on/off/2x/3x/4x)")]
        frame_gen: Option<String>,

        #[arg(long, help = "Launch in fullscreen mode")]
        fullscreen: bool,

        #[arg(long, help = "Enable V-Sync")]
        vsync: bool,

        #[arg(long, help = "Frame rate cap (FPS)")]
        fps_limit: Option<u32>,

        #[arg(long, help = "Enable low-latency frame pacing (SetMaximumFrameLatency)")]
        reflex: bool,

        #[arg(long, help = "Request HDR output")]
        hdr: bool,

        #[arg(long, help = "Request ultrawide aspect handling")]
        ultrawide: bool,

        #[arg(long, help = "Enable Reflex 2 Frame Warp (needs nvngx_latewarp.dll)")]
        frame_warp: bool,

        #[arg(long, value_name = "DEG", help = "Frame Warp reach in degrees (0.5-15, default 1.9)")]
        frame_warp_reach: Option<f32>,

        #[arg(long, help = "Keep Frame Warp active together with DLSS Frame Generation")]
        frame_warp_with_fg: bool,

        #[arg(long, help = "Enable DLSS 5 Neural Rendering when the backend is present")]
        neural_rendering: bool,
    },
    
    /// Configure NVIDIA shader cache profile
    #[command(name = "nv-profile")]
    NvProfile {
        #[arg(long, help = "Shader cache size in MB")]
        mb: Option<u32>,
    },
    
    /// Prepare shaders offline
    #[command(name = "prepare-shaders")]
    PrepareShaders {
        #[arg(help = "Game directory")]
        game_dir: PathBuf,
        
        #[arg(long, help = "Also scan files with unknown extensions (pipeline libraries)")]
        pipelines: bool,
    },
    
    /// Zip logs for bug reports
    #[command(name = "zip-logs")]
    ZipLogs {
        #[arg(long, help = "Output zip path")]
        output: Option<PathBuf>,
    },
    
    /// Show current configuration
    Config,
    
    /// Run diagnostics
    Doctor,
    
    /// Launch GUI launcher
    Launcher,
}

#[derive(Copy, Clone, ValueEnum)]
pub enum ConsolePreset {
    #[value(name = "series-s")]
    SeriesS,
    #[value(name = "series-x")]
    SeriesX,
}