//! Game Profile — Perfil de configuração por jogo
//!
//! Cada jogo tem um perfil que define:
//! - Configurações gráficas
//! - Localização de saves
//! - Metadados do jogo
//! - Formato de injeção

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::fs;
use std::collections::HashMap;

/// Perfil de um jogo
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameProfile {
    /// ID do jogo (ex: "GTA6", "MinecraftPreview")
    pub game_id: String,
    /// Nome de exibição
    pub display_name: String,
    /// Versão do jogo
    pub version: String,
    /// Plataforma de origem
    pub source_platform: String,  // "Xbox Series X", "Xbox Series S"
    /// Caminho para a pasta do jogo
    pub game_path: PathBuf,
    /// Configuração gráfica
    pub graphics: GraphicsConfig,
    /// Localização de saves
    pub save_locations: Vec<SaveLocation>,
    /// Metadados do jogo (extraídos do exe/manifest)
    pub metadata: GameMetadata,
    /// Configurações específicas do jogo
    pub game_specific: HashMap<String, String>,
    /// Histórico de configurações (para rollback)
    pub config_history: Vec<ConfigSnapshot>,
}

/// Localização de saves
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SaveLocation {
    pub name: String,
    pub path: PathBuf,
    pub format: SaveFormat,
    pub auto_detect: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SaveFormat {
    XboxSave,      // Formato Xbox (container)
    RawFiles,      // Arquivos soltos
    Registry,      // Registry (Windows)
    Custom,        // Formato customizado
}

/// Metadados do jogo
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameMetadata {
    pub title_id: String,
    pub publisher: String,
    pub developer: String,
    pub genre: String,
    pub rating: String,
    pub release_date: String,
    pub supported_languages: Vec<String>,
    pub has_ray_tracing: bool,
    pub has_upscaling: bool,
    pub has_frame_gen: bool,
    pub max_resolution: (u32, u32),
    pub recommended_vram_gb: f32,
    pub recommended_ram_gb: f32,
}

/// Snapshot de configuração (para rollback)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConfigSnapshot {
    pub timestamp: String,
    pub graphics: GraphicsConfig,
    pub description: String,
}

impl GameProfile {
    /// Cria um perfil a partir de uma pasta de jogo
    pub fn from_game_folder(game_path: &Path) -> Result<Self, String> {
        // Ler MicrosoftGame.config
        let config_path = game_path.join("MicrosoftGame.Config");
        let (title_id, publisher, display_name) = if config_path.exists() {
            parse_game_config(&config_path)?
        } else {
            ("Unknown".to_string(), "Unknown".to_string(), "Unknown Game".to_string())
        };
        
        // Detectar saves
        let save_locations = detect_save_locations(game_path);
        
        // Extrair metadados
        let metadata = extract_metadata(game_path)?;
        
        Ok(Self {
            game_id: title_id.clone(),
            display_name,
            version: "1.0.0".to_string(),
            source_platform: "Xbox Series X".to_string(),
            game_path: game_path.to_path_buf(),
            graphics: GraphicsConfig::default(),
            save_locations,
            metadata,
            game_specific: HashMap::new(),
            config_history: Vec::new(),
        })
    }
    
    /// Salva o perfil
    pub fn save(&self, path: &Path) -> Result<(), String> {
        let content = toml::to_string_pretty(self).map_err(|e| e.to_string())?;
        fs::write(path, content).map_err(|e| e.to_string())?;
        Ok(())
    }
    
    /// Carrega um perfil
    pub fn load(path: &Path) -> Result<Self, String> {
        let content = fs::read_to_string(path).map_err(|e| e.to_string())?;
        toml::from_str(&content).map_err(|e| e.to_string())
    }
    
    /// Cria snapshot de configuração atual
    pub fn snapshot(&mut self, description: String) {
        self.config_history.push(ConfigSnapshot {
            timestamp: timestamp_now(),
            graphics: self.graphics.clone(),
            description,
        });
    }
    
    /// Reverte para um snapshot anterior
    pub fn rollback(&mut self, index: usize) -> Result<(), String> {
        if index < self.config_history.len() {
            self.graphics = self.config_history[index].graphics.clone();
            Ok(())
        } else {
            Err("Índice de snapshot inválido".to_string())
        }
    }
    
    /// Gera configuração de injeção
    pub fn injection_config(&self) -> GameInjectionConfig {
        self.graphics.to_injection_config()
    }
}

/// Parse MicrosoftGame.Config
fn parse_game_config(path: &Path) -> Result<(String, String, String), String> {
    let content = fs::read_to_string(path).map_err(|e| e.to_string())?;
    // Simple XML parsing (extract TitleId, Publisher, DisplayName)
    let title_id = extract_xml_attr(&content, "TitleId").unwrap_or_else(|| "Unknown".to_string());
    let publisher = extract_xml_attr(&content, "PublisherDisplayName").unwrap_or_else(|| "Unknown".to_string());
    let display_name = extract_xml_attr(&content, "DefaultDisplayName").unwrap_or_else(|| "Unknown Game".to_string());
    Ok((title_id, publisher, display_name))
}

/// Extrai valor de tag XML ou atributo (simplificado)
fn extract_xml_attr(xml: &str, name: &str) -> Option<String> {
    // 1. Tentar tag XML: <Name>value</Name>
    let tag_open = format!("<{}>", name);
    let tag_close = format!("</{}>", name);
    if let Some(start) = xml.find(&tag_open) {
        let start = start + tag_open.len();
        if let Some(end) = xml[start..].find(&tag_close) {
            return Some(xml[start..start + end].trim().to_string());
        }
    }
    
    // 2. Tentar atributo XML: Name="value"
    let pattern = format!("{}=\"", name);
    if let Some(start) = xml.find(&pattern) {
        let start = start + pattern.len();
        if let Some(end) = xml[start..].find('"') {
            return Some(xml[start..start + end].to_string());
        }
    }
    
    None
}

/// Detecta localizações de saves
fn detect_save_locations(game_path: &Path) -> Vec<SaveLocation> {
    let mut locations = Vec::new();
    
    // Padrão Xbox: S:\ (persistent local storage)
    let pls_path = game_path.join("S");
    if pls_path.exists() {
        locations.push(SaveLocation {
            name: "Persistent Local Storage".to_string(),
            path: pls_path,
            format: SaveFormat::XboxSave,
            auto_detect: true,
        });
    }
    
    // T:\ (temp)
    let temp_path = game_path.join("T");
    if temp_path.exists() {
        locations.push(SaveLocation {
            name: "Temp Storage".to_string(),
            path: temp_path,
            format: SaveFormat::XboxSave,
            auto_detect: true,
        });
    }
    
    // Saves na pasta do usuário
    if let Some(home) = dirs_home() {
        let save_path = home.join("Saved Games").join(game_path.file_name().unwrap_or_default());
        locations.push(SaveLocation {
            name: "User Saves".to_string(),
            path: save_path,
            format: SaveFormat::RawFiles,
            auto_detect: true,
        });
    }
    
    locations
}

/// Extrai metadados do jogo
fn extract_metadata(game_path: &Path) -> Result<GameMetadata, String> {
    // Ler MicrosoftGame.config para metadados
    let config_path = game_path.join("MicrosoftGame.Config");
    let (title_id, publisher, _) = if config_path.exists() {
        parse_game_config(&config_path)?
    } else {
        ("Unknown".to_string(), "Unknown".to_string(), "Unknown".to_string())
    };
    
    Ok(GameMetadata {
        title_id,
        publisher: publisher.clone(),
        developer: publisher,
        genre: "Unknown".to_string(),
        rating: "Unknown".to_string(),
        release_date: "Unknown".to_string(),
        supported_languages: vec!["en-US".to_string()],
        has_ray_tracing: true,  // Assumir true para GTA VI
        has_upscaling: true,
        has_frame_gen: true,
        max_resolution: (3840, 2160),
        recommended_vram_gb: 8.0,
        recommended_ram_gb: 16.0,
    })
}

/// Diretório home do usuário
fn dirs_home() -> Option<PathBuf> {
    std::env::var("USERPROFILE").ok().map(PathBuf::from)
}

/// Timestamp atual
fn timestamp_now() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let secs = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs();
    format!("{}", secs)
}

// Re-export GraphicsConfig from ui module
use crate::ui::graphics::GraphicsConfig;
use crate::config::injection::GameInjectionConfig;