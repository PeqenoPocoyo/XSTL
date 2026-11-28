# XSTL — Status

## Projeto

- **Nome**: XSTL (Xbox Series Translation Layer)
- **Objetivo**: Executar jogos Xbox Series X|S no PC com hardware nativo
- **Base**: Fork conceitual do XCL (Rust) + achados do REA/Ghidra
- **Target**: GTA VI (game_scarlett_master.exe, Scarlett/Xbox Series)

## Estado Atual

| Subsistema | Status | Progresso |
|-----------|--------|-----------|
| PE Loader | 🔄 Planejado | 0% |
| Memory (UMA→SMA) | 🔄 Planejado | 0% |
| DirectStorage | 🔄 Planejado | 0% |
| D3D12.X Graphics | 🔄 Planejado | 0% |
| Shader Recompiler | 🔄 Planejado | 0% |
| Ray Tracing (XDXR→DXR) | 🔄 Planejado | 0% |
| Upscaling (FSR/DLSS/XeSS) | 🔄 Planejado | 0% |
| Frame Generation (OptiScaler) | 🔄 Planejado | 0% |
| Audio (XAudio2) | 🔄 Planejado | 0% |
| Input (Keyboard/Mouse + Gamepad) | 🔄 Planejado | 0% |
| UI (Configuração Gráfica) | 🔄 Planejado | 0% |

## Referências

- `docs/XSTL-REFERENCIA.md` — Referência técnica completa
- `D:\xcl-dev` — XCL (Rust, Wine/Proton-style)
- `D:\OpenScarlett` — OpenScarlett (C++, Wine+vkd3d-proton)
- `D:\ScarlettX` — ScarlettX (C++, HLE)
- `D:\xenia` — Xenia (emulador Xbox 360)
- `D:\GTA6` — Build do GTA VI (ignorar `port` e `rout6`)

## Próximos Passos

1. Inicializar repo Git
2. Estudar XCL (fork como base)
3. Implementar PE loader + kernelx
4. Implementar memory (UMA→SMA)
5. Implementar D3D12.X + shader recompiler
6. Integrar FSR 4 / DLSS / XeSS
7. Integrar OptiScaler (FrameGen)
8. Implementar input (keyboard/mouse + gamepad)
9. Implementar UI (configuração gráfica)
10. Testar com GTA VI