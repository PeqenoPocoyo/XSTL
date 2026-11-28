path = r'D:\GTA6\XSTL-REFERENCIA.md'
with open(path, 'r', encoding='utf-8', errors='replace') as f:
    content = f.read()

# Fix #4: PE sections description
old = "**Seções PE proprietárias do exe (Scarlett-specific)**:\n- `.retplne` — Relocation table (Xbox-specific relocations)\n- `.voltbl` — Voltage table (power management)\n- `.xbld` — Xbox build info (metadata de build)\n- `.pdata` — Exception handling (funções com AVX-512)"
new = "**Seções PE (Scarlett-specific)** (errata #4):\n- `.retplne` — Metadados de retpoline/Import Call Optimization (magic `RetpolineV1`); relocações ficam em `.reloc`\n- `.voltbl` — Metadados de acesso volatile do MSVC (VolatileMetadata); não é \"voltage table\"\n- `.xbld` — Xbox build info (metadata de build)\n- `.pdata` — Tabela de funções/unwind x64 (não AVX-512; Zen 2 não tem AVX-512)"
assert old in content, "old1 not found"
content = content.replace(old, new)

# Fix #7: Hook de API
old = "**Hook de API** | MinHook/Detours | Intercepta D3D12/Xbox"
new = "**HLE (High-Level Emulation)** | Implementa DLLs de console (kernelx, XGameRuntime, d3d12_xs) | O título importa as DLLs de console diretamente; o runtime implementa essas DLLs/exports e o loader resolve a IAT (errata #7)"
assert old in content, "old2 not found"
content = content.replace(old, new)

# Fix #14: Remove duplicate DLL table (second occurrence in 12.3)
# Just add a note
old = "### 12.3 Subsistemas Identificados no game_scarlett_master.exe"
new = "### 12.3 Subsistemas Identificados no game_scarlett_master.exe\n\n> **Errata #14**: A tabela de DLLs e seções PE já aparece em §2.1. Esta seção é duplicada. O exe importa 68 DLLs, das quais 14 são de console."
assert old in content, "old3 not found"
content = content.replace(old, new)

with open(path, 'w', encoding='utf-8') as f:
    f.write(content)
print('Done')