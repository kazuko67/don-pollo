//! larp-runtime: Entry point, CLI, environment variables, game launch

#![warn(missing_docs)]

pub mod cli;
pub mod env;

pub use cli::{Cli, Commands};
pub use env::EnvVars;

use anyhow::Result;
use std::path::PathBuf;

/// Console preset emulated by Don Pollo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum SeriesPreset {
    /// Xbox Series S
    SeriesS,
    /// Xbox Series X
    SeriesX,
}

/// Main runtime context
pub struct Runtime {
    config: RuntimeConfig,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct RuntimeConfig {
    pub game_path: PathBuf,
    pub console: SeriesPreset,
    pub resolution: (u32, u32),
    pub fullscreen: bool,
    pub vsync: bool,
    pub fps_limit: Option<u32>,
    pub upscaler: String,
    pub upscaler_mode: String,
    pub frame_gen: bool,
    pub frame_gen_mode: String,
    pub reflex: bool,
    pub hdr: bool,
    pub ultrawide: bool,
    pub post_fx: PostFxConfig,
    pub language: String,
    pub data_dir: PathBuf,
    pub cache_dir: PathBuf,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct PostFxConfig {
    pub motion_blur: bool,
    pub depth_of_field: bool,
    pub vignette: bool,
    pub aim_vignette: bool,
    pub dark_edges: bool,
    pub heat_haze: bool,
}

fn local_app_data() -> PathBuf {
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}

impl Default for RuntimeConfig {
    fn default() -> Self {
        let base = local_app_data();
        Self {
            game_path: PathBuf::new(),
            console: SeriesPreset::SeriesS,
            resolution: (1920, 1080),
            fullscreen: true,
            vsync: false,
            fps_limit: None,
            upscaler: "auto".into(),
            upscaler_mode: "quality".into(),
            frame_gen: true,
            frame_gen_mode: "2x".into(),
            reflex: true,
            hdr: false,
            ultrawide: false,
            post_fx: PostFxConfig {
                motion_blur: true,
                depth_of_field: true,
                vignette: true,
                aim_vignette: true,
                dark_edges: true,
                heat_haze: true,
            },
            language: "auto".into(),
            data_dir: base.join("DonPollo/data"),
            cache_dir: base.join("DonPollo/cache"),
        }
    }
}

impl Runtime {
    pub fn new(config: RuntimeConfig) -> Result<Self> {
        Ok(Self { config })
    }

    pub async fn run(&mut self) -> Result<()> {
        tracing::info!(
            game = %self.config.game_path.display(),
            console = ?self.config.console,
            resolution = ?self.config.resolution,
            frame_generation = %self.config.frame_gen_mode,
            "Don Pollo runtime starting"
        );

        if self.config.game_path.as_os_str().is_empty() {
            anyhow::bail!("No game executable specified (use: don-pollo run <game.exe>)");
        }

        if !self.config.game_path.exists() {
            anyhow::bail!("Game executable not found: {}", self.config.game_path.display());
        }

        let mut command = std::process::Command::new(&self.config.game_path);
        if let Some(dir) = self.config.game_path.parent() {
            command.current_dir(dir);
        }

        tracing::info!("Launching game process...");
        let status = command.status()?;
        tracing::info!(?status, "Game process exited");
        Ok(())
    }

    pub fn config(&self) -> &RuntimeConfig { &self.config }
    pub fn config_mut(&mut self) -> &mut RuntimeConfig { &mut self.config }
}
