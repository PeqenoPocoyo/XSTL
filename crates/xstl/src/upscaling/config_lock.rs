//! Config Lock — Bloqueio de opções conflitantes
//!
//! Impede que configurações incompatíveis estejam ativas simultaneamente.
//! Ex: DLSS e FSR não podem estar ativos ao mesmo tempo.

use serde::{Deserialize, Serialize};

/// Estado de bloqueio de uma opção
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LockState {
    Available,      // Disponível
    Locked,         // Bloqueado (conflito)
    Unavailable,    // Indisponível (hardware)
    Incompatible,   // Incompatível com configuração atual
}

/// Razão do bloqueio
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LockReason {
    /// Ícone de aviso
    pub icon: String,
    /// Mensagem explicativa
    pub message: String,
    /// Configuração conflitante
    pub conflicting_with: String,
}

/// Gerenciador de bloqueio de configurações
pub struct ConfigLockManager {
    /// Estado de cada opção
    pub states: std::collections::HashMap<String, LockState>,
    /// Razões de bloqueio
    pub reasons: std::collections::HashMap<String, LockReason>,
}

impl ConfigLockManager {
    pub fn new() -> Self {
        Self {
            states: std::collections::HashMap::new(),
            reasons: std::collections::HashMap::new(),
        }
    }
    
    /// Verifica se uma opção está disponível
    pub fn is_available(&self, option: &str) -> bool {
        self.states.get(option).map(|s| *s == LockState::Available).unwrap_or(true)
    }
    
    /// Bloqueia uma opção
    pub fn lock(&mut self, option: &str, reason: LockReason) {
        self.states.insert(option.to_string(), LockState::Locked);
        self.reasons.insert(option.to_string(), reason);
    }
    
    /// Desbloqueia uma opção
    pub fn unlock(&mut self, option: &str) {
        self.states.insert(option.to_string(), LockState::Available);
        self.reasons.remove(option);
    }
    
    /// Marca como indisponível (hardware)
    pub fn set_unavailable(&mut self, option: &str, reason: LockReason) {
        self.states.insert(option.to_string(), LockState::Unavailable);
        self.reasons.insert(option.to_string(), reason);
    }
    
    /// Obtém razão de bloqueio
    pub fn get_reason(&self, option: &str) -> Option<&LockReason> {
        self.reasons.get(option)
    }
    
    /// Atualiza estados baseado nas seleções atuais
    pub fn update_states(&mut self, config: &ConfigSnapshot) {
        // Limpar estados anteriores
        self.states.clear();
        self.reasons.clear();
        
        // Upscaling: DLSS e FSR são mutuamente exclusivos
        if config.upscaling_tech == "DLSS" {
            self.lock("FSR4", LockReason {
                icon: "🔒".to_string(),
                message: "DLSS is active. FSR cannot be used simultaneously.".to_string(),
                conflicting_with: "DLSS".to_string(),
            });
            self.lock("FSR3", LockReason {
                icon: "🔒".to_string(),
                message: "DLSS is active. FSR cannot be used simultaneously.".to_string(),
                conflicting_with: "DLSS".to_string(),
            });
            self.lock("XeSS", LockReason {
                icon: "🔒".to_string(),
                message: "DLSS is active. XeSS cannot be used simultaneously.".to_string(),
                conflicting_with: "DLSS".to_string(),
            });
        } else if config.upscaling_tech == "FSR4" || config.upscaling_tech == "FSR3" {
            self.lock("DLSS", LockReason {
                icon: "🔒".to_string(),
                message: "FSR is active. DLSS cannot be used simultaneously.".to_string(),
                conflicting_with: "FSR".to_string(),
            });
            self.lock("XeSS", LockReason {
                icon: "🔒".to_string(),
                message: "FSR is active. XeSS cannot be used simultaneously.".to_string(),
                conflicting_with: "FSR".to_string(),
            });
        } else if config.upscaling_tech == "XeSS" {
            self.lock("DLSS", LockReason {
                icon: "🔒".to_string(),
                message: "XeSS is active. DLSS cannot be used simultaneously.".to_string(),
                conflicting_with: "XeSS".to_string(),
            });
            self.lock("FSR4", LockReason {
                icon: "🔒".to_string(),
                message: "XeSS is active. FSR cannot be used simultaneously.".to_string(),
                conflicting_with: "XeSS".to_string(),
            });
            self.lock("FSR3", LockReason {
                icon: "🔒".to_string(),
                message: "XeSS is active. FSR cannot be used simultaneously.".to_string(),
                conflicting_with: "XeSS".to_string(),
            });
        }
        
        // Frame Generation: requer upscaling ativo
        if config.upscaling_tech == "Off" {
            self.lock("FrameGen", LockReason {
                icon: "🔒".to_string(),
                message: "Frame Generation requires an upscaling technology to be active.".to_string(),
                conflicting_with: "Upscaling Off".to_string(),
            });
        }
        
        // Ray Tracing: requer GPU compatível
        if !config.ray_tracing_supported {
            self.set_unavailable("RayTracing", LockReason {
                icon: "⚠️".to_string(),
                message: "Ray Tracing requires a GPU with DXR support.".to_string(),
                conflicting_with: "GPU".to_string(),
            });
        }
        
        // Anti-Lag 2: apenas AMD RDNA2+
        if !config.antilag2_available {
            self.set_unavailable("AntiLag2", LockReason {
                icon: "⚠️".to_string(),
                message: "Anti-Lag 2 requires AMD RX 6000+ (RDNA2) or newer.".to_string(),
                conflicting_with: "GPU".to_string(),
            });
        }
        
        // Reflex Boost: apenas NVIDIA RTX
        if !config.reflex_boost_available {
            self.set_unavailable("ReflexBoost", LockReason {
                icon: "⚠️".to_string(),
                message: "Reflex Boost requires NVIDIA RTX GPU.".to_string(),
                conflicting_with: "GPU".to_string(),
            });
        }
    }
}

/// Snapshot de configuração para verificação de bloqueio
#[derive(Debug, Clone)]
pub struct ConfigSnapshot {
    pub upscaling_tech: String,
    pub ray_tracing_supported: bool,
    pub antilag2_available: bool,
    pub reflex_boost_available: bool,
}