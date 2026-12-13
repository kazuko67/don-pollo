//! Frame Pacing for FSR FG (larp-amd style)

use std::time::{Instant, Duration};
use std::collections::VecDeque;

/// Frame pacing algorithm for FSR Frame Generation
/// Prevents flicker and stutter by monitoring frame times
pub struct FramePacing {
    frame_times: VecDeque<Instant>,
    target_frame_time: Duration,
    last_frame_time: Option<Instant>,
    variance_history: VecDeque<f32>,
    flicker_detected: bool,
    stutter_detected: bool,
    pacing_mode: PacingMode,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PacingMode {
    Auto,
    Fixed,
    Adaptive,
    Off,
}

impl FramePacing {
    pub fn new(target_fps: f32) -> Self {
        Self {
            frame_times: VecDeque::with_capacity(120),
            target_frame_time: Duration::from_secs_f32(1.0 / target_fps),
            last_frame_time: None,
            variance_history: VecDeque::with_capacity(60),
            flicker_detected: false,
            stutter_detected: false,
            pacing_mode: PacingMode::Auto,
        }
    }

    pub fn set_mode(&mut self, mode: PacingMode) {
        self.pacing_mode = mode;
    }

    pub fn set_target_fps(&mut self, fps: f32) {
        self.target_frame_time = Duration::from_secs_f32(1.0 / fps);
    }

    /// Record frame presentation time
    pub fn record_frame(&mut self) {
        let now = Instant::now();
        
        if let Some(last) = self.last_frame_time {
            let frame_time = now.duration_since(last);
            self.frame_times.push_back(now);
            if self.frame_times.len() > 120 {
                self.frame_times.pop_front();
            }
            
            // Calculate variance
            let frame_ms = frame_time.as_secs_f32() * 1000.0;
            let target_ms = self.target_frame_time.as_secs_f32() * 1000.0;
            let variance = (frame_ms - target_ms).abs() / target_ms;
            
            self.variance_history.push_back(variance);
            if self.variance_history.len() > 60 {
                self.variance_history.pop_front();
            }
            
            // Detect flicker (alternating high/low frame times)
            if self.variance_history.len() >= 4 {
                let recent: Vec<f32> = self.variance_history.iter().rev().take(4).cloned().collect();
                if recent[0] > 0.3 && recent[1] < 0.1 && recent[2] > 0.3 && recent[3] < 0.1 {
                    self.flicker_detected = true;
                } else {
                    self.flicker_detected = false;
                }
            }
            
            // Detect stutter (consistently high frame times)
            let avg_variance: f32 = self.variance_history.iter().sum::<f32>() / self.variance_history.len() as f32;
            if avg_variance > 0.25 {
                self.stutter_detected = true;
            } else {
                self.stutter_detected = false;
            }
        }
        
        self.last_frame_time = Some(now);
    }

    /// Get recommended wait time before presenting next frame
    pub fn get_wait_time(&self) -> Duration {
        match self.pacing_mode {
            PacingMode::Off => Duration::ZERO,
            PacingMode::Fixed => self.target_frame_time,
            PacingMode::Adaptive => {
                if self.flicker_detected {
                    // Slightly longer wait to stabilize
                    self.target_frame_time + Duration::from_millis(1)
                } else if self.stutter_detected {
                    // Shorter wait to catch up
                    self.target_frame_time.saturating_sub(Duration::from_millis(1))
                } else {
                    self.target_frame_time
                }
            }
            PacingMode::Auto => {
                // Auto-detect based on variance
                let avg_variance: f32 = if self.variance_history.is_empty() {
                    0.0
                } else {
                    self.variance_history.iter().sum::<f32>() / self.variance_history.len() as f32
                };
                
                if avg_variance > 0.3 {
                    self.target_frame_time + Duration::from_millis(2)
                } else if avg_variance > 0.15 {
                    self.target_frame_time + Duration::from_millis(1)
                } else {
                    self.target_frame_time
                }
            }
        }
    }

    pub fn is_flicker_detected(&self) -> bool { self.flicker_detected }
    pub fn is_stutter_detected(&self) -> bool { self.stutter_detected }
    pub fn avg_variance(&self) -> f32 {
        if self.variance_history.is_empty() { 0.0 }
        else { self.variance_history.iter().sum::<f32>() / self.variance_history.len() as f32 }
    }
}