path = r'D:\GTA6\XSTL-REFERENCIA.md'
with open(path, 'r', encoding='utf-8', errors='replace') as f:
    content = f.read()

# Fix #5: DXIL/ISA section title
old = "### 3.3 Tradutor de GPU/Shaders (RDNA2"
new = "### 3.3 Tradutor de GPU/Shaders (RDNA2 -> DXIL via HLSL)\n\n> **Errata #5**: O titulo entrega **microcodigo RDNA2**, nao DXIL. Nao existe \"remapear ISA\". O caminho correto e: **ISA RDNA2 -> IR (HLSL/DXIL) -> driver do PC** (conforme README do XCL)."
assert old in content, "old1 not found"
content = content.replace(old, new)

# Fix #6: CPU section title
old = "### 3.4 Tradutor de CPU/Scheduling (Zen2"
new = "### 3.4 Tradutor de CPU/Scheduling (Instrucoes exclusivas do Zen 2)\n\n> **Errata #6**: O codigo x64 do titulo roda **nativo** no PC. A \"traducao de CPU\" que realmente existe e a das instrucoes exclusivas do Zen 2 no Xeon (CLWB, CLZERO, MONITORX/MWAITX, RDPID, RDPRU, EXTRQ/INSERTQ)."
assert old in content, "old2 not found"
content = content.replace(old, new)

# Fix #9: XMem counts (search for the specific text)
old = "O jogo chama `XMemGetWorkingSetStatistics` 4 vezes por frame (pergunta pressão de memória)"
new = "Errata #9: sao **sitios de chamada estaticos** do scan de IAT, nao frequencia de execucao"
assert old in content, "old3 not found"
content = content.replace(old, new)

# Fix #10: XCL claims
old = "**Status**: ~60% de um jogo retail (provavelmente GTA VI), 100% dos shaders traduzem, 370+ testes."
new = "**Status**: ~60% estimado (README do XCL); 30 fps nos menus; ~5 fps no mundo 3D numa RTX 5090; \"cabe numa maquina de 32 GB\"; mundo incompleto. README nao nomeia o jogo. Corpus de shaders: 26.084 (nao 26.698)."
assert old in content, "old4 not found"
content = content.replace(old, new)

# Fix #2: Add note to header about target hardware
old = "> **Objetivo**: Camada de tradução 100% funcional"
new = "> **Objetivo**: Camada de traducao 100% funcional\n> **Errata #2**: O alvo e PC modesto (Xeon E5-2680 v4 + 16 GB DDR4 + RX 7600). Benchmarks de RTX 4080 sao ilustrativos."
assert old in content, "old5 not found"
content = content.replace(old, new)

with open(path, 'w', encoding='utf-8') as f:
    f.write(content)
print('Done')