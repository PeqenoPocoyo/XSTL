//! XSTL Config - Sistema de configuracao por jogo
//!
//! Formato de injecao universal mas adequado por jogo.
//! Cada jogo tem um perfil com configuracoes graficas, saves, etc.

pub mod legacy_config;
pub use legacy_config::*;

pub mod game_profile;
pub use crate::ui::graphics::GraphicsConfig;
pub mod injection;

pub use game_profile::GameProfile;
pub use injection::GameInjectionConfig;