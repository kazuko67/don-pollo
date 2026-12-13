//! Frame Generation Manager - coordinates all FG backends

use crate::{FrameGenerator, FrameGenBackend, FrameGenMode, FrameGenInitParams, FrameGenFrameParams, FrameGenResult, FrameGenFactory, select_best_backend};
use crate::dlss_fg::DlssFrameGen;
use crate::fsr_fg::FsrFrameGen;
use crate::xess_fg::XessFrameGen;
use crate::mvfg::MvfgFrameGen;
use crate::streamline_fg::StreamlineFrameGen;
use async_trait::async_trait;
use larp_core::device::Device;
use anyhow::Result;
use std::sync::Arc;
use parking_lot::RwLock;
use tracing::{info, warn};

/// Frame Generation manager
pub struct FrameGenManager {
    current: RwLock<Box<dyn FrameGenerator>>,
    backend: RwLock<FrameGenBackend>,
    mode: RwLock<FrameGenMode>,
    output_size: RwLock<(u32, u32)>,
    device: Arc<Device>,
    available_backends: RwLock<Vec<FrameGenBackend>>,
}

impl FrameGenManager {
    pub async fn new(device: Arc<Device>, config: &FrameGenInitParams) -> Result<Self> {
        // Detect available backends
        let available = Self::detect_backends(&device).await;
        
        // Select backend
        let backend = if config.backend == FrameGenBackend::Auto {
            select_best_backend(&device)
        } else if available.contains(&config.backend) {
            config.backend
        } else {
            warn!("Requested FG backend {:?} not available, falling back", config.backend);
            select_best_backend(&device)
        };
        
        let mut fg = FrameGenFactory::create(backend);
        fg.initialize(device.clone(), config.clone()).await?;
        
        info!("Frame Gen initialized: {:?} (mode: {:?})", backend, config.mode);
        
        Ok(Self {
            current: RwLock::new(fg),
            backend: RwLock::new(backend),
            mode: RwLock::new(config.mode),
            output_size: RwLock::new(config.output_size),
            device,
            available_backends: RwLock::new(available),
        })
    }

    async fn detect_backends(device: &Device) -> Vec<FrameGenBackend> {
        let mut backends = Vec::new();
        
        if DlssFrameGen::check_availability(device).await {
            backends.push(FrameGenBackend::DLSS_FG);
        }
        
        if FsrFrameGen::check_availability(device).await {
            backends.push(FrameGenBackend::FSR_FG);
        }
        
        if XessFrameGen::check_availability(device).await {
            backends.push(FrameGenBackend::XeSS_FG);
        }
        
        if MvfgFrameGen::check_availability(device).await {
            backends.push(FrameGenBackend::MVFG);
        }
        
        if StreamlineFrameGen::check_availability(device).await {
            backends.push(FrameGenBackend::Streamline_FG);
        }
        
        backends
    }

    pub async fn generate(&self, cmd_list: &dyn d3d12::CommandList, params: FrameGenFrameParams) -> Result<FrameGenResult> {
        self.current.read().generate(cmd_list, params).await
    }

    pub fn set_mode(&self, mode: FrameGenMode) {
        *self.mode.write() = mode;
        self.current.read().set_mode(mode);
    }

    pub fn mode(&self) -> FrameGenMode {
        *self.mode.read()
    }

    pub fn set_backend(&self, backend: FrameGenBackend) -> Result<()> {
        if !self.available_backends.read().contains(&backend) {
            return Err(anyhow::anyhow!("FG Backend {:?} not available", backend));
        }
        
        let config = FrameGenInitParams {
            backend,
            mode: *self.mode.read(),
            output_size: *self.output_size.read(),
            hdr: false,
            reflex: false,
            mfg_unlocker_path: None,
            fsr_path: None,
            xess_path: None,
            streamline_path: None,
        };
        
        let mut fg = FrameGenFactory::create(backend);
        fg.initialize(self.device.clone(), config).await?;
        
        *self.current.write() = fg;
        *self.backend.write() = backend;
        
        info!("Switched Frame Gen to {:?}", backend);
        Ok(())
    }

    pub fn current_backend(&self) -> FrameGenBackend {
        *self.backend.read()
    }

    pub fn available_backends(&self) -> Vec<FrameGenBackend> {
        self.available_backends.read().clone()
    }

    pub fn output_size(&self) -> (u32, u32) {
        *self.output_size.read()
    }

    pub fn shutdown(&self) -> Result<()> {
        self.current.read().shutdown()
    }
}