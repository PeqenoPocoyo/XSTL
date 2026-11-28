//! Opus Decoder — Opus (0x704F) via MSOpusDecoder.dll

use serde::{Deserialize, Serialize};

/// Decoder de Opus
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpusDecoder {
    /// Habilitado
    pub enabled: bool,
    /// Sample rate de saída
    pub output_sample_rate: u32,
    /// Canais de saída
    pub output_channels: u32,
}

impl Default for OpusDecoder {
    fn default() -> Self {
        Self {
            enabled: true,
            output_sample_rate: 48000,
            output_channels: 2,
        }
    }
}