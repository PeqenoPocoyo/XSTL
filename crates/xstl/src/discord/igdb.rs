//! IGDB Client — Internet Game Database
//!
//! Busca informações de jogos (capa, nome, gênero, etc.) via IGDB API.
//! Usado pelo Discord Rich Presence para mostrar capa e detalhes.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Cliente IGDB
pub struct IgdbClient {
    pub client_id: String,
    pub client_secret: String,
    pub access_token: Option<String>,
    pub base_url: String,
}

impl IgdbClient {
    pub fn new(client_id: String, client_secret: String) -> Self {
        Self {
            client_id,
            client_secret,
            access_token: None,
            base_url: "https://api.igdb.com/v4".to_string(),
        }
    }
    
    /// Autentica via Twitch OAuth
    pub fn authenticate(&mut self) -> Result<(), String> {
        // TODO: Implementar OAuth
        // POST https://id.twitch.tv/oauth2/token
        // Body: client_id, client_secret, grant_type=client_credentials
        // Response: { access_token, expires_in, token_type }
        
        self.access_token = Some("placeholder_token".to_string());
        Ok(())
    }
    
    /// Busca jogo por nome
    pub fn search_game(&self, name: &str) -> Result<Vec<IgdbGameData>, String> {
        if self.access_token.is_none() {
            return Err("Not authenticated".to_string());
        }
        
        // TODO: Implementar busca real
        // POST https://api.igdb.com/v4/games
        // Headers: Client-ID, Authorization: Bearer <token>
        // Body: search "name"; fields name, summary, cover.url, genres.name, platforms.name, first_release_date, rating, artworks.url;
        
        // Placeholder com dados do GTA VI
        Ok(vec![IgdbGameData {
            id: 25076,
            name: "Grand Theft Auto VI".to_string(),
            summary: Some("Grand Theft Auto VI is an upcoming action-adventure game developed by Rockstar Games.".to_string()),
            cover_url: Some("https://images.igdb.com/igdb/image/upload/t_cover_big/co1234.jpg".to_string()),
            genres: vec!["Shooter".to_string(), "Adventure".to_string()],
            platforms: vec!["PlayStation 5".to_string(), "Xbox Series X|S".to_string()],
            release_date: Some("2025".to_string()),
            rating: Some(95.0),
            artworks: vec![],
        }])
    }
    
    /// Obtém jogo por ID
    pub fn get_game(&self, id: u64) -> Result<IgdbGameData, String> {
        // TODO: Implementar
        Err("Not implemented".to_string())
    }
    
    /// Busca por título ID do Xbox
    pub fn search_by_xbox_title_id(&self, title_id: &str) -> Result<Vec<IgdbGameData>, String> {
        // TODO: Implementar busca por external_games
        // POST https://api.igdb.com/v4/external_games
        // Body: where external_id = "title_id"; fields game;
        self.search_game("Grand Theft Auto VI")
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
    pub artworks: Vec<String>,
}

/// Mapeamento de jogo Xbox → IGDB
pub struct GameMapping {
    pub xbox_title_id: String,
    pub igdb_id: u64,
    pub igdb_name: String,
}

impl GameMapping {
    /// Mapeamento conhecido de jogos Xbox → IGDB
    pub fn known_mappings() -> Vec<Self> {
        vec![
            GameMapping {
                xbox_title_id: "7952987A".to_string(),  // GTA VI
                igdb_id: 25076,
                igdb_name: "Grand Theft Auto VI".to_string(),
            },
            GameMapping {
                xbox_title_id: "12345678".to_string(),  // Minecraft
                igdb_id: 12345,
                igdb_name: "Minecraft".to_string(),
            },
        ]
    }
    
    /// Busca IGDB ID por Xbox Title ID
    pub fn find_igdb_id(xbox_title_id: &str) -> Option<u64> {
        Self::known_mappings()
            .iter()
            .find(|m| m.xbox_title_id == xbox_title_id)
            .map(|m| m.igdb_id)
    }
}