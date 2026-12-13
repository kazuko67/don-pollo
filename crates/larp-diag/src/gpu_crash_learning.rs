//! GPU Crash Learning (larp-amd style)

use anyhow::Result;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Mutex;
use serde::{Serialize, Deserialize};

/// GPU Crash data for learning
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CrashData {
    pub timestamp: String,
    pub crash_type: String,
    pub fault_address: u64,
    pub fault_module: String,
    pub shader_hash: Option<u64>,
    pub pipeline_hash: Option<u64>,
    pub vram_usage_mb: usize,
    pub driver_version: String,
}

/// GPU Crash Learner - learns from crashes to avoid them
pub struct GpuCrashLearner {
    enabled: bool,
    crash_db: Mutex<HashMap<u64, CrashData>>, // Keyed by shader/pipeline hash
    db_path: PathBuf,
}

impl GpuCrashLearner {
    pub fn new(enabled: bool) -> Self {
        let db_path = dirs::data_local_dir()
            .unwrap_or_default()
            .join("don-pollo/gpu_crashes.json");
        
        let learner = Self {
            enabled,
            crash_db: Mutex::new(HashMap::new()),
            db_path,
        };
        
        learner.load_db();
        learner
    }

    pub fn record(&self, crash: CrashData) {
        if !self.enabled { return; }
        
        let key = crash.shader_hash.or(crash.pipeline_hash).unwrap_or(0);
        if key != 0 {
            self.crash_db.lock().unwrap().insert(key, crash.clone());
            self.save_db();
        }
    }

    pub fn is_known_crash(&self, shader_hash: u64) -> bool {
        self.crash_db.lock().unwrap().contains_key(&shader_hash)
    }

    pub fn get_workaround(&self, shader_hash: u64) -> Option<String> {
        self.crash_db.lock().unwrap()
            .get(&shader_hash)
            .map(|c| format!("Avoid shader {:016x} (crash: {})", shader_hash, c.crash_type))
    }

    fn load_db(&self) {
        if self.db_path.exists() {
            if let Ok(content) = std::fs::read_to_string(&self.db_path) {
                if let Ok(db) = serde_json::from_str::<HashMap<u64, CrashData>>(&content) {
                    *self.crash_db.lock().unwrap() = db;
                }
            }
        }
    }

    fn save_db(&self) {
        if let Ok(content) = serde_json::to_string_pretty(&*self.crash_db.lock().unwrap()) {
            std::fs::write(&self.db_path, content).ok();
        }
    }
}