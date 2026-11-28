path = r'D:\GTA6\XSTL-REFERENCIA.md'
with open(path, 'r', encoding='utf-8') as f:
    content = f.read()

# Fix #5: DXIL/ISA section
old = "#### B. Tradutor de GPU/Shaders (RDNA2 → RDNA3/Ada)"
new = "#### B. Tradutor de GPU/Shaders (RDNA2 → DXIL via HLSL)\n\n> **Errata #5**: O título entrega **microcódigo RDNA2**, não DXIL. Não existe \"remapear ISA\". O caminho correto é: **ISA RDNA2 → IR (HLSL/DXIL) → driver do PC** (conforme README do XCL)."
assert old in content, "old not found"
content = content.replace(old, new)

# Fix #6: CPU section title
old = "#### C. Tradutor de CPU/Scheduling (Zen2 → Zen4/Raptor Lake)"
new = "#### C. Tradutor de CPU/Scheduling (Instruções exclusivas do Zen 2)\n\n> **Errata #6**: O código x64 do título roda **nativo** no PC. A \"tradução de CPU\" que realmente existe é a das instruções exclusivas do Zen 2 no Xeon (CLWB, CLZERO, MONITORX/MWAITX, RDPID, RDPRU, EXTRQ/INSERTQ), que o doc original não citava."
assert old in content, "old not found 2"
content = content.replace(old, new)

# Fix #9: XMem counts
old = "**Comportamento no console**:\n- O jogo chama `XMemGetWorkingSetStatistics` 4 vezes por frame (pergunta pressão de memória)\n- `XMemAllocatePhysicalPages` 5 vezes (aloca páginas físicas)\n- `XMemMapPhysicalPages` 13 vezes (mapeia páginas físicas para UMA)\n- `D3D12ConfigureVirtualMemoryX` 2 vezes (configura memória virtual Xbox)"
new = "**Comportamento no console** (errata #9: são **sítios de chamada estáticos** do scan de IAT, não frequência de execução):\n- `XMemGetWorkingSetStatistics`: 4 sítios estáticos (o título **pergunta** a pressão de memória)\n- `XMemAllocatePhysicalPages`: 5 sítios estáticos\n- `XMemMapPhysicalPages`: 13 sítios estáticos\n- `D3D12ConfigureVirtualMemoryX`: 2 sítios estáticos"
assert old in content, "old not found 3"
content = content.replace(old, new)

# Fix #10: XCL claims
old = "**Status**: ~60% de um jogo retail (provavelmente GTA VI), 100% dos shaders traduzem, 370+ testes."
new = "**Status**: ≈60% estimado (README do XCL); 30 fps nos menus; ~5 fps no mundo 3D numa RTX 5090 (ramo NVIDIA); \"cabe numa máquina de 32 GB\"; mundo incompleto. O README não nomeia o jogo (\"provavelmente GTA VI\" é palpite). Corpus de shaders medido: 26.084 (não 26.698)."
assert old in content, "old not found 4"
content = content.replace(old, new)

with open(path, 'w', encoding='utf-8') as f:
    f.write(content)
print('Done')