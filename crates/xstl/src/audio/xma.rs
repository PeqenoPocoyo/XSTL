//! XMA Decoder — XMA1/XMA2 (Xbox audio codec)

use serde::{Deserialize, Serialize};

/// Decoder de XMA
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct XmaDecoder {
    /// Habilitado
    pub enabled: bool,
    /// Usar decoder de hardware (se disponível)
    pub hardware_decode: bool,
    /// Sample rate de saída
    pub output_sample_rate: u32,
}

impl Default for XmaDecoder {
    fn default() -> Self {
        Self {
            enabled: true,
            hardware_decode: false,  // Software decode por padrão
            output_sample_rate: 48000,
        }
    }
}