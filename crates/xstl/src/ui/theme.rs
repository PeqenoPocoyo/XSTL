//! XSTL Theme — Design System inspirado em Xbox + Apple + EGO Browser
//!
//! Paleta de cores, tipografia, espaçamento, animações.

use serde::{Deserialize, Serialize};

/// Tema XSTL — Dark mode moderno
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct XstlTheme {
    // Cores primárias (inspirado no Xbox + Apple)
    pub bg_primary: [u8; 4],      // #0A0A0F (dark blue-black)
    pub bg_secondary: [u8; 4],     // #14141F (card background)
    pub bg_tertiary: [u8; 4],     // #1E1E2E (elevated)
    pub bg_glass: [u8; 4],        // rgba(255,255,255,0.05) glassmorphism
    
    pub accent_primary: [u8; 4],  // #107C10 (Xbox green)
    pub accent_secondary: [u8; 4], // #0078D4 (Microsoft blue)
    pub accent_tertiary: [u8; 4], // #5E5CE6 (Apple purple)
    
    pub text_primary: [u8; 4],    // #FFFFFF
    pub text_secondary: [u8; 4],  // #A0A0B0
    pub text_tertiary: [u8; 4],   // #606070
    
    pub success: [u8; 4],         // #30D158 (Apple green)
    pub warning: [u8; 4],         // #FFD60A (Apple yellow)
    pub error: [u8; 4],           // #FF453A (Apple red)
    
    // Tipografia
    pub font_family: String,      // "SF Pro Display" / "Segoe UI Variable"
    pub font_size_xs: f32,        // 10px
    pub font_size_sm: f32,        // 12px
    pub font_size_md: f32,        // 14px
    pub font_size_lg: f32,        // 16px
    pub font_size_xl: f32,        // 20px
    pub font_size_2xl: f32,       // 24px
    pub font_size_3xl: f32,       // 32px
    
    // Espaçamento (base 8px, inspirado no Apple HIG)
    pub spacing_xs: f32,          // 4px
    pub spacing_sm: f32,          // 8px
    pub spacing_md: f32,          // 16px
    pub spacing_lg: f32,          // 24px
    pub spacing_xl: f32,          // 32px
    pub spacing_2xl: f32,         // 48px
    
    // Bordas
    pub border_radius_sm: f32,    // 4px
    pub border_radius_md: f32,    // 8px
    pub border_radius_lg: f32,    // 12px
    pub border_radius_xl: f32,    // 16px
    pub border_radius_full: f32,  // 9999px (pill)
    
    // Animações (inspirado no Apple + EGO)
    pub animation_duration_fast: f32,    // 150ms
    pub animation_duration_normal: f32,  // 250ms
    pub animation_duration_slow: f32,    // 400ms
    pub animation_easing: String,        // "cubic-bezier(0.25, 0.1, 0.25, 1.0)"
}

impl Default for XstlTheme {
    fn default() -> Self {
        Self {
            bg_primary: [10, 10, 15, 255],
            bg_secondary: [20, 20, 31, 255],
            bg_tertiary: [30, 30, 46, 255],
            bg_glass: [255, 255, 255, 13],
            
            accent_primary: [16, 124, 16, 255],   // Xbox green
            accent_secondary: [0, 120, 212, 255],  // Microsoft blue
            accent_tertiary: [94, 92, 230, 255],  // Apple purple
            
            text_primary: [255, 255, 255, 255],
            text_secondary: [160, 160, 176, 255],
            text_tertiary: [96, 96, 112, 255],
            
            success: [48, 209, 88, 255],
            warning: [255, 214, 10, 255],
            error: [255, 69, 58, 255],
            
            font_family: "SF Pro Display, Segoe UI Variable, system-ui".to_string(),
            font_size_xs: 10.0,
            font_size_sm: 12.0,
            font_size_md: 14.0,
            font_size_lg: 16.0,
            font_size_xl: 20.0,
            font_size_2xl: 24.0,
            font_size_3xl: 32.0,
            
            spacing_xs: 4.0,
            spacing_sm: 8.0,
            spacing_md: 16.0,
            spacing_lg: 24.0,
            spacing_xl: 32.0,
            spacing_2xl: 48.0,
            
            border_radius_sm: 4.0,
            border_radius_md: 8.0,
            border_radius_lg: 12.0,
            border_radius_xl: 16.0,
            border_radius_full: 9999.0,
            
            animation_duration_fast: 150.0,
            animation_duration_normal: 250.0,
            animation_duration_slow: 400.0,
            animation_easing: "cubic-bezier(0.25, 0.1, 0.25, 1.0)".to_string(),
        }
    }
}