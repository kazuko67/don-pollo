//! Diagnostics Manager

use crate::{DiagConfig, DiagnosticsManager};
use crate::zip_logs::create_zip_logs;
use crate::hitch_detector::HitchDetector;
use crate::gpu_crash_learning::GpuCrashLearner;
use crate::shader_prewarm::ShaderPrewarmer;
use crate::perf_hud::PerfHud;
use anyhow::Result;
use std::path::PathBuf;
use parking_lot::RwLock;

impl DiagnosticsManager {
    pub fn new(config: &DiagConfig) -> Result<Self> {
        Ok(Self {
            config: RwLock::new(config.clone()),
            hitch_detector: HitchDetector::new(config.hitch_threshold_ms),
            gpu_crash_learner: GpuCrashLearner::new(config.enable_gpu_crash_learning),
            shader_prewarmer: ShaderPrewarmer::new(),
            perf_hud: PerfHud::new(config.enable_perf_hud),
        })
    }

    pub fn zip_logs(&self, output: Option<PathBuf>) -> Result<PathBuf> {
        create_zip_logs(&self.config.read().log_dir, output)
    }

    pub fn record_frame_time(&self, frame_time_ms: f32) {
        self.hitch_detector.record(frame_time_ms);
        self.perf_hud.record_frame_time(frame_time_ms);
    }

    pub fn record_gpu_crash(&self, crash_data: crate::gpu_crash_learning::CrashData) {
        self.gpu_crash_learner.record(crash_data);
    }

    pub async fn prepare_shaders(&self, game_path: &PathBuf, pipelines: bool) -> Result<()> {
        self.shader_prewarmer.prewarm(game_path, pipelines).await
    }
}