//! Discord Rich Presence — Rich Presence para Discord
//!
//! Integra com Discord RPC para mostrar o jogo sendo jogado.
//! Usa IGDB para informações do jogo (capa, nome, etc.).

pub mod rich_presence;
pub mod igdb;

pub use rich_presence::DiscordRichPresence;
pub use igdb::IgdbClient;