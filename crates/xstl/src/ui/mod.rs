//! XSTL UI — Interface inspirada no Xbox, estilo moderno (Apple/EGO/Xbox)
//!
//! Interface gráfica para configuração pré-jogo:
//! - Perfis de usuário (como no console)
//! - Configuração gráfica (resolução, qualidade, RT, FSR/DLSS/XeSS)
//! - Pré-carregamento de visuais
//! - Seleção de jogo
//!
//! Design: Dark mode, glassmorphism, animações suaves, tipografia moderna
//! Inspirado em: Xbox Dashboard, Apple macOS, EGO Browser

pub mod app;
pub mod egui_app;
pub mod theme;
pub mod xbox_mode;
pub mod xbox_mode_ffi;
pub mod profiles;
pub mod graphics;
pub mod game_selector;
pub mod preloader;

pub use app::XstlApp;
pub use theme::XstlTheme;
pub use profiles::ProfileManager;
pub use graphics::GraphicsConfig;