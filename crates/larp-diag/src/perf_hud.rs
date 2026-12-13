//! Performance HUD (F9)

use std::sync::atomic::{AtomicU64, AtomicU32, Ordering};
use std::time::Instant;
use std::collections::VecDeque;

/// Performance HUD data
pub struct PerfHud {
    enabled: bool,
    frame_times: VecDeque<f32>,
    frame_count: AtomicU64,
    hitch_count: AtomicU32,
    last_frame: std::sync::Mutex<Option<Instant>>,
}

impl PerfHud {
    pub fn new(enabled: bool) -> Self {
        Self {
            enabled,
            frame_times: VecDeque::with_capacity(200),
            frame_count: AtomicU64::new(0),
            hitch_count: AtomicU32::new(0),
            last_frame: std::sync::Mutex::new(None),
        }
    }

    pub fn record_frame_time(&self, frame_time_ms: f32) {
        if !self.enabled { return; }
        
        self.frame_count.fetch_add(1, Ordering::Relaxed);
        self.frame_times.push_back(frame_time_ms);
        if self.frame_times.len() > 200 {
            self.frame_times.pop_front();
        }
        
        if frame_time_ms > 33.33 { // >30fps threshold
            self.hitch_count.fetch_add(1, Ordering::Relaxed);
        }
    }

    pub fn get_stats(&self) -> PerfStats {
        if self.frame_times.is_empty() {
            return PerfStats::default();
        }
        
        let times: Vec<f32> = self.frame_times.iter().cloned().collect();
        let avg = times.iter().sum::<f32>() / times.len() as f32;
        let min = times.iter().fold(f32::INFINITY, |a, &b| a.min(b));
        let max = times.iter().fold(f32::NEG_INFINITY, |a, &b| a.max(b));
        
        PerfStats {
            current_fps: 1000.0 / avg,
            avg_frame_ms: avg,
            min_frame_ms: min,
            max_frame_ms: max,
            frame_count: self.frame_count.load(Ordering::Relaxed),
            hitch_count: self.hitch_count.load(Ordering::Relaxed),
        }
    }
}

#[derive(Debug, Default, Clone)]
pub struct PerfStats {
    pub current_fps: f32,
    pub avg_frame_ms: f32,
    pub min_frame_ms: f32,
    pub max_frame_ms: f32,
    pub frame_count: u64,
    pub hitch_count: u32,
}