//! XAudio Engine — XAudio2.9 (PCM/float voices)

use serde::{Deserialize, Serialize};

/// Engine de áudio XAudio2
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct XAudioEngine {
    /// Habilitado
    pub enabled: bool,
    /// Sample rate (48000 Hz padrão)
    pub sample_rate: u32,
    /// Canais (2 = stereo)
    pub channels: u32,
    /// Bits por sample (16 ou 32 float)
    pub bits_per_sample: u32,
    /// Número de voices simultâneas
    pub max_voices: u32,
    /// Spatial audio (HRTF)
    pub spatial_audio: bool,
    /// Volume master (0.0 - 1.0)
    pub master_volume: f32,
}

impl Default for XAudioEngine {
    fn default() -> Self {
        Self {
            enabled: true,
            sample_rate: 48000,
            channels: 2,
            bits_per_sample: 32,  // float
            max_voices: 256,
            spatial_audio: true,
            master_volume: 1.0,
        }
    }
}

impl XAudioEngine {
    /// Verifica se XAudio2 está disponível
    pub fn is_available(&self) -> bool {
        // TODO: Verificar via XAudio2Create
        true
    }
}