//! XSTL Profiles — Sistema de perfis de usuário
//!
//! Como no console, mas cada jogo tem atenção especial para saves.
//! Perfis armazenam: nome, avatar, configurações, saves, histórico.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::fs;
use std::collections::HashMap;

/// Perfil de usuário XSTL
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct XstlProfile {
    /// ID único do perfil
    pub id: String,
    /// Nome de exibição
    pub display_name: String,
    /// Avatar (caminho para imagem ou emoji)
    pub avatar: String,
    /// Cor do perfil (RGB)
    pub color: [u8; 3],
    /// Data de criação
    pub created_at: String,
    /// Último login
    pub last_login: String,
    /// Configurações globais do perfil
    pub settings: ProfileSettings,
    /// Saves por jogo (game_id → save_data)
    pub saves: HashMap<String, GameSaveData>,
    /// Histórico de jogos (game_id → play_time_seconds)
    pub play_history: HashMap<String, u64>,
}

/// Configurações globais do perfil
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProfileSettings {
    pub language: String,
    pub theme: String,           // "dark", "light", "auto"
    pub notifications: bool,
    pub auto_update: bool,
    pub default_graphics_preset: String,
}

impl Default for ProfileSettings {
    fn default() -> Self {
        Self {
            language: "pt-BR".to_string(),
            theme: "dark".to_string(),
            notifications: true,
            auto_update: true,
            default_graphics_preset: "high".to_string(),
        }
    }
}

/// Dados de save por jogo
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameSaveData {
    /// Caminho para a pasta de saves do jogo
    pub save_path: PathBuf,
    /// Último save (timestamp)
    pub last_save: String,
    /// Tamanho do save (bytes)
    pub save_size: u64,
    /// Slots de save (para jogos com múltiplos slots)
    pub slots: Vec<SaveSlot>,
    /// Metadados específicos do jogo
    pub game_metadata: HashMap<String, String>,
}

/// Slot de save individual
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SaveSlot {
    pub slot_id: u32,
    pub slot_name: String,
    pub timestamp: String,
    pub size_bytes: u64,
    pub screenshot_path: Option<PathBuf>,
}

/// Gerenciador de perfis
pub struct ProfileManager {
    profiles_dir: PathBuf,
    profiles: HashMap<String, XstlProfile>,
    active_profile: Option<String>,
}

impl ProfileManager {
    pub fn new(profiles_dir: PathBuf) -> Self {
        let mut pm = Self {
            profiles_dir,
            profiles: HashMap::new(),
            active_profile: None,
        };
        pm.load_profiles();
        pm
    }
    
    /// Carrega perfis do disco
    fn load_profiles(&mut self) {
        if !self.profiles_dir.exists() {
            let _ = fs::create_dir_all(&self.profiles_dir);
            return;
        }
        
        if let Ok(entries) = fs::read_dir(&self.profiles_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.extension().map(|e| e == "json").unwrap_or(false) {
                    if let Ok(content) = fs::read_to_string(&path) {
                        if let Ok(profile) = serde_json::from_str::<XstlProfile>(&content) {
                            self.profiles.insert(profile.id.clone(), profile);
                        }
                    }
                }
            }
        }
    }
    
    /// Cria um novo perfil
    pub fn create_profile(&mut self, display_name: String, avatar: String, color: [u8; 3]) -> Result<XstlProfile, String> {
        let id = uuid_simple();
        let now = timestamp_now();
        let profile = XstlProfile {
            id: id.clone(),
            display_name,
            avatar,
            color,
            created_at: now.clone(),
            last_login: now,
            settings: ProfileSettings::default(),
            saves: HashMap::new(),
            play_history: HashMap::new(),
        };
        
        self.save_profile(&profile)?;
        self.profiles.insert(id.clone(), profile.clone());
        Ok(profile)
    }
    
    /// Salva um perfil no disco
    fn save_profile(&self, profile: &XstlProfile) -> Result<(), String> {
        let path = self.profiles_dir.join(format!("{}.json", profile.id));
        let content = serde_json::to_string_pretty(profile).map_err(|e| e.to_string())?;
        fs::write(&path, content).map_err(|e| e.to_string())?;
        Ok(())
    }
    
    /// Ativa um perfil
    pub fn activate_profile(&mut self, profile_id: &str) -> Result<(), String> {
        if self.profiles.contains_key(profile_id) {
            self.active_profile = Some(profile_id.to_string());
            Ok(())
        } else {
            Err("Perfil não encontrado".to_string())
        }
    }
    
    /// Retorna o perfil ativo
    pub fn active_profile(&self) -> Option<&XstlProfile> {
        self.active_profile.as_ref().and_then(|id| self.profiles.get(id))
    }
    
    /// Lista todos os perfis
    pub fn list_profiles(&self) -> Vec<&XstlProfile> {
        self.profiles.values().collect()
    }
    
    /// Registra um save para um jogo
    pub fn register_save(&mut self, game_id: &str, save_data: GameSaveData) -> Result<(), String> {
        let profile_id = self.active_profile.clone();
        if let Some(pid) = profile_id {
            if let Some(profile) = self.profiles.get_mut(&pid) {
                profile.saves.insert(game_id.to_string(), save_data);
                let profile_clone = profile.clone();
                self.save_profile(&profile_clone)?;
                return Ok(());
            }
        }
        Err("Nenhum perfil ativo".to_string())
    }
    
    /// Registra tempo de jogo
    pub fn record_play_time(&mut self, game_id: &str, seconds: u64) -> Result<(), String> {
        let profile_id = self.active_profile.clone();
        if let Some(pid) = profile_id {
            if let Some(profile) = self.profiles.get_mut(&pid) {
                let entry = profile.play_history.entry(game_id.to_string()).or_insert(0);
                *entry += seconds;
                let profile_clone = profile.clone();
                self.save_profile(&profile_clone)?;
                return Ok(());
            }
        }
        Err("Nenhum perfil ativo".to_string())
    }
}

/// Gera um UUID simples (sem dependência externa)
fn uuid_simple() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    format!("{:x}", now)
}

/// Timestamp atual (ISO 8601 simplificado)
fn timestamp_now() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let secs = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs();
    format!("{}", secs)
}