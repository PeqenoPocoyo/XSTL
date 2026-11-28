//! Anti-Lag / Reflex — Redução de latência
//!
//! Anti-Lag 2 (AMD) — placas compatíveis (RDNA2+)
//! Reflex (NVIDIA) — disponível para todos
//! Reflex Boost — NVIDIA

use serde::{Deserialize, Serialize};

/// Configuração de Anti-Lag/Reflex
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AntiLagConfig {
    /// Anti-Lag 2 (AMD) habilitado
    pub antilag2_enabled: bool,
    /// Anti-Lag 2 disponível (placa compatível)
    pub antilag2_available: bool,
    /// Reflex (NVIDIA) habilitado
    pub reflex_enabled: bool,
    /// Reflex disponível (todos)
    pub reflex_available: bool,
    /// Reflex Boost habilitado
    pub reflex_boost: bool,
    /// Reflex Boost disponível
    pub reflex_boost_available: bool,
    /// Modo de latência
    pub latency_mode: LatencyMode,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LatencyMode {
    Off,
    On,        // Latência reduzida
    Boost,     // Latência reduzida + boost (maior FPS)
}

impl Default for AntiLagConfig {
    fn default() -> Self {
        Self {
            antilag2_enabled: false,
            antilag2_available: false,
            reflex_enabled: false,
            reflex_available: true,  // Disponível para todos
            reflex_boost: false,
            reflex_boost_available: false,
            latency_mode: LatencyMode::Off,
        }
    }
}

impl AntiLagConfig {
    /// Detecta disponibilidade baseado na GPU
    pub fn detect(&mut self, gpu_vendor: &str, gpu_name: &str) {
        match gpu_vendor {
            "AMD" => {
                // Anti-Lag 2 disponível em RDNA2+ (RX 6000+)
                self.antilag2_available = gpu_name.contains("RX 6") || gpu_name.contains("RX 7") || gpu_name.contains("RX 8");
                self.reflex_available = true;  // Reflex disponível para todos via OptiScaler
                self.reflex_boost_available = false;
            }
            "NVIDIA" => {
                self.antilag2_available = false;
                self.reflex_available = true;
                self.reflex_boost_available = true;  // Reflex Boost em RTX
            }
            _ => {
                self.antilag2_available = false;
                self.reflex_available = true;  // Reflex via OptiScaler
                self.reflex_boost_available = false;
            }
        }
    }
    
    /// Retorna o nome da tecnologia de latência disponível
    pub fn available_tech_name(&self) -> &str {
        if self.antilag2_available {
            "Anti-Lag 2 (AMD)"
        } else if self.reflex_boost_available {
            "Reflex + Boost (NVIDIA)"
        } else if self.reflex_available {
            "Reflex (Universal)"
        } else {
            "None"
        }
    }
    
    /// Verifica se Anti-Lag 2 é compatível com a GPU
    pub fn antilag2_compatible(&self) -> bool {
        self.antilag2_available
    }
    
    /// Gera aviso de compatibilidade
    pub fn compatibility_warning(&self) -> Option<String> {
        if !self.antilag2_available && self.antilag2_enabled {
            Some("Anti-Lag 2 requires AMD RX 6000+ (RDNA2) or newer".to_string())
        } else if !self.reflex_boost_available && self.reflex_boost {
            Some("Reflex Boost requires NVIDIA RTX GPU".to_string())
        } else {
            None
        }
    }
}