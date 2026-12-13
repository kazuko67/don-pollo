//! Hitch Detection

use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use std::time::Instant;

/// Hitch detector for frame time analysis
pub struct HitchDetector {
    threshold_ms: u32,
    frame_count: AtomicU64,
    hitch_count: AtomicU32,
    last_frame_time: std::sync::Mutex<Option<Instant>>,
}

impl HitchDetector {
    pub fn new(threshold_ms: u32) -> Self {
        Self {
            threshold_ms,
            frame_count: AtomicU64::new(0),
            hitch_count: AtomicU32::new(0),
            last_frame_time: std::sync::Mutex::new(None),
        }
    }

    pub fn record(&self, frame_time_ms: f32) {
        self.frame_count.fetch_add(1, Ordering::Relaxed);
        
        if frame_time_ms >= self.threshold_ms as f32 {
            self.hitch_count.fetch_add(1, Ordering::Relaxed);
            tracing::warn!("Hitch detected: {:.2}ms (threshold: {}ms)", frame_time_ms, self.threshold_ms);
        }
    }

    pub fn get_hitch_count(&self) -> u32 {
        self.hitch_count.load(Ordering::Relaxed)
    }

    pub fn get_frame_count(&self) -> u64 {
        self.frame_count.load(Ordering::Relaxed)
    }

    pub fn get_hitch_rate(&self) -> f32 {
        let frames = self.frame_count.load(Ordering::Relaxed) as f32;
        if frames > 0.0 {
            self.hitch_count.load(Ordering::Relaxed) as f32 / frames * 100.0
        } else {
            0.0
        }
    }
}