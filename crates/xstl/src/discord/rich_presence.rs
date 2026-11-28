//! Discord Rich Presence — Implementação
//!
//! Usa Discord IPC para atualizar o status do usuário.

use serde::{Deserialize, Serialize};
use std::time::SystemTime;

/// Configuração do Discord Rich Presence
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiscordConfig {
    /// Habilitado
    pub enabled: bool,
    /// Client ID do Discord (application ID)
    pub client_id: String,
    /// Mostrar tempo de jogo
    pub show_elapsed_time: bool,
    /// Mostrar nome do jogo
    pub show_game_name: bool,
    /// Mostrar detalhes (ex: "Playing GTA VI")
    pub show_details: bool,
    /// Mostrar estado (ex: "In Story Mode")
    pub show_state: bool,
    /// Mostrar capa do jogo (via IGDB)
    pub show_cover: bool,
    /// Texto customizado
    pub custom_text: Option<String>,
}

impl Default for DiscordConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            client_id: "123456789012345678".to_string(),  // XSTL app ID
            show_elapsed_time: true,
            show_game_name: true,
            show_details: true,
            show_state: true,
            show_cover: true,
            custom_text: None,
        }
    }
}

/// Discord Rich Presence
pub struct DiscordRichPresence {
    pub config: DiscordConfig,
    pub connected: bool,
    pub start_time: Option<SystemTime>,
    pub current_game: Option<String>,
    pub current_details: Option<String>,
    pub current_state: Option<String>,
    pub current_cover_url: Option<String>,
}

impl DiscordRichPresence {
    pub fn new(config: DiscordConfig) -> Self {
        Self {
            config,
            connected: false,
            start_time: None,
            current_game: None,
            current_details: None,
            current_state: None,
            current_cover_url: None,
        }
    }
    
    /// Conecta ao Discord
    pub fn connect(&mut self) -> Result<(), String> {
        if !self.config.enabled {
            return Ok(());
        }
        
        // TODO: Implementar conexão via Discord IPC
        // 1. Tentar conectar a \\.\pipe\discord-ipc-0 (ou discord-ipc-1, etc.)
        // 2. Enviar handshake com client_id
        // 3. Verificar resposta
        
        self.connected = true;
        self.start_time = Some(SystemTime::now());
        Ok(())
    }
    
    /// Desconecta do Discord
    pub fn disconnect(&mut self) {
        // TODO: Fechar conexão IPC
        self.connected = false;
        self.start_time = None;
    }
    
    /// Atualiza o Rich Presence
    pub fn update(&mut self, game_name: &str, details: &str, state: &str) -> Result<(), String> {
        if !self.connected || !self.config.enabled {
            return Ok(());
        }
        
        self.current_game = Some(game_name.to_string());
        self.current_details = Some(details.to_string());
        self.current_state = Some(state.to_string());
        
        // TODO: Enviar update via IPC
        // Payload JSON:
        // {
        //   "cmd": "SET_ACTIVITY",
        //   "args": {
        //     "pid": <process_id>,
        //     "activity": {
        //       "details": details,
        //       "state": state,
        //       "timestamps": { "start": <unix_timestamp> },
        //       "assets": {
        //         "large_image": "game_cover_url",
        //         "large_text": game_name,
        //         "small_image": "xstl_logo",
        //         "small_text": "XSTL"
        //       }
        //     }
        //   }
        // }
        
        Ok(())
    }
    
    /// Atualiza com informações do IGDB
    pub fn update_with_igdb(&mut self, game_name: &str, igdb_data: &IgdbGameData) -> Result<(), String> {
        let details = format!("Playing {}", game_name);
        let state = igdb_data.summary.as_deref().unwrap_or("In game");
        
        self.current_cover_url = igdb_data.cover_url.clone();
        
        self.update(game_name, &details, state)
    }
    
    /// Limpa o Rich Presence
    pub fn clear(&mut self) -> Result<(), String> {
        if !self.connected {
            return Ok(());
        }
        
        // TODO: Enviar clear via IPC
        // { "cmd": "SET_ACTIVITY", "args": { "pid": <pid>, "activity": null } }
        
        self.current_game = None;
        self.current_details = None;
        self.current_state = None;
        self.current_cover_url = None;
        
        Ok(())
    }
    
    /// Verifica se está conectado
    pub fn is_connected(&self) -> bool {
        self.connected
    }
}

/// Dados do jogo do IGDB
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IgdbGameData {
    pub id: u64,
    pub name: String,
    pub summary: Option<String>,
    pub cover_url: Option<String>,
    pub genres: Vec<String>,
    pub platforms: Vec<String>,
    pub release_date: Option<String>,
    pub rating: Option<f64>,
}

/// Cliente IGDB
pub struct IgdbClient {
    pub client_id: String,
    pub client_secret: String,
    pub access_token: Option<String>,
}

impl IgdbClient {
    pub fn new(client_id: String, client_secret: String) -> Self {
        Self {
            client_id,
            client_secret,
            access_token: None,
        }
    }
    
    /// Obtém token de acesso (OAuth)
    pub fn authenticate(&mut self) -> Result<(), String> {
        // TODO: Implementar OAuth com Twitch/IGDB
        // POST https://id.twitch.tv/oauth2/token
        // client_id, client_secret, grant_type=client_credentials
        
        self.access_token = Some("placeholder_token".to_string());
        Ok(())
    }
    
    /// Busca jogo por nome
    pub fn search_game(&self, name: &str) -> Result<Vec<IgdbGameData>, String> {
        if self.access_token.is_none() {
            return Err("Not authenticated".to_string());
        }
        
        // TODO: Implementar busca via IGDB API
        // POST https://api.igdb.com/v4/games
        // Body: search "GTA VI"; fields name, summary, cover.url, genres.name, platforms.name, first_release_date, rating;
        
        // Placeholder
        Ok(vec![IgdbGameData {
            id: 1,
            name: name.to_string(),
            summary: Some("Grand Theft Auto VI".to_string()),
            cover_url: Some("https://images.igdb.com/igdb/image/upload/t_cover_big/co1234.jpg".to_string()),
            genres: vec!["Action".to_string(), "Adventure".to_string()],
            platforms: vec!["Xbox Series X|S".to_string()],
            release_date: Some("2025".to_string()),
            rating: Some(95.0),
        }])
    }
    
    /// Obtém informações de um jogo por ID
    pub fn get_game(&self, id: u64) -> Result<IgdbGameData, String> {
        // TODO: Implementar
        Err("Not implemented".to_string())
    }
}