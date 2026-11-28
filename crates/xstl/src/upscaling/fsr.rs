//! FSR Integration — AMD FidelityFX Super Resolution
//!
//! FSR 4 nativo (placas compatíveis: RX 7000+ series)
//! FSR 3 → FSR 4 (placas mais antigas via OptiScaler)

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Caminho padrão do FSR 4 (console DLL)
pub const FSR4_CONSOLE_PATH: &str = r"D:\GTA6";

/// Configuração do FSR
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FsrConfig {
    /// Modo FSR
    pub mode: FsrMode,
    /// Qualidade
    pub quality: FsrQuality,
    /// Render scale (0.5 - 1.0)
    pub render_scale: f32,
    /// Sharpness (0.0 - 1.0)
    pub sharpness: f32,
    /// Frame Generation habilitado
    pub frame_gen_enabled: bool,
    /// FSR 4 nativo disponível (placas compatíveis)
    pub fsr4_native_available: bool,
    /// FSR 3 → FSR 4 (via OptiScaler)
    pub fsr3_to_fsr4: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FsrMode {
    /// FSR 4 nativo (RX 7000+ series, RDNA3+)
    Fsr4Native,
    /// FSR 3 → FSR 4 (placas mais antigas via OptiScaler)
    Fsr3ToFsr4,
    /// FSR 3.1 (padrão)
    Fsr31,
    /// FSR 2.2 (compatibilidade)
    Fsr22,
    Off,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FsrQuality {
    UltraPerformance,
    Performance,
    Balanced,
    Quality,
    Native,  // FSR Native (AA only)
}

impl Default for FsrConfig {
    fn default() -> Self {
        Self {
            mode: FsrMode::Fsr4Native,
            quality: FsrQuality::Quality,
            render_scale: 0.67,
            sharpness: 0.5,
            frame_gen_enabled: false,
            fsr4_native_available: false,
            fsr3_to_fsr4: false,
        }
    }
}

impl FsrConfig {
    /// Detecta se FSR 4 nativo está disponível (RX 7000+ series)
    pub fn detect_fsr4_native(&mut self) {
        // TODO: Detectar GPU via DXGI
        // RX 7000+ (RDNA3) → FSR 4 nativo
        // RX 6000 (RDNA2) → FSR 3 → FSR 4 via OptiScaler
        // RX 5000 (RDNA1) → FSR 3.1
        // Outros → FSR 2.2
        
        // Por enquanto, assumir FSR 4 nativo disponível (RX 7600 = RDNA3)
        self.fsr4_native_available = true;
        self.mode = FsrMode::Fsr4Native;
    }
    
    /// Render scale por modo de qualidade
    pub fn render_scale_for_quality(&self) -> f32 {
        match self.quality {
            FsrQuality::UltraPerformance => 0.33,
            FsrQuality::Performance => 0.50,
            FsrQuality::Balanced => 0.58,
            FsrQuality::Quality => 0.67,
            FsrQuality::Native => 1.0,
        }
    }
    
    /// Verifica se FSR 4 nativo está disponível
    pub fn is_fsr4_native(&self) -> bool {
        self.fsr4_native_available && self.mode == FsrMode::Fsr4Native
    }
    
    /// Verifica se está usando FSR 3 → FSR 4
    pub fn is_fsr3_to_fsr4(&self) -> bool {
        self.mode == FsrMode::Fsr3ToFsr4
    }
    
    /// Retorna o modo FSR como string
    pub fn mode_name(&self) -> &str {
        match self.mode {
            FsrMode::Fsr4Native => "FSR 4 (Nativo)",
            FsrMode::Fsr3ToFsr4 => "FSR 3 → FSR 4 (OptiScaler)",
            FsrMode::Fsr31 => "FSR 3.1",
            FsrMode::Fsr22 => "FSR 2.2",
            FsrMode::Off => "Off",
        }
    }
}