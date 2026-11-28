# XSTL — Xbox Series Translation Layer

> **Xbox Series X|S games running natively on Windows PC.**
> No CPU emulation. RDNA2 shaders recompiled to DXIL. Direct3D 12. FSR 4 / DLSS / XeSS / FrameGen Universal.

## Status

| Feature | State |
|---------|-------|
| PE Loader (x64) | 🔄 Planned |
| Memory (UMA→SMA) | 🔄 Planned |
| DirectStorage | 🔄 Planned |
| D3D12.X Graphics | 🔄 Planned |
| Shader Recompiler (RDNA2→DXIL) | 🔄 Planned |
| Ray Tracing (XDXR→DXR) | 🔄 Planned |
| Upscaling (FSR 4 / DLSS / XeSS) | 🔄 Planned |
| Frame Generation (OptiScaler) | 🔄 Planned |
| Audio (XAudio2) | 🔄 Planned |
| Input (Keyboard/Mouse + Gamepad) | 🔄 Planned |
| UI (Configuração Gráfica) | 🔄 Planned |

## Quick Start

```powershell
# Build
cargo build --release --workspace

# Inspect game
target\release\xstl.exe inspect D:\GTA6

# Run game
target\release\xstl.exe run D:\GTA6
```

## Architecture

```
┌─────────────────────────────────────────────────────────┐
│                  JOGO XBOX SERIES                      │
│            (Binário compilado para Scarlett)             │
└──────────────────────┬──────────────────────────────────┘
                       │
┌──────────────────────▼──────────────────────────────────┐
│              XSTL - Camada de Tradução                  │
│  ┌─────────────┐ ┌─────────────┐ ┌─────────────────┐   │
│  │ Tradutor de │ │ Tradutor de │ │ Tradutor de     │   │
│  │ Memória     │ │ GPU/Shader  │ │ CPU/Scheduling  │   │
│  │ (UMA→SMA)   │ │ (RDNA2→    │ │ (Zen2→Zen4)     │   │
│  └──────┬──────┘ └──────┬──────┘ └───────┬─────────┘   │
│         │               │                 │             │
│  ┌──────▼───────────────▼─────────────────▼─────────┐   │
│  │          Gerenciador de Recursos Unificado        │   │
│  │  (Orquestra RAM/VRAM, CPU threads, GPU queues)  │   │
│  └──────────────────────┬───────────────────────────┘   │
└─────────────────────────┼───────────────────────────────┘
                          │
┌─────────────────────────▼───────────────────────────────┐
│              API NATIVA DO PC                          │
│  D3D12 │ Vulkan │ Windows Scheduler │ NVMe │ WASAPI    │
└─────────────────────────────────────────────────────────┘
```

## Building

### Requirements

- Windows 10/11 x64
- Rust (stable-msvc)
- Windows SDK
- DirectX 12
- Vulkan SDK (optional, for Vulkan backend)

### Build

```powershell
cargo build --release --workspace
```

## Configuration

Games are configured via `xstl.toml` in the game folder:

```toml
[graphics]
resolution = "1920x1080"
preset = "high"
ray_tracing = true
vsync = true
frame_cap = 0

[upscaling]
technology = "fsr4"  # fsr4, dlss, xess, off
frame_generation = true  # requires OptiScaler
quality = "quality"  # quality, balanced, performance, ultra_performance

[input]
keyboard_mouse = true
mouse_sensitivity = 1.0
gamepad = true

[audio]
enabled = true
spatial = true
```

## References

- [XCL](https://github.com/xcl-dev/xcl) — Xbox Series X|S → Windows compatibility layer (Rust)
- [OpenScarlett](https://github.com/OpenCommunityEdition/OpenScarlett) — Xbox Series X|S compatibility layer (C++)
- [ScarlettX](https://github.com/Freminet/ScarlettX) — Xbox Series X|S HLE emulator (C++)
- [Xenia](https://github.com/xenia-project/xenia) — Xbox 360 emulator
- [OptiScaler](https://github.com/optiscaler/OptiScaler) — Universal upscaling wrapper

## License

GPL-3.0-or-later (como os forks sobre os quais construímos).

## Disclaimer

XSTL não contém arquivos, código ou ativos de jogos. Você precisa da sua própria cópia do jogo.
Não é afiliado nem endossado pela Microsoft, Xbox, ou desenvolvedores de jogos.