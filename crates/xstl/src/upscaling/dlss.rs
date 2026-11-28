//! DLSS Integration — NVIDIA Deep Learning Super Sampling
//!
//! Integração nativa do DLSS via Streamline SDK (sl.dlss.dll, sl.dlss_g.dll).
//! O Streamline é o SDK oficial da NVIDIA para DLSS/DLSS-G.
//!
//! DLLs necessárias (em C:\Users\drici\Documents\DLSS 5\streamline\streamline\):
//! - sl.common.dll, sl.interposer.dll
//! - sl.dlss.dll, sl.dlss_g.dll, sl.dlss_nr.dll
//! - nvngx_dlss.dll, nvngx_dlssg.dll, nvngx_dlssnr.dll

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Caminho padrão do Streamline/DLSS
pub const DLSS_DEFAULT_PATH: &str = r"C:\Users\drici\Documents\DLSS 5\streamline\streamline";

/// Configuração do DLSS
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DlssConfig {
    /// Caminho para a pasta do Streamline/DLSS
    pub dlss_path: PathBuf,
    /// DLSS habilitado
    pub enabled: bool,
    /// Modo de qualidade (Quality, Balanced, Performance, UltraPerformance)
    pub quality_mode: DlssQuality,
    /// Render scale (0.5 - 1.0)
    pub render_scale: f32,
    /// Sharpness (0.0 - 1.0)
    pub sharpness: f32,
    /// DLSS Frame Generation habilitado
    pub frame_gen_enabled: bool,
    /// DLSS Ray Reconstruction habilitado
    pub ray_reconstruction: bool,
    /// Reflex (latência reduzida)
    pub reflex_enabled: bool,
    /// Reflex boost
    pub reflex_boost: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DlssQuality {
    UltraPerformance,
    Performance,
    Balanced,
    Quality,
    DLAA,  // Deep Learning Anti-Aliasing (native res)
}

impl Default for DlssConfig {
    fn default() -> Self {
        Self {
            dlss_path: PathBuf::from(DLSS_DEFAULT_PATH),
            enabled: false,
            quality_mode: DlssQuality::Quality,
            render_scale: 0.67,
            sharpness: 0.5,
            frame_gen_enabled: false,
            ray_reconstruction: false,
            reflex_enabled: false,
            reflex_boost: false,
        }
    }
}

impl DlssConfig {
    /// Verifica se o DLSS está disponível
    pub fn is_available(&self) -> bool {
        self.dlss_path.join("sl.dlss.dll").exists()
            && self.dlss_path.join("nvngx_dlss.dll").exists()
    }

    /// Verifica se o DLSS Frame Generation está disponível
    pub fn is_frame_gen_available(&self) -> bool {
        self.dlss_path.join("sl.dlss_g.dll").exists()
            && self.dlss_path.join("nvngx_dlssg.dll").exists()
    }

    /// Verifica se o DLSS Ray Reconstruction está disponível
    pub fn is_ray_reconstruction_available(&self) -> bool {
        self.dlss_path.join("nvngx_dlssnr.dll").exists()
    }

    /// Render scale por modo de qualidade
    pub fn render_scale_for_quality(&self) -> f32 {
        match self.quality_mode {
            DlssQuality::UltraPerformance => 0.33,
            DlssQuality::Performance => 0.50,
            DlssQuality::Balanced => 0.58,
            DlssQuality::Quality => 0.67,
            DlssQuality::DLAA => 1.0,
        }
    }

    /// Lista DLLs necessárias para DLSS
    pub fn required_dlls(&self) -> Vec<String> {
        let mut dlls = vec![
            "sl.common.dll".to_string(),
            "sl.interposer.dll".to_string(),
            "sl.dlss.dll".to_string(),
            "nvngx_dlss.dll".to_string(),
        ];
        if self.frame_gen_enabled {
            dlls.push("sl.dlss_g.dll".to_string());
            dlls.push("nvngx_dlssg.dll".to_string());
        }
        if self.ray_reconstruction {
            dlls.push("sl.dlss_nr.dll".to_string());
            dlls.push("nvngx_dlssnr.dll".to_string());
        }
        if self.reflex_enabled {
            dlls.push("sl.reflex.dll".to_string());
            dlls.push("sl.pcl.dll".to_string());
        }
        dlls
    }
}