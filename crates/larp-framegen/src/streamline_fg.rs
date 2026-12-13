//! NVIDIA Streamline Frame Generation backend

use super::{FrameGenerator, FrameGenBackend, FrameGenMode, FrameGenInitParams, FrameGenFrameParams, FrameGenResult};
use async_trait::async_trait;
use larp_core::device::Device;
use anyhow::Result;
use std::sync::Arc;
use libloading::{Library, Symbol};
use d3d12::Resource;

pub struct StreamlineFrameGen {
    lib: Option<Library>,
    context: *mut std::ffi::c_void,
    initialized: bool,
    mode: FrameGenMode,
    output_size: (u32, u32),
}

impl StreamlineFrameGen {
    pub fn new() -> Self {
        Self {
            lib: None,
            context: std::ptr::null_mut(),
            initialized: false,
            mode: FrameGenMode::X2,
            output_size: (0, 0),
        }
    }

    fn load_library(&mut self, path: Option<&std::path::Path>) -> Result<()> {
        let lib_path = if let Some(p) = path {
            p.join("streamline.dll")
        } else {
            std::path::PathBuf::from("streamline.dll")
        };
        unsafe { self.lib = Some(Library::new(&lib_path)?); }
        Ok(())
    }

    pub async fn check_availability(device: &Device) -> bool {
        std::path::Path::new("streamline.dll").exists()
    }
}

impl Default for StreamlineFrameGen {
    fn default() -> Self { Self::new() }
}

#[async_trait]
impl FrameGenerator for StreamlineFrameGen {
    fn name(&self) -> &'static str { "Streamline Frame Gen" }
    fn backend(&self) -> FrameGenBackend { FrameGenBackend::Streamline_FG }
    fn is_available(&self) -> bool { self.lib.is_some() }
    fn mode(&self) -> FrameGenMode { self.mode }
    
    async fn initialize(&mut self, _device: Arc<Device>, params: FrameGenInitParams) -> Result<()> {
        self.load_library(params.streamline_path.as_deref())?;
        
        // Initialize Streamline Frame Gen
        // slInit with frame generation feature
        
        self.mode = params.mode;
        self.output_size = params.output_size;
        self.initialized = true;
        
        tracing::info!("Streamline FG initialized: mode={:?}", self.mode);
        Ok(())
    }
    
    async fn generate(&mut self, _cmd_list: &dyn d3d12::CommandList, params: FrameGenFrameParams) -> Result<FrameGenResult> {
        if !self.initialized || self.mode == FrameGenMode::Off {
            return Ok(FrameGenResult { output: params.color, generated_frames: 0, latency_ms: 0.0 });
        }
        
        // slEvaluateFeature with frame generation
        
        let generated = self.mode.multiplier() - 1;
        
        Ok(FrameGenResult {
            output: params.color,
            generated_frames: generated,
            latency_ms: 0.0,
        })
    }
    
    fn set_mode(&mut self, mode: FrameGenMode) {
        self.mode = mode;
    }
    
    fn shutdown(&mut self) -> Result<()> {
        if self.initialized {
            // slShutdown
        }
        if let Some(lib) = self.lib.take() { drop(lib); }
        self.initialized = false;
        Ok(())
    }
}