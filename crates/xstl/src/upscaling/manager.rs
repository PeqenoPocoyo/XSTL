//! Upscaling Manager — Seleção unificada de tecnologia de upscaling
//!
//! Permite selecionar entre FSR 4, DLSS, XeSS, ou auto (baseado na GPU).

use serde::{Deserialize, Serialize};

/// Tecnologia de upscaling selecionada
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum UpscalingTechnology {
    Off,
    FSR4,      // AMD FidelityFX Super Resolution 4 (console)
    FSR3,      // AMD FSR 3.1
    DLSS,      // NVIDIA Deep Learning Super Sampling
    XeSS,      // Intel Xe Super Sampling
    Auto,      // Auto-select based on GPU vendor
}

/// Gerenciador de upscaling
pub struct UpscalingManager {
    pub technology: UpscalingTechnology,
    pub dlss: Option<crate::upscaling::DlssConfig>,
    pub xess: Option<crate::upscaling::XessConfig>,
    pub optiscaler: Option<crate::upscaling::OptiScalerConfig>,
}

impl UpscalingManager {
    pub fn new() -> Self {
        Self {
            technology: UpscalingTechnology::Auto,
            dlss: None,
            xess: None,
            optiscaler: None,
        }
    }
    
    /// Detecta a GPU e seleciona a melhor tecnologia
    pub fn auto_select(&mut self) {
        // TODO: Detectar GPU vendor
        // NVIDIA → DLSS (se disponível) ou FSR
        // AMD → FSR 4/3
        // Intel → XeSS
        self.technology = UpscalingTechnology::FSR4;  // Default
    }
    
    /// Retorna a tecnologia selecionada como string
    pub fn technology_name(&self) -> &str {
        match self.technology {
            UpscalingTechnology::Off => "Off",
            UpscalingTechnology::FSR4 => "FSR 4",
            UpscalingTechnology::FSR3 => "FSR 3.1",
            UpscalingTechnology::DLSS => "DLSS",
            UpscalingTechnology::XeSS => "XeSS",
            UpscalingTechnology::Auto => "Auto",
        }
    }
    
    /// Verifica se frame generation está disponível
    pub fn frame_gen_available(&self) -> bool {
        match self.technology {
            UpscalingTechnology::DLSS => {
                self.dlss.as_ref().map(|d| d.is_frame_gen_available()).unwrap_or(false)
            }
            UpscalingTechnology::XeSS => {
                self.xess.as_ref().map(|x| x.is_frame_gen_available()).unwrap_or(false)
            }
            UpscalingTechnology::FSR4 | UpscalingTechnology::FSR3 => {
                self.optiscaler.as_ref().map(|o| o.is_available()).unwrap_or(false)
            }
            _ => false,
        }
    }
}