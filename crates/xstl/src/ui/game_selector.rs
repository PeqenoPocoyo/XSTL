//! XSTL Game Selector — Seleção de jogo
//!
//! Interface para selecionar e configurar jogos antes de carregar.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::fs;

/// Jogo detectado/disponível
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DetectedGame {
    pub game_id: String,
    pub display_name: String,
    pub path: PathBuf,
    pub platform: String,
    pub version: String,
    pub has_config: bool,
    pub last_played: Option<String>,
    pub play_time_seconds: u64,
    pub thumbnail_path: Option<PathBuf>,
    pub status: GameStatus,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GameStatus {
    Ready,          // Pronto para jogar
    NeedsConfig,    // Precisa de configuração
    Incompatible,   // Incompatível
    Updating,       // Atualizando
}

/// Detector de jogos
pub struct GameDetector {
    scan_paths: Vec<PathBuf>,
}

impl GameDetector {
    pub fn new() -> Self {
        let mut scan_paths = Vec::new();
        
        // Caminhos padrão de jogos Xbox no PC
        if let Some(home) = dirs_home() {
            scan_paths.push(home.join("XboxGames"));
            scan_paths.push(home.join("Games"));
        }
        scan_paths.push(PathBuf::from("D:\\"));
        scan_paths.push(PathBuf::from("C:\\XboxGames"));
        
        Self { scan_paths }
    }
    
    /// Escaneia por jogos
    pub fn scan(&self) -> Vec<DetectedGame> {
        let mut games = Vec::new();
        
        for scan_path in &self.scan_paths {
            if !scan_path.exists() {
                continue;
            }
            
            // Procurar por MicrosoftGame.Config
            if let Ok(entries) = fs::read_dir(scan_path) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    if path.is_dir() {
                        let config_path = path.join("MicrosoftGame.Config");
                        if config_path.exists() {
                            if let Ok(game) = self.parse_game(&path, &config_path) {
                                games.push(game);
                            }
                        }
                    }
                }
            }
        }
        
        games
    }
    
    /// Parse de um jogo
    fn parse_game(&self, game_path: &Path, config_path: &Path) -> Result<DetectedGame, String> {
        let content = fs::read_to_string(config_path).map_err(|e| e.to_string())?;
        
        let title_id = extract_attr(&content, "TitleId").unwrap_or_else(|| "Unknown".to_string());
        let display_name = extract_attr(&content, "DefaultDisplayName").unwrap_or_else(|| "Unknown Game".to_string());
        let _publisher = extract_attr(&content, "PublisherDisplayName").unwrap_or_else(|| "Unknown".to_string());
        
        let has_config = game_path.join("xstl.toml").exists();
        
        Ok(DetectedGame {
            game_id: title_id,
            display_name,
            path: game_path.to_path_buf(),
            platform: "Xbox Series X".to_string(),
            version: "1.0.0".to_string(),
            has_config,
            last_played: None,
            play_time_seconds: 0,
            thumbnail_path: None,
            status: if has_config { GameStatus::Ready } else { GameStatus::NeedsConfig },
        })
    }
}

fn extract_attr(xml: &str, name: &str) -> Option<String> {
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

fn dirs_home() -> Option<PathBuf> {
    std::env::var("USERPROFILE").ok().map(PathBuf::from)
}