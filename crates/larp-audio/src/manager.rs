//! Audio Manager - coordinates all audio subsystems

use crate::{AudioConfig, AudioManager};
use crate::mmcss::MmcssManager;
use crate::xma_decoder::XmaDecoder;
use crate::opus_decoder::OpusDecoder;
use crate::buffer_pool::BufferPool;
use crate::driver_cache::DriverCache;
use anyhow::Result;
use tokio::sync::mpsc;
use std::sync::Arc;

impl AudioManager {
    pub fn new(config: &AudioConfig) -> Result<Self> {
        let mmcss = MmcssManager::new(config.enable_pro_audio)?;
        let xma_decoder = XmaDecoder::new(config.lead_buffer_ms)?;
        let opus_decoder = OpusDecoder::new()?;
        let buffer_pool = BufferPool::new(config.pool_size);
        let driver_cache = if config.enable_driver_cache {
            Some(DriverCache::new()?)
        } else { None };
        
        let (tx, mut rx) = mpsc::channel(128);
        
        // Spawn audio thread with MMCSS Pro Audio priority
        std::thread::Builder::new()
            .name("don-pollo-audio".into())
            .spawn(move || {
                // Set MMCSS Pro Audio priority
                mmcss.set_thread_priority();
                
                // Set MXCSR FTZ+DAZ for denormal flushing
                unsafe { 
                    #[cfg(target_arch = "x86_64")]
                    {
                        let mxcsr: u32;
                        std::arch::asm!("stmxcsr [{}]", in(reg) &mut mxcsr);
                        std::arch::asm!("ldmxcsr [{}]", in(reg) & (mxcsr | 0x8040)); // FTZ | DAZ
                    }
                }
                
                let rt = tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    .build()
                    .unwrap();
                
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
}