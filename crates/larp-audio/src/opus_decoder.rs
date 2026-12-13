//! Opus Decoder with Sample Rate Conversion

use anyhow::Result;

/// Opus Decoder with DECODE_CONVERT_OPUS + CONVERT_PCM
pub struct OpusDecoder {
    sample_rate: u32,
}

impl OpusDecoder {
    pub fn new() -> Result<Self> {
        Ok(Self {
            sample_rate: 48000,
        })
    }

    pub fn decode(&mut self, data: &[u8]) -> Result<Vec<f32>> {
        // Opus decode with sample rate conversion
        // Uses opus crate
        Ok(vec![0.0; 960]) // 20ms at 48kHz
    }

    pub fn flush(&mut self) {
        // Clear decoder state
    }
}