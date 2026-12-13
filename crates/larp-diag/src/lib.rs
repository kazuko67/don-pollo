//! larp-diag: Diagnostics and debugging
//! zip-logs, hitch detection, GPU crash learning, shader prewarm, performance HUD

#![warn(missing_docs)]

pub mod zip_logs;
pub mod hitch_detector;
pub mod gpu_crash_learning;
pub mod shader_prewarm;
pub mod perf_hud;

use anyhow::Result;
use std::path::PathBuf;
use parking_lot::RwLock;
use std::sync::Arc;
use chrono::DateTime;

/// Diagnostics configuration
#[derive(Debug, Clone)]
pub struct DiagConfig {
    pub log_dir: PathBuf,
    pub cache_dir: PathBuf,
    pub hitch_threshold_ms: u32,
    pub enable_gpu_crash_learning: bool,
    pub enable_perf_hud: bool,
    pub thin_priority: bool,
    pub bg_ecores: bool,
    pub lazy_pipelines: bool,
    pub keep_graphics_pipelines: String,
}

impl Default for DiagConfig {
    fn default() -> Self {
        Self {
            log_dir: dirs::data_local_dir().unwrap_or_default().join("larp/logs"),
            cache_dir: dirs::cache_dir().unwrap_or_default().join("larp"),
            hitch_threshold_ms: 65,
            enable_gpu_crash_learning: true,
            enable_perf_hud: false,
            thin_priority: false,
            bg_ecores: true,
            lazy_pipelines: false,
            keep_graphics_pipelines: "base".into(),
        }
    }
}

/// Diagnostics manager
pub struct DiagnosticsManager {
    config: RwLock<DiagConfig>,
    hitch_detector: hitch_detector::HitchDetector,
    gpu_crash_learner: gpu_crash_learning::GpuCrashLearner,
    shader_prewarmer: shader_prewarm::ShaderPrewarmer,
    perf_hud: perf_hud::PerfHud,
}

impl DiagnosticsManager {
    pub fn new(config: &DiagConfig) -> Result<Self> {
        Ok(Self {
            config: RwLock::new(config.clone()),
            hitch_detector: hitch_detector::HitchDetector::new(config.hitch_threshold_ms),
            gpu_crash_learner: gpu_crash_learning::GpuCrashLearner::new(config.enable_gpu_crash_learning),
            shader_prewarmer: shader_prewarm::ShaderPrewarmer::new(),
            perf_hud: perf_hud::PerfHud::new(config.enable_perf_hud),
        })
    }

    pub fn zip_logs(&self, output: Option<PathBuf>) -> Result<PathBuf> {
        zip_logs::create_zip_logs(&self.config.read().log_dir, output)
    }

    pub fn record_frame_time(&self, frame_time_ms: f32) {
        self.hitch_detector.record(frame_time_ms);
        self.perf_hud.record_frame_time(frame_time_ms);
    }

    pub fn record_gpu_crash(&self, crash_data: gpu_crash_learning::CrashData) {
        self.gpu_crash_learner.record(crash_data);
    }

    pub async fn prepare_shaders(&self, game_path: &PathBuf, pipelines: bool) -> Result<()> {
        self.shader_prewarmer.prewarm(game_path, pipelines).await
    }
}