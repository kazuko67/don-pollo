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
        let driver_cache = if config.enable_driver_cache {
            Some(driver_cache::DriverCache::new()?)
        } else { None };
        
        let (tx, mut rx) = mpsc::channel(128);
        let enable_pro_audio = config.enable_pro_audio;
        let lead_buffer_ms = config.lead_buffer_ms;
        
        // Spawn audio thread with MMCSS Pro Audio priority. MMCSS registers a
        // task against the calling thread, so the manager must be created and
        // dropped inside the audio thread itself (HANDLE is not Send).
        std::thread::Builder::new()
            .name("larp-audio".into())
            .spawn(move || {
                let mmcss = match mmcss::MmcssManager::new(enable_pro_audio) {
                    Ok(manager) => Some(manager),
                    Err(e) => {
                        eprintln!("larp-audio: MMCSS unavailable: {e}");
                        None
                    }
                };
                if let Some(manager) = &mmcss {
                    manager.set_thread_priority();
                }

                let mut xma_decoder = match xma_decoder::XmaDecoder::new(lead_buffer_ms) {
                    Ok(decoder) => decoder,
                    Err(e) => {
                        eprintln!("larp-audio: XMA decoder init failed: {e}");
                        return;
                    }
                };
                let mut opus_decoder = match opus_decoder::OpusDecoder::new() {
                    Ok(decoder) => decoder,
                    Err(e) => {
                        eprintln!("larp-audio: Opus decoder init failed: {e}");
                        return;
                    }
                };

                // Set MXCSR FTZ+DAZ (flush denormals to zero)
                #[cfg(target_arch = "x86_64")]
                unsafe {
                    use std::arch::x86_64::{_mm_getcsr, _mm_setcsr};
                    _mm_setcsr(_mm_getcsr() | 0x8040);
                }
                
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