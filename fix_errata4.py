path = r'D:\GTA6\XSTL-REFERENCIA.md'
with open(path, 'r', encoding='utf-8', errors='replace') as f:
    content = f.read()

# Fix #7: Hook de API
old = "| Hook de API | MinHook/Detours | Intercepta D3D12/Xbox |"
new = "| HLE (High-Level Emulation) | Implementa DLLs de console (kernelx, XGameRuntime, d3d12_xs) | O titulo importa as DLLs de console diretamente; o runtime implementa essas DLLs/exports (errata #7) |"
assert old in content, "old2 not found"
content = content.replace(old, new)

# Fix #4: PE sections (try simpler search)
old = ".retplne"
# Just check if the section is there
if "relocation table (Xbox-specific relocations)" in content:
    content = content.replace(
        "- `.retplne` — Relocation table (Xbox-specific relocations)",
        "- `.retplne` — Metadados de retpoline/Import Call Optimization (magic `RetpolineV1`); relocações ficam em `.reloc`"
    )
    content = content.replace(
        "- `.voltbl` — Voltage table (power management)",
        "- `.voltbl` — Metadados de acesso volatile do MSVC (VolatileMetadata)"
    )
    content = content.replace(
        "- `.pdata` — Exception handling (funções com AVX-512)",
        "- `.pdata` — Tabela de funções/unwind x64 (Zen 2 não tem AVX-512)"
    )
    print("PE sections fixed")

# Fix #14: duplicate note
old = "### 12.3 Subsistemas Identificados no game_scarlett_master.exe"
new = "### 12.3 Subsistemas Identificados no game_scarlett_master.exe\n\n> **Errata #14**: Tabela de DLLs e seções PE já aparece em §2.1. O exe importa 68 DLLs, das quais 14 são de console."
assert old in content, "old3 not found"
content = content.replace(old, new)

with open(path, 'w', encoding='utf-8') as f:
    f.write(content)
print('Done')