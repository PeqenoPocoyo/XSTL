//! XSTL App — Aplicação principal da interface
//!
//! Interface inspirada no Xbox, estilo moderno (Apple/EGO/Xbox).

use crate::ui::theme::XstlTheme;
use crate::ui::profiles::ProfileManager;
use crate::ui::graphics::GraphicsConfig;
use crate::ui::game_selector::GameDetector;
use crate::ui::preloader::PreloadManager;
use crate::config::game_profile::GameProfile;

/// Estado da aplicação
#[derive(Debug, Clone, PartialEq)]
pub enum AppState {
    /// Tela inicial (splash)
    Splash,
    /// Seleção de perfil
    ProfileSelection,
    /// Home (dashboard)
    Home,
    /// Seleção de jogo
    GameSelection,
    /// Configuração de jogo
    GameConfig(String),  // game_id
    /// Pré-carregamento
    Preloading(String),  // game_id
    /// Jogando
    Playing(String),     // game_id
    /// Configurações
    Settings,
}

/// Aplicação XSTL
pub struct XstlApp {
    pub state: AppState,
    pub theme: XstlTheme,
    pub profile_manager: ProfileManager,
    pub game_detector: GameDetector,
    pub current_game: Option<GameProfile>,
    pub graphics_config: GraphicsConfig,
    pub preload_manager: Option<PreloadManager>,
}

impl XstlApp {
    pub fn new() -> Self {
        let profiles_dir = dirs_home().join(".xstl").join("profiles");
        let cache_dir = dirs_home().join(".xstl").join("cache");
        
        Self {
            state: AppState::Splash,
            theme: XstlTheme::default(),
            profile_manager: ProfileManager::new(profiles_dir),
            game_detector: GameDetector::new(),
            current_game: None,
            graphics_config: GraphicsConfig::default(),
            preload_manager: Some(PreloadManager::new(
                crate::ui::preloader::PreloadConfig::default(),
                cache_dir,
            )),
        }
    }
    
    /// Inicializa a aplicação
    pub fn init(&mut self) {
        // Carregar perfis
        // Detectar jogos
        // Verificar atualizações
        self.state = AppState::ProfileSelection;
    }
    
    /// Seleciona um jogo
    pub fn select_game(&mut self, game_id: &str) -> Result<(), String> {
        // Carregar perfil do jogo
        let game_path = self.game_detector.scan()
            .into_iter()
            .find(|g| g.game_id == game_id)
            .map(|g| g.path)
            .ok_or("Jogo não encontrado")?;
        
        let profile = GameProfile::from_game_folder(&game_path)?;
        self.current_game = Some(profile);
        self.state = AppState::GameConfig(game_id.to_string());
        Ok(())
    }
    
    /// Inicia pré-carregamento
    pub fn start_preload(&mut self, game_id: &str) {
        self.state = AppState::Preloading(game_id.to_string());
    }
    
    /// Inicia o jogo
    pub fn launch_game(&mut self, game_id: &str) -> Result<(), String> {
        if let Some(ref game) = self.current_game {
            // Injetar configuração
            let injection = game.injection_config();
            // TODO: Injetar via env vars ou arquivo
            // TODO: Iniciar processo do jogo
            self.state = AppState::Playing(game_id.to_string());
            Ok(())
        } else {
            Err("Nenhum jogo selecionado".to_string())
        }
    }
    
    /// Retorna ao home
    pub fn go_home(&mut self) {
        self.current_game = None;
        self.state = AppState::Home;
    }
}

fn dirs_home() -> std::path::PathBuf {
    std::env::var("USERPROFILE").ok()
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::path::PathBuf::from("C:\\"))
}