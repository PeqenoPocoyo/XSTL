//! Game Injection Config — Formato de injeção universal
//!
//! Formato que permite injetar configurações gráficas no jogo
//! antes de carregá-lo, sem precisar reiniciar.

use serde::{Deserialize, Serialize};

/// Configuração de injeção para o jogo
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameInjectionConfig {
    pub resolution_width: u32,
    pub resolution_height: u32,
    pub fullscreen: bool,
    pub vsync: bool,
    pub frame_cap: u32,
    pub ray_tracing_enabled: bool,
    pub upscaling_tech: String,
    pub upscaling_quality: String,
    pub render_scale: f32,
    pub frame_gen_enabled: bool,
    pub texture_quality: String,
    pub shadow_quality: String,
    // Adicionais para pré-carregamento
    pub preload_textures: bool,
    pub preload_shaders: bool,
    pub cache_size_mb: u32,
    pub async_loading: bool,
}

impl GameInjectionConfig {
    /// Converte para formato de variáveis de ambiente (para injeção)
    pub fn to_env_vars(&self) -> Vec<(String, String)> {
        vec![
            ("XSTL_RESOLUTION_W".to_string(), self.resolution_width.to_string()),
            ("XSTL_RESOLUTION_H".to_string(), self.resolution_height.to_string()),
            ("XSTL_FULLSCREEN".to_string(), self.fullscreen.to_string()),
            ("XSTL_VSYNC".to_string(), self.vsync.to_string()),
            ("XSTL_FRAME_CAP".to_string(), self.frame_cap.to_string()),
            ("XSTL_RAY_TRACING".to_string(), self.ray_tracing_enabled.to_string()),
            ("XSTL_UPSCALING".to_string(), self.upscaling_tech.clone()),
            ("XSTL_UPSCALING_QUALITY".to_string(), self.upscaling_quality.clone()),
            ("XSTL_RENDER_SCALE".to_string(), self.render_scale.to_string()),
            ("XSTL_FRAME_GEN".to_string(), self.frame_gen_enabled.to_string()),
            ("XSTL_TEXTURE_QUALITY".to_string(), self.texture_quality.clone()),
            ("XSTL_SHADOW_QUALITY".to_string(), self.shadow_quality.clone()),
            ("XSTL_PRELOAD_TEXTURES".to_string(), self.preload_textures.to_string()),
            ("XSTL_PRELOAD_SHADERS".to_string(), self.preload_shaders.to_string()),
            ("XSTL_CACHE_SIZE_MB".to_string(), self.cache_size_mb.to_string()),
            ("XSTL_ASYNC_LOADING".to_string(), self.async_loading.to_string()),
        ]
    }
    
    /// Converte para formato JSON (para injeção via arquivo)
    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).unwrap_or_default()
    }
}