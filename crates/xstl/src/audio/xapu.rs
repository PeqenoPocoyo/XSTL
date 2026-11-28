//! Xapu — Xbox Audio Processing Unit

use serde::{Deserialize, Serialize};

/// Xapu Engine (Xbox Audio Processing Unit)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct XapuEngine {
    /// Habilitado
    pub enabled: bool,
    /// Número de canais
    pub channels: u32,
    /// Sample rate
    pub sample_rate: u32,
    /// Bits por sample
    pub bits_per_sample: u32,
    /// Buffer size (bytes)
    pub buffer_size: u32,
}

impl Default for XapuEngine {
    fn default() -> Self {
        Self {
            enabled: true,
            channels: 2,
            sample_rate: 48000,
            bits_per_sample: 16,
            buffer_size: 4096,
        }
    }
}