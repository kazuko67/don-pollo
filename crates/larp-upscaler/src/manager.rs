//! Upscaler Manager - coordinates all upscaler backends

use crate::{Upscaler, UpscalerBackend, UpscalerQuality, UpscalerInitParams, UpscalerFrameParams, UpscalerResult, UpscalerFactory};
use crate::dlss::DlssUpscaler;
use crate::fsr::FsrUpscaler;
use crate::xess::XessUpscaler;
use crate::dittosr::DittoSrUpscaler;
use crate::mvfg::MvfgUpscaler;
use crate::streamline::StreamlineUpscaler;
use async_trait::async_trait;
use larp_core::device::Device;
use anyhow::Result;
use std::sync::Arc;
use parking_lot::RwLock;
use tracing::{info, warn};

/// Upscaler manager - handles initialization, switching, and frame submission
pub struct UpscalerManager {
    current: RwLock<Box<dyn Upscaler>>,
    backend: RwLock<UpscalerBackend>,
    quality: RwLock<UpscalerQuality>,
    output_size: RwLock<(u32, u32)>,
    device: Arc<Device>,
    available_backends: RwLock<Vec<UpscalerBackend>>,
}

impl UpscalerManager {
    pub async fn new(device: Arc<Device>, config: &UpscalerInitParams) -> Result<Self> {
        // Detect available backends
        let available = Self::detect_backends(&device).await;
        
        // Select backend
        let backend = if config.backend == UpscalerBackend::Auto {
            Self::select_best_backend(&available, &device)
        } else if available.contains(&config.backend) {
            config.backend
        } else {
            warn!("Requested backend {:?} not available, falling back", config.backend);
            Self::select_best_backend(&available, &device)
        };
        
        let mut upscaler = UpscalerFactory::create(backend);
        
        // Initialize
        upscaler.initialize(device.clone(), config.clone()).await?;
        
        info!("Upscaler initialized: {:?} (quality: {:?})", backend, config.quality);
        
        Ok(Self {
            current: RwLock::new(upscaler),
            backend: RwLock::new(backend),
            quality: RwLock::new(config.quality),
            output_size: RwLock::new(config.output_size),
            device,
            available_backends: RwLock::new(available),
        })
    }

    async fn detect_backends(device: &Device) -> Vec<UpscalerBackend> {
        let mut backends = Vec::new();
        
        // Check DLSS
        if DlssUpscaler::check_availability(device).await {
            backends.push(UpscalerBackend::DLSS);
        }
        
        // Check FSR
        if FsrUpscaler::check_availability(device).await {
            backends.push(UpscalerBackend::FSR);
        }
        
        // Check XeSS
        if XessUpscaler::check_availability(device).await {
            backends.push(UpscalerBackend::XeSS);
        }
        
        // Check DittoSR
        if DittoSrUpscaler::check_availability(device).await {
            backends.push(UpscalerBackend::DittoSR);
        }
        
        // Check MVFG
        if MvfgUpscaler::check_availability(device).await {
            backends.push(UpscalerBackend::MVFG);
        }
        
        // Check Streamline
        if StreamlineUpscaler::check_availability(device).await {
            backends.push(UpscalerBackend::Streamline);
        }
        
        backends
    }

    fn select_best_backend(available: &[UpscalerBackend], device: &Device) -> UpscalerBackend {
        // Priority order based on GPU vendor and quality
        let priority = [
            UpscalerBackend::DLSS,      // Best quality on NVIDIA
            UpscalerBackend::XeSS,      // Good on Intel, OK on others
            UpscalerBackend::FSR,       // Universal fallback
            UpscalerBackend::DittoSR,   // Open source
            UpscalerBackend::MVFG,      // Multi-vendor
            UpscalerBackend::Streamline,// NVIDIA framework
        ];
        
        for b in priority {
            if available.contains(&b) {
                return b;
            }
        }
        
        UpscalerBackend::None
    }

    pub async fn upscale(&self, cmd_list: &windows::Win32::Graphics::Direct3D12::ID3D12GraphicsCommandList7, params: UpscalerFrameParams) -> Result<UpscalerResult> {
        // `upscale` mutates backend state (frame counters, NGX/FSR contexts),
        // so it needs exclusive access to the current backend.
        self.current.write().upscale(cmd_list, params).await
    }

    pub fn set_quality(&self, quality: UpscalerQuality) {
        *self.quality.write() = quality;
        self.current.write().set_quality(quality);
    }

    pub fn quality(&self) -> UpscalerQuality {
        *self.quality.read()
    }

    pub async fn set_backend(&self, backend: UpscalerBackend) -> Result<()> {
        if !self.available_backends.read().contains(&backend) {
            return Err(anyhow::anyhow!("Backend {:?} not available", backend));
        }
        
        let config = UpscalerInitParams {
            backend,
            quality: *self.quality.read(),
            output_size: *self.output_size.read(),
            hdr: false, // Would pass from config
            dlss_path: None,
            fsr_path: None,
            xess_path: None,
            streamline_path: None,
        };
        
        let mut upscaler = UpscalerFactory::create(backend);
        upscaler.initialize(self.device.clone(), config).await?;
        
        *self.current.write() = upscaler;
        *self.backend.write() = backend;
        
        info!("Switched upscaler to {:?}", backend);
        Ok(())
    }

    pub fn current_backend(&self) -> UpscalerBackend {
        *self.backend.read()
    }

    pub fn available_backends(&self) -> Vec<UpscalerBackend> {
        self.available_backends.read().clone()
    }

    pub fn output_size(&self) -> (u32, u32) {
        *self.output_size.read()
    }

    pub fn set_output_size(&self, size: (u32, u32)) {
        *self.output_size.write() = size;
        // Reinitialize would be needed for actual resize
    }

    pub fn shutdown(&self) -> Result<()> {
        self.current.write().shutdown()
    }
}