# XSTL — Xbox Series Translation Layer

<p align="center">
  <b>Xbox Series X|S games running natively on Windows PC.</b><br>
  No CPU emulation. RDNA2 shaders recompiled to DXIL. Direct3D 12. FSR 4 / DLSS / XeSS / FrameGen Universal.
</p>

---

## Status

| Subsistema | Status | Detalhes |
|-----------|--------|----------|
| **UI (egui)** | ✅ Funcional | Home, Games, Config, Profiles, Settings, Performance, Audio, Network, About, Xbox Mode — com descrições |
| **PE Loader (x64)** | ✅ Funcional | Relocations, imports, TLS, exception tables (herdado do XCL) |
| **Memory (UMA→SMA)** | ✅ Funcional | Title graphics memory compartilhada CPU/GPU, até 16 GB (4 GiB windows) |
| **DirectStorage** | ✅ Funcional | File/memory sources, zlib, BCPack (BC1, BC3–BC7) |
| **D3D12.X Graphics** | ✅ Funcional | Device, queues, resources, pipelines, PresentX, console descriptor model |
| **Shader Recompiler** | ✅ Funcional | RDNA2 → HLSL → DXIL: VS, PS, CS, mesh (NGG), GS (26.503 shaders testados) |
| **Ray Tracing (XDXR→DXR)** | ✅ Estrutura | Hardware DXR real (BLAS/TLAS, shader tables, DispatchRays, XDXR→DXR emulation) |
| **Upscaling** | ✅ Estrutura | FSR 4 nativo / FSR 3→4 (OptiScaler) / DLSS (Streamline) / XeSS (libxess) + auto-detecção de GPU |
| **Frame Generation** | ✅ Estrutura | OptiScaler integration, MFG universal, XeFGUnlock (até 6x FG) |
| **FFI Real** | ✅ Funcional | LoadLibrary/GetProcAddress para DLLs de upscaling |
| **Audio** | ✅ Estrutura | XAudio2.9, XMA1/XMA2, Opus (0x704F), AcpHal, xapu |
| **Input** | ✅ Funcional | Gamepad (XInput/DualShock) + keyboard/mouse como gamepad |
| **Anti-Lag / Reflex** | ✅ Estrutura | Anti-Lag 2 (AMD RDNA2+), Reflex (NVIDIA + universal), Reflex Boost |
| **Config Lock** | ✅ Funcional | Bloqueio de opções conflitantes (DLSS vs FSR, etc.) com ícones e razões |
| **Performance** | ✅ Funcional | RAM limiting (GlobalMemoryStatusEx), workers ≤4, batch processing, throttling |
| **Xbox Mode** | ✅ Estrutura | FSE detection (Win+F11 via SendInput FFI), Xbox app install/close, focus recovery |
| **Discord Rich Presence** | ✅ Estrutura | RPC + IGDB (capa, nome, gênero, rating) |

## Quick Start

```powershell
# Abrir a interface (ou double-click no xstl.exe)
target\release\xstl.exe

# Inspecionar o jogo
target\release\xstl.exe inspect D:\Game

# Rodar o jogo
target\release\xstl.exe run D:\Game
```

## Requirements

- Windows 11 (build 26100+ recomendado, Windows 10 funciona parcialmente)
- Rust (stable-msvc)
- Windows SDK (DXC: dxcompiler.dll)
- GPU com D3D12 (DXR opcional para ray tracing)

## Performance (16 GB RAM)

A pré-compilação de pipelines pode usar muita RAM. Limites configuráveis:

```powershell
# Env vars (também disponíveis em [performance] no xstl.toml)
$env:XSTL_COMPILE_THREADS = 4        # Threads de compilação (default 4, max 8)
$env:XSTL_MAX_RAM_PERCENT = 75       # Pausa quando RAM > 75% (default 75)
$env:XSTL_BATCH_SIZE = 50            # PSOs por batch (default 50)
$env:XSTL_BATCH_DELAY_MS = 500       # Pausa entre batches (default 500)
$env:XSTL_CPU_THROTTLE = 20          # Throttle de CPU 0-90% (default 0)
$env:XSTL_PREPARE_WORKERS = 2        # Worker processes (hard cap 4)
```

O XSTL mede RAM via `GlobalMemoryStatusEx` e pausa a compilação quando o limite é atingido (timeout de 60s de segurança). Workers de pipeline têm footprint de ~1.5 GB cada.

## Upscaling — Detecção Automática

O XSTL detecta sua GPU e seleciona a melhor tecnologia automaticamente:

| GPU | Tecnologia | Observação |
|-----|-----------|------------|
| NVIDIA (RTX) | DLSS | Via Streamline SDK (sl.dlss.dll) |
| Intel (Arc) | XeSS | Via libxess.dll; MFG até 6x via XeFGUnlock |
| AMD RDNA3+ (RX 7000+) | **FSR 4 nativo** | Via amd_fidelityfx_upscaler_xbox.dll |
| AMD RDNA1/2 (RX 5000/6000) | FSR 3 → FSR 4 | Via OptiScaler |
| Outras | FSR 3.1 / FSR 2.2 | Fallback |

**Config Lock**: DLSS e FSR/XeSS são mutuamente exclusivos — a UI bloqueia opções conflitantes com ícone 🔒 e explica o conflito.

**Latência**:
- Anti-Lag 2 (AMD): RX 6000+ (RDNA2) apenas
- Reflex (NVIDIA): todos (via OptiScaler em GPUs não-NVIDIA)
- Reflex Boost: NVIDIA RTX apenas

## Xbox Mode (Full Screen Experience)

O XSTL detecta e integra o Xbox FSE do Windows 11 (recurso novo):

- **Win+F11** para ativar/desativar (via SendInput FFI, user32.dll)
- Quando ativado, a interface do Windows some → mais estabilidade e performance
- O XSTL **fecha o processo do Xbox app** automaticamente e **recupera o foco**
- Detecção via: Microsoft.XboxApp / Microsoft.GamingApp / Microsoft.XboxGamingOverlay + registry

Menu: **🎮 Xbox Mode** na UI.

## Architecture

```
┌─────────────────────────────────────────────────────────┐
│              JOGO XBOX SERIES (game_scarlett_master.exe)│
└──────────────────────┬──────────────────────────────────┘
                       │
┌──────────────────────▼──────────────────────────────────┐
│                      XSTL                                │
│  ┌──────────┐ ┌──────────┐ ┌──────────┐ ┌──────────┐   │
│  │ PE Loader│ │ Memory   │ │ D3D12.X  │ │ Storage  │   │
│  │ (kernelx)│ │ (UMA)    │ │ (HLE)    │ │ (DS/XVD) │   │
│  └──────────┘ └──────────┘ └──────────┘ └──────────┘   │
│  ┌──────────┐ ┌──────────┐ ┌──────────┐ ┌──────────┐   │
│  │ Shader   │ │ DXR      │ │ Upscaling│ │ Audio    │   │
│  │ Recomp   │ │ (DXR)    │ │ (FSR/DLSS│ │ (XAudio2)│   │
│  └──────────┘ └──────────┘ └──────────┘ └──────────┘   │
│  ┌──────────┐ ┌──────────┐ ┌──────────┐               │
│  │ Input    │ │ UI       │ │ Discord  │               │
│  │ (KBM)    │ │ (egui)   │ │ RPC/IGDB │               │
│  └──────────┘ └──────────┘ └──────────┘               │
└──────────────────────┬──────────────────────────────────┘
                       │
┌──────────────────────▼──────────────────────────────────┐
│           PC NATIVO (CPU + RAM + GPU + VRAM)             │
└─────────────────────────────────────────────────────────┘
```

## Configuration

Per-title config: `%LOCALAPPDATA%\xstl\<title>\xstl.toml`

```toml
device_type = "anaconda"       # Xbox Series X ("lockhart" = Series S)
gamertag = "PeqenoPocoyo"
user_id = 2533274790395905
sandbox_id = "RETAIL"          # "DEVKIT" para desenvolvimento
title_memory = "auto"          # 0 = padrão (13824 MiB Series X)
graphics = "d3d12"             # D3D12 nativo (recomendado para AMD)
d3d12_adapter = "auto"
raytracing = "off"             # "off" para 8 GB VRAM
window_width = 1920
window_height = 1080
keyboard_mouse = true
mouse_sensitivity = 1.0
xbox_live_tokens = false       # offline (token placeholder é rejeitado)

[performance]
compile_threads = 4
max_ram_percent = 75
batch_size = 50
batch_delay_ms = 500
psa_cache = true
cpu_throttle_percent = 0
```

**Nota**: `title_memory` é a memória unificada do console (RAM compartilhada CPU+GPU), não armazenamento. `uma_mb` é a memória unificada visível à GPU (ReBAR gerencia automaticamente).

## References

- [XCL](https://github.com/xcl-dev/xcl) — base deste projeto (Rust, Wine/Proton-style)
- [OpenScarlett](https://github.com/OpenCommunityEdition/OpenScarlett) — C++ compat layer
- [ScarlettX](https://github.com/Freminet/ScarlettX) — HLE emulator
- [Xenia](https://github.com/xenia-project/xenia) — Xbox 360 emulator
- [OptiScaler](https://github.com/optiscaler/OptiScaler) — universal upscaling wrapper
- [IGDB](https://api-docs.igdb.com/) — game database (Discord Rich Presence)

## Discord Rich Presence

O XSTL integra com o Discord para mostrar o jogo sendo jogado:

- Nome do jogo + capa (via IGDB)
- Tempo de jogo decorrido
- "Playing <game>" + estado
- Logo do XSTL como small_image

## License

GPL-3.0-or-later, como o XCL sobre o qual construímos.

## Disclaimer

XSTL **não contém** arquivos, código, ativos ou chaves de jogos nem da Microsoft. Você precisa da sua própria cópia do jogo. Não é afiliado nem endossado pela Microsoft, Xbox, Rockstar Games ou desenvolvedores de jogos. O repositório não explica como obter jogos e nada aqui contorna proteção DRM.