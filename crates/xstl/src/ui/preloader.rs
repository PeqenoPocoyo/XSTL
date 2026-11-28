//! XSTL Preloader — Pré-carregamento de visuais
//!
//! Carrega shaders, texturas e outros recursos antes de entrar no jogo,
//! para que o jogo já inicie com tudo pronto.

use std::path::{Path, PathBuf};
use std::collections::HashMap;
use serde::{Deserialize, Serialize};

/// Configuração de pré-carregamento
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PreloadConfig {
    /// Pré-carregar shaders
    pub preload_shaders: bool,
    /// Pré-carregar texturas
    pub preload_textures: bool,
    /// Pré-carregar modelos/geometry
    pub preload_geometry: bool,
    /// Tamanho do cache em MB
    pub cache_size_mb: u32,
    /// Carregamento assíncrono
    pub async_loading: bool,
    /// Número de threads para pré-carregamento
    pub preload_threads: u32,
    /// Prioridade de recursos (mais importantes primeiro)
    pub priority_list: Vec<String>,
}

impl Default for PreloadConfig {
    fn default() -> Self {
        Self {
            preload_shaders: true,
            preload_textures: true,
            preload_geometry: false,
            cache_size_mb: 2048,
            async_loading: true,
            preload_threads: 4,
            priority_list: vec![
                "shaders".to_string(),
                "textures_ui".to_string(),
                "textures_world".to_string(),
                "geometry".to_string(),
            ],
        }
    }
}

/// Status de pré-carregamento
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PreloadStatus {
    pub total_items: u32,
    pub loaded_items: u32,
    pub failed_items: u32,
    pub progress_percent: f32,
    pub current_item: String,
    pub estimated_time_remaining_ms: u64,
    pub cache_used_mb: u32,
    pub cache_total_mb: u32,
}

impl PreloadStatus {
    pub fn new(total: u32, cache_total: u32) -> Self {
        Self {
            total_items: total,
            loaded_items: 0,
            failed_items: 0,
            progress_percent: 0.0,
            current_item: String::new(),
            estimated_time_remaining_ms: 0,
            cache_used_mb: 0,
            cache_total_mb: cache_total,
        }
    }
    
    pub fn update(&mut self, loaded: u32, current: String) {
        self.loaded_items = loaded;
        self.current_item = current;
        self.progress_percent = if self.total_items > 0 {
            (self.loaded_items as f32 / self.total_items as f32) * 100.0
        } else {
            0.0
        };
    }
}

/// Gerenciador de pré-carregamento
pub struct PreloadManager {
    config: PreloadConfig,
    status: PreloadStatus,
    cache_dir: PathBuf,
}

impl PreloadManager {
    pub fn new(config: PreloadConfig, cache_dir: PathBuf) -> Self {
        Self {
            config,
            status: PreloadStatus::new(0, 2048),
            cache_dir,
        }
    }
    
    /// Inicia pré-carregamento
    pub fn start(&mut self, items: Vec<PreloadItem>) {
        self.status = PreloadStatus::new(items.len() as u32, self.config.cache_size_mb);
        // TODO: Implementar carregamento assíncrono
    }
    
    /// Retorna status atual
    pub fn status(&self) -> &PreloadStatus {
        &self.status
    }
    
    /// Verifica se pré-carregamento está completo
    pub fn is_complete(&self) -> bool {
        self.status.loaded_items >= self.status.total_items
    }
}

/// Item de pré-carregamento
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PreloadItem {
    pub item_type: PreloadItemType,
    pub name: String,
    pub path: PathBuf,
    pub priority: u32,
    pub size_bytes: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PreloadItemType {
    Shader,
    Texture,
    Geometry,
    Audio,
    Video,
}