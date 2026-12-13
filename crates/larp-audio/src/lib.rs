//! larp-audio: Gimzzy v3.0.0 audio crackling fix suite
//! MMCSS "Pro Audio" + THREAD_PRIORITY_TIME_CRITICAL
//! MXCSR FTZ+DAZ denormal flushing
//! 60ms XMA decoded-ahead lead buffer
//! Pooled XMA/Opus buffers, non-blocking refill, 50ms dry-hold

#![warn(missing_docs)]

pub mod mmcss;
pub mod xma_decoder;
pub mod opus_decoder;
pub mod buffer_pool;
pub mod driver_cache;

use anyhow::Result;
use tokio::sync::mpsc;
use std::sync::Arc;
use parking_lot::Mutex;

/// Audio configuration
#[derive(Debug, Clone)]
pub struct AudioConfig {
    pub enable_pro_audio: bool,
    pub lead_buffer_ms: u32,
    pub dry_hold_ms: u32,
    pub pool_size: usize,
    pub enable_driver_cache: bool,
}

impl Default for AudioConfig {
    fn default() -> Self {
        Self {
            enable_pro_audio: true,
            lead_buffer_ms: 60,
            dry_hold_ms: 50,
            pool_size: 32,
            enable_driver_cache: true,
        }
    }
}

/// Audio manager
pub struct AudioManager {
    config: AudioConfig,
    mmcss: mmcss::MmcssManager,
    xma_decoder: xma_decoder::XmaDecoder,
    opus_decoder: opus_decoder::OpusDecoder,
    buffer_pool: buffer_pool::BufferPool,
    driver_cache: Option<driver_cache::DriverCache>,
    audio_tx: mpsc::Sender<AudioCommand>,
}

#[derive(Debug)]
pub enum AudioCommand {
    DecodeXma { data: Vec<u8>, response: tokio::sync::oneshot::Sender<Result<Vec<f32>>> },
    DecodeOpus { data: Vec<u8>, response: tokio::sync::oneshot::Sender<Result<Vec<f32>>> },
    Flush,
    Shutdown,
}

impl AudioManager {
    pub fn new(config: &AudioConfig) -> Result<Self> {
        let mmcss = mmcss::MmcssManager::new(config.enable_pro_audio)?;
        let xma_decoder = xma_decoder::XmaDecoder::new(config.lead_buffer_ms)?;
        let opus_decoder = opus_decoder::OpusDecoder::new()?;
        let buffer_pool = buffer_pool::BufferPool::new(config.pool_size);
        let driver_cache = if config.enable_driver_cache {
            Some(driver_cache::DriverCache::new()?)
        } else { None };
        
        let (tx, mut rx) = mpsc::channel(128);
        
        // Spawn audio thread with MMCSS Pro Audio priority
        std::thread::Builder::new()
            .name("larp-audio".into())
            .spawn(move || {
                mmcss.set_thread_priority();
                // Set MXCSR FTZ+DAZ
                unsafe { x86_64::registers::mxcsr::write(x86_64::registers::mxcsr::read() | 0x8040); }
                
                let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
                rt.block_on(async move {
                    while let Some(cmd) = rx.recv().await {
                        match cmd {
                            AudioCommand::DecodeXma { data, response } => {
                                let result = xma_decoder.decode(&data);
                                response.send(result).ok();
                            }
                            AudioCommand::DecodeOpus { data, response } => {
                                let result = opus_decoder.decode(&data);
                                response.send(result).ok();
                            }
                            AudioCommand::Flush => {
                                xma_decoder.flush();
                                opus_decoder.flush();
                            }
                            AudioCommand::Shutdown => break,
                        }
                    }
                });
            })?;
        
        Ok(Self {
            config: config.clone(),
            mmcss,
            xma_decoder,
            opus_decoder,
            buffer_pool,
            driver_cache,
            audio_tx: tx,
        })
    }

    pub async fn decode_xma(&self, data: Vec<u8>) -> Result<Vec<f32>> {
        let (tx, rx) = tokio::sync::oneshot::channel();
        self.audio_tx.send(AudioCommand::DecodeXma { data, response: tx }).await?;
        rx.await?
    }

    pub async fn decode_opus(&self, data: Vec<u8>) -> Result<Vec<f32>> {
        let (tx, rx) = tokio::sync::oneshot::channel();
        self.audio_tx.send(AudioCommand::DecodeOpus { data, response: tx }).await?;
        rx.await?
    }

    pub fn trim_driver_cache(&self) {
        if let Some(cache) = &self.driver_cache {
            cache.trim_working_set();
        }
    }
}

impl Drop for AudioManager {
    fn drop(&mut self) {
        self.audio_tx.blocking_send(AudioCommand::Shutdown).ok();
    }
}