//! XSTL Graphics Configuration — Configuração gráfica pré-jogo
//!
//! Permite configurar gráficos antes de carregar o jogo.
//! Formato de injeção universal mas adequado por jogo.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::fs;

/// Configuração gráfica completa
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphicsConfig {
    // Resolução
    pub resolution: Resolution,
    pub fullscreen: bool,
    pub borderless: bool,
    pub vsync: bool,
    pub frame_cap: u32,  // 0 = unlimited
    
    // Qualidade
    pub preset: GraphicsPreset,
    pub texture_quality: QualityLevel,
    pub shadow_quality: QualityLevel,
    pub reflection_quality: QualityLevel,
    pub effects_quality: QualityLevel,
    pub post_processing: QualityLevel,
    
    // Ray Tracing
    pub ray_tracing: bool,
    pub rt_reflections: bool,
    pub rt_shadows: bool,
    pub rt_ambient_occlusion: bool,
    pub rt_global_illumination: bool,
    
    // Upscaling
    pub upscaling: UpscalingConfig,
    
    // Frame Generation
    pub frame_generation: FrameGenConfig,
    
    // Avançado
    pub advanced: AdvancedGraphicsConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Resolution {
    pub width: u32,
    pub height: u32,
    pub refresh_rate: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GraphicsPreset {
    Low,
    Medium,
    High,
    Ultra,
    Custom,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum QualityLevel {
    Off,
    Low,
    Medium,
    High,
    Ultra,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpscalingConfig {
    pub technology: UpscalingTech,
    pub quality: UpscalingQuality,
    pub render_scale: f32,  // 0.5 - 1.0
    pub sharpness: f32,     // 0.0 - 1.0
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum UpscalingTech {
    Off,
    FSR4,      // AMD FidelityFX Super Resolution 4 (console)
    FSR3,      // AMD FSR 3.1
    DLSS,      // NVIDIA DLSS
    XeSS,      // Intel XeSS
    Auto,      // Auto-select based on GPU
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum UpscalingQuality {
    UltraPerformance,
    Performance,
    Balanced,
    Quality,
    Native,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FrameGenConfig {
    pub enabled: bool,
    pub technology: FrameGenTech,
    pub target_fps: u32,  // 0 = unlimited
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FrameGenTech {
    Off,
    FSR3FrameGen,
    DLSSFrameGen,
    XeSSFrameGen,
    OptiScaler,  // Universal (intercepta e permite seleção)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdvancedGraphicsConfig {
    pub anisotropic_filtering: u32,  // 0, 2, 4, 8, 16
    pub msaa: u32,                   // 0, 2, 4, 8
    pub taa: bool,
    pub motion_blur: bool,
    pub depth_of_field: bool,
    pub ambient_occlusion: bool,
    pub bloom: bool,
    pub lens_flare: bool,
    pub chromatic_aberration: bool,
    pub film_grain: bool,
    pub vrs: bool,  // Variable Rate Shading
    pub mesh_shaders: bool,
    pub sampler_feedback: bool,
}

impl Default for GraphicsConfig {
    fn default() -> Self {
        Self {
            resolution: Resolution {
                width: 1920,
                height: 1080,
                refresh_rate: 60,
            },
            fullscreen: false,
            borderless: true,
            vsync: true,
            frame_cap: 0,
            
            preset: GraphicsPreset::High,
            texture_quality: QualityLevel::High,
            shadow_quality: QualityLevel::High,
            reflection_quality: QualityLevel::High,
            effects_quality: QualityLevel::High,
            post_processing: QualityLevel::High,
            
            ray_tracing: false,  // Desativado por padrão (8GB VRAM)
            rt_reflections: false,
            rt_shadows: false,
            rt_ambient_occlusion: false,
            rt_global_illumination: false,
            
            upscaling: UpscalingConfig {
                technology: UpscalingTech::Auto,
                quality: UpscalingQuality::Quality,
                render_scale: 0.67,
                sharpness: 0.5,
            },
            
            frame_generation: FrameGenConfig {
                enabled: false,
                technology: FrameGenTech::Off,
                target_fps: 0,
            },
            
            advanced: AdvancedGraphicsConfig {
                anisotropic_filtering: 16,
                msaa: 0,
                taa: true,
                motion_blur: true,
                depth_of_field: true,
                ambient_occlusion: true,
                bloom: true,
                lens_flare: true,
                chromatic_aberration: false,
                film_grain: false,
                vrs: true,
                mesh_shaders: true,
                sampler_feedback: true,
            },
        }
    }
}

impl GraphicsConfig {
    /// Aplica um preset de qualidade
    pub fn apply_preset(&mut self, preset: GraphicsPreset) {
        self.preset = preset;
        match preset {
            GraphicsPreset::Low => {
                self.texture_quality = QualityLevel::Low;
                self.shadow_quality = QualityLevel::Low;
                self.reflection_quality = QualityLevel::Low;
                self.effects_quality = QualityLevel::Low;
                self.post_processing = QualityLevel::Low;
                self.ray_tracing = false;
                self.advanced.anisotropic_filtering = 2;
                self.advanced.msaa = 0;
                self.advanced.taa = false;
                self.advanced.motion_blur = false;
                self.advanced.depth_of_field = false;
                self.advanced.ambient_occlusion = false;
                self.advanced.bloom = false;
                self.advanced.lens_flare = false;
                self.advanced.vrs = false;
                self.advanced.mesh_shaders = false;
            }
            GraphicsPreset::Medium => {
                self.texture_quality = QualityLevel::Medium;
                self.shadow_quality = QualityLevel::Medium;
                self.reflection_quality = QualityLevel::Medium;
                self.effects_quality = QualityLevel::Medium;
                self.post_processing = QualityLevel::Medium;
                self.ray_tracing = false;
                self.advanced.anisotropic_filtering = 4;
                self.advanced.msaa = 2;
                self.advanced.taa = true;
                self.advanced.motion_blur = true;
                self.advanced.depth_of_field = true;
                self.advanced.ambient_occlusion = true;
                self.advanced.bloom = true;
                self.advanced.lens_flare = false;
                self.advanced.vrs = true;
                self.advanced.mesh_shaders = true;
            }
            GraphicsPreset::High => {
                self.texture_quality = QualityLevel::High;
                self.shadow_quality = QualityLevel::High;
                self.reflection_quality = QualityLevel::High;
                self.effects_quality = QualityLevel::High;
                self.post_processing = QualityLevel::High;
                self.ray_tracing = false;  // Desativado por padrão (8GB VRAM)
                self.advanced.anisotropic_filtering = 8;
                self.advanced.msaa = 4;
                self.advanced.taa = true;
                self.advanced.motion_blur = true;
                self.advanced.depth_of_field = true;
                self.advanced.ambient_occlusion = true;
                self.advanced.bloom = true;
                self.advanced.lens_flare = true;
                self.advanced.vrs = true;
                self.advanced.mesh_shaders = true;
            }
            GraphicsPreset::Ultra => {
                self.texture_quality = QualityLevel::Ultra;
                self.shadow_quality = QualityLevel::Ultra;
                self.reflection_quality = QualityLevel::Ultra;
                self.effects_quality = QualityLevel::Ultra;
                self.post_processing = QualityLevel::Ultra;
                self.ray_tracing = false;  // Desativado por padrão (8GB VRAM)
                self.rt_reflections = false;
                self.rt_shadows = true;
                self.rt_ambient_occlusion = true;
                self.rt_global_illumination = true;
                self.advanced.anisotropic_filtering = 16;
                self.advanced.msaa = 8;
                self.advanced.taa = true;
                self.advanced.motion_blur = true;
                self.advanced.depth_of_field = true;
                self.advanced.ambient_occlusion = true;
                self.advanced.bloom = true;
                self.advanced.lens_flare = true;
                self.advanced.chromatic_aberration = true;
                self.advanced.film_grain = true;
                self.advanced.vrs = true;
                self.advanced.mesh_shaders = true;
                self.advanced.sampler_feedback = true;
            }
            GraphicsPreset::Custom => {}
        }
    }
    
    /// Salva configuração em arquivo
    pub fn save(&self, path: &Path) -> Result<(), String> {
        let content = toml::to_string_pretty(self).map_err(|e| e.to_string())?;
        fs::write(path, content).map_err(|e| e.to_string())?;
        Ok(())
    }
    
    /// Carrega configuração de arquivo
    pub fn load(path: &Path) -> Result<Self, String> {
        let content = fs::read_to_string(path).map_err(|e| e.to_string())?;
        toml::from_str(&content).map_err(|e| e.to_string())
    }
    
    /// Gera configuração de injeção para o jogo
    pub fn to_injection_config(&self) -> crate::config::injection::GameInjectionConfig {
        crate::config::injection::GameInjectionConfig {
            resolution_width: self.resolution.width,
            resolution_height: self.resolution.height,
            fullscreen: self.fullscreen,
            vsync: self.vsync,
            frame_cap: self.frame_cap,
            ray_tracing_enabled: self.ray_tracing,
            upscaling_tech: format!("{:?}", self.upscaling.technology),
            upscaling_quality: format!("{:?}", self.upscaling.quality),
            render_scale: self.upscaling.render_scale,
            frame_gen_enabled: self.frame_generation.enabled,
            texture_quality: format!("{:?}", self.texture_quality),
            shadow_quality: format!("{:?}", self.shadow_quality),
            preload_textures: true,
            preload_shaders: true,
            cache_size_mb: 2048,
            async_loading: true,
        }
    }
}

/// Configuração de injeção universal para o jogo
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameInjectionConfig {
    pub resolution_width: u32,
    pub resolution_height: u32,
    pub fullscreen: bool,
    pub vsync: bool,
    pub frame_cap: u32,
    pub ray_tracing_enabled: bool,
    pub upscaling_tech: String,
    pub upscaling_quality: String,
    pub render_scale: f32,
    pub frame_gen_enabled: bool,
    pub texture_quality: String,
    pub shadow_quality: String,
}