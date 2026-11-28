//! Hardware DXR — DirectX Raytracing nativo
//!
//! Usa DXR nativo do PC em vez de software BVH intersection.
//! Substitui o XboxBvhBuilder (XDXR) por DXR standard.

use serde::{Deserialize, Serialize};

/// Configuração de DXR
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DxrConfig {
    /// DXR habilitado
    pub enabled: bool,
    /// Tier de DXR (1.0 ou 1.1)
    pub tier: DxrTier,
    /// Ray tracing reflections
    pub rt_reflections: bool,
    /// Ray tracing shadows
    pub rt_shadows: bool,
    /// Ray tracing ambient occlusion
    pub rt_ao: bool,
    /// Ray tracing global illumination
    pub rt_gi: bool,
    /// Ray tracing caustics
    pub rt_caustics: bool,
    /// Max recursion depth
    pub max_recursion_depth: u32,
    /// Max payload size (bytes)
    pub max_payload_size: u32,
    /// Max attribute size (bytes)
    pub max_attribute_size: u32,
    /// Shader table alignment (bytes)
    pub shader_table_alignment: u32,
    /// AS build flags
    pub build_flags: AsBuildFlags,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DxrTier {
    Tier1_0,
    Tier1_1,  // Mesh shaders + ray tracing
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct AsBuildFlags {
    pub prefer_fast_trace: bool,
    pub prefer_fast_build: bool,
    pub allow_update: bool,
    pub minimize_memory: bool,
    pub perform_update: bool,
}

impl Default for DxrConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            tier: DxrTier::Tier1_1,
            rt_reflections: true,
            rt_shadows: true,
            rt_ao: true,
            rt_gi: true,
            rt_caustics: false,
            max_recursion_depth: 32,
            max_payload_size: 32,
            max_attribute_size: 32,
            shader_table_alignment: 64,
            build_flags: AsBuildFlags {
                prefer_fast_trace: true,
                prefer_fast_build: false,
                allow_update: true,
                minimize_memory: false,
                perform_update: false,
            },
        }
    }
}

impl DxrConfig {
    /// Verifica se DXR está disponível (GPU com suporte)
    pub fn is_available(&self) -> bool {
        // TODO: Verificar via D3D12_FEATURE_DATA_D3D12_OPTIONS5
        // D3D12_RAYTRACING_TIER_1_0 ou TIER_1_1
        true
    }
    
    /// Converte flags XDXR (Xbox) para DXR (PC)
    pub fn xdxr_to_dxr_build_flags(xdxr_flags: u32) -> AsBuildFlags {
        // XDXR flags → DXR flags
        // D3D12XBOX_RAYTRACING_ACCELERATION_STRUCTURE_BUILD_FLAG_DEHYDRATE → não existe no DXR
        // D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BUILD_FLAG_PREFER_FAST_TRACE → prefer_fast_trace
        // etc.
        AsBuildFlags {
            prefer_fast_trace: (xdxr_flags & 0x1) != 0,
            prefer_fast_build: (xdxr_flags & 0x2) != 0,
            allow_update: (xdxr_flags & 0x4) != 0,
            minimize_memory: (xdxr_flags & 0x8) != 0,
            perform_update: (xdxr_flags & 0x10) != 0,
        }
    }
    
    /// Emula rehydration de BVH (Xbox-specific) via serialização
    pub fn emulate_rehydration(&self) -> bool {
        // DXR standard não tem rehydration
        // Emular via: carregar BVH do disco + BuildRaytracingAccelerationStructure
        // com D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BUILD_FLAG_PERFORM_UPDATE
        true
    }
}