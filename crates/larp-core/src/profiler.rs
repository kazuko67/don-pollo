//! Profiler - GPU/CPU timing, hitch detection (VODKA style)

use anyhow::Result;
use std::sync::{Arc, Mutex};
use std::collections::VecDeque;
use std::time::{Instant, Duration};
use parking_lot::RwLock;
use tracing::debug;

/// Profiler for frame timing analysis
pub struct Profiler {
    frame_times: RwLock<VecDeque<FrameTime>>,
    gpu_timestamps: RwLock<VecDeque<GpuTimestamp>>,
    cpu_markers: Mutex<Vec<CpuMarker>>,
    gpu_markers: Mutex<Vec<GpuMarker>>,
    max_samples: usize,
    hitch_threshold_ms: f32,
}

#[derive(Debug, Clone)]
pub struct FrameTime {
    pub frame_index: u64,
    pub cpu_time_ms: f32,
    pub gpu_time_ms: f32,
    pub present_time_ms: f32,
    pub timestamp: Instant,
}

#[derive(Debug, Clone)]
pub struct GpuTimestamp {
    pub frame_index: u64,
    pub name: String,
    pub start: u64,
    pub end: u64,
    pub frequency: u64,
}

#[derive(Debug, Clone)]
pub struct CpuMarker {
    pub name: String,
    pub start: Instant,
    pub end: Option<Instant>,
    pub thread_id: std::thread::ThreadId,
}

#[derive(Debug, Clone)]
pub struct GpuMarker {
    pub name: String,
    pub query_index: u32,
    pub frame_index: u64,
}

impl Profiler {
    pub fn new() -> Self {
        Self {
            frame_times: RwLock::new(VecDeque::with_capacity(1000)),
            gpu_timestamps: RwLock::new(VecDeque::with_capacity(1000)),
            cpu_markers: Mutex::new(Vec::new()),
            gpu_markers: Mutex::new(Vec::new()),
            max_samples: 1000,
            hitch_threshold_ms: 16.67 * 2.0, // 2x frame time at 60fps
        }
    }

    pub fn begin_frame(&self, frame_index: u64) -> FrameScope {
        FrameScope {
            profiler: self,
            frame_index,
            start: Instant::now(),
        }
    }

    pub fn end_frame(&self, scope: FrameScope) {
        let elapsed = scope.start.elapsed();
        let frame_time = FrameTime {
            frame_index: scope.frame_index,
            cpu_time_ms: elapsed.as_secs_f32() * 1000.0,
            gpu_time_ms: 0.0, // Filled by GPU timestamps
            present_time_ms: 0.0,
            timestamp: Instant::now(),
        };
        
        let mut times = self.frame_times.write();
        times.push_back(frame_time);
        if times.len() > self.max_samples {
            times.pop_front();
        }
    }

    pub fn record_gpu_timestamp(&self, frame_index: u64, name: &str, start: u64, end: u64, frequency: u64) {
        let mut timestamps = self.gpu_timestamps.write();
        timestamps.push_back(GpuTimestamp {
            frame_index,
            name: name.to_string(),
            start,
            end,
            frequency,
        });
        if timestamps.len() > self.max_samples {
            timestamps.pop_front();
        }
    }

    pub fn begin_cpu_marker(&self, name: &str) {
        self.cpu_markers.lock().unwrap().push(CpuMarker {
            name: name.to_string(),
            start: Instant::now(),
            end: None,
            thread_id: std::thread::current().id(),
        });
    }

    pub fn end_cpu_marker(&self, name: &str) {
        let mut markers = self.cpu_markers.lock().unwrap();
        if let Some(marker) = markers.iter_mut().rev().find(|m| m.name == name) {
            marker.end = Some(Instant::now());
        }
    }

    pub fn get_frame_stats(&self, last_n: usize) -> FrameStats {
        let times = self.frame_times.read();
        let recent: Vec<_> = times.iter().rev().take(last_n).collect();
        
        if recent.is_empty() {
            return FrameStats::default();
        }
        
        let cpu_times: Vec<f32> = recent.iter().map(|f| f.cpu_time_ms).collect();
        let gpu_times: Vec<f32> = recent.iter().map(|f| f.gpu_time_ms).collect();
        
        FrameStats {
            frame_count: recent.len(),
            avg_cpu_ms: cpu_times.iter().sum::<f32>() / cpu_times.len() as f32,
            avg_gpu_ms: gpu_times.iter().sum::<f32>() / gpu_times.len() as f32,
            min_cpu_ms: cpu_times.iter().fold(f32::INFINITY, |a, &b| a.min(b)),
            max_cpu_ms: cpu_times.iter().fold(f32::NEG_INFINITY, |a, &b| a.max(b)),
            min_gpu_ms: gpu_times.iter().fold(f32::INFINITY, |a, &b| a.min(b)),
            max_gpu_ms: gpu_times.iter().fold(f32::NEG_INFINITY, |a, &b| a.max(b)),
            hitch_count: cpu_times.iter().filter(|&&t| t > self.hitch_threshold_ms).count(),
            p99_cpu_ms: percentile(&cpu_times, 99.0),
            p99_gpu_ms: percentile(&gpu_times, 99.0),
        }
    }

    pub fn get_hitches(&self, threshold_ms: f32) -> Vec<FrameTime> {
        let times = self.frame_times.read();
        times.iter()
            .filter(|f| f.cpu_time_ms > threshold_ms || f.gpu_time_ms > threshold_ms)
            .cloned()
            .collect()
    }
}

pub struct FrameScope<'a> {
    profiler: &'a Profiler,
    frame_index: u64,
    start: Instant,
}

impl<'a> Drop for FrameScope<'a> {
    fn drop(&mut self) {
        self.profiler.end_frame(FrameScope {
            profiler: self.profiler,
            frame_index: self.frame_index,
            start: self.start,
        });
    }
}

#[derive(Debug, Default, Clone)]
pub struct FrameStats {
    pub frame_count: usize,
    pub avg_cpu_ms: f32,
    pub avg_gpu_ms: f32,
    pub min_cpu_ms: f32,
    pub max_cpu_ms: f32,
    pub min_gpu_ms: f32,
    pub max_gpu_ms: f32,
    pub hitch_count: usize,
    pub p99_cpu_ms: f32,
    pub p99_gpu_ms: f32,
}

fn percentile(sorted: &[f32], p: f32) -> f32 {
    if sorted.is_empty() { return 0.0; }
    let mut data = sorted.to_vec();
    data.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let idx = ((data.len() as f32 - 1.0) * p / 100.0).round() as usize;
    data[idx.min(data.len() - 1)]
}
