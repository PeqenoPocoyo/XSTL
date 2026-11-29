# precompile-loop.ps1 (v2) - orquestrador do "xstl pso-precompile" que sobrevive a crashes do driver.
#
# O problema: alguns pipelines gigantes fazem o compilador do driver da AMD dar
# "LLVM ERROR: out of memory", e o processo inteiro cai. A v1 refazia TUDO a cada crash (~3 min).
#
# O que a v2 usa, tudo ja existente no xstl (nada de Rust novo):
#   * --only cs ................ so os programas de compute (pula os 23 mil graficos): arranque rapido
#   * XSTL_PRECOMPILE_SLICE=i/N  cada processo cuida de 1/N dos registros: um crash so refaz uma fatia
#   * XSTL_PIPELINE_MAX_KB ..... teto de tamanho do DXIL entregue ao driver
#   * .pso.claim ............... o xstl deixa o claim do pipeline que crashou e o pula depois
#
# FASE 1: teto de 1 MiB. Constroi o grosso (pipelines pequenos/medios, pouca memoria) rapido e seguro.
# FASE 2: teto de 8 MiB. Sobram so os grandes: 1 compile por vez, vigia de RAM, reinicia a fatia
#         a cada crash; os que crasham ficam como "venenosos" (claim mantido fresco para o xstl pular).
#
# Seguro: nao apaga nada. Unica alteracao: renova a data dos .claim. Cache/progresso sao do xstl.
# Uso: powershell -ExecutionPolicy Bypass -File D:\XSTL\tools\precompile-loop.ps1

param(
  [string]$Exe        = 'D:\XSTL\target\release\xstl.exe',
  [string]$Game       = 'D:\GTA6',
  [int]$Slices1       = 8,      # fase 1: fatias
  [int]$Threads1      = 2,      # fase 1: compiles do driver ao mesmo tempo
  [int]$Cap1Kb        = 1024,   # fase 1: teto de DXIL (KiB)
  [double]$MinFree1   = 3.0,    # fase 1: RAM fisica livre minima (GB)
  [int]$Slices2       = 16,     # fase 2: fatias
  [int]$Cap2Kb        = 8192,   # fase 2: teto de DXIL (KiB); acima disso fica para o runtime
  [double]$MinFree2   = 2.0,    # fase 2: RAM fisica livre minima (GB)
  [int]$MaxRestarts   = 12,     # reinicios por fatia
  [int]$ChildMinutes  = 25,     # tempo maximo de um processo filho
  [int]$GraceSec      = 40,     # nos primeiros segundos o filho carrega o shaders.rpf: so vale o piso abaixo
  [double]$FloorGb    = 1.0     # piso absoluto de RAM disponivel (GB), vale sempre
)

$drv  = Join-Path $env:LOCALAPPDATA 'xstl\dxil\driver'
$logd = Join-Path $env:LOCALAPPDATA 'xstl\precompile-loop'
New-Item -ItemType Directory -Force $logd | Out-Null
$env:XSTL_DXC_THREADS = '2'

function Get-PsoCount   { @(Get-ChildItem $drv -Filter *.pso   -ErrorAction SilentlyContinue).Count }
function Get-ClaimFiles { @(Get-ChildItem $drv -Filter *.claim -ErrorAction SilentlyContinue) }
function Touch-Claims   { foreach ($c in Get-ClaimFiles) { try { $c.LastWriteTime = Get-Date } catch {} } }
# RAM DISPONIVEL de verdade (livre + cache/standby), a mesma do Gerenciador de Tarefas, em GB.
# (FreePhysicalMemory so conta a livre pura e dava alarme falso logo apos o xstl ler o shaders.rpf.)
function Get-AvailGb {
  try { return (Get-CimInstance Win32_PerfFormattedData_PerfOS_Memory).AvailableMBytes / 1024 }
  catch { return (Get-CimInstance Win32_OperatingSystem).FreePhysicalMemory / 1MB }
}

# Roda UMA fatia ate terminar sem crash (ou esgotar os reinicios).
function Invoke-Slice {
  param([string]$Tag, [int]$Index, [int]$Count, [int]$Threads, [int]$CapKb, [double]$MinFree)
  for ($try = 1; $try -le $MaxRestarts; $try++) {
    Touch-Claims
    $env:XSTL_PRECOMPILE_SLICE = "$Index/$Count"
    $env:XSTL_PIPELINE_MAX_KB  = "$CapKb"
    $env:XSTL_PIPELINE_THREADS = "$Threads"
    $out = Join-Path $logd ('{0}-s{1:D2}-t{2:D2}.out.txt' -f $Tag, $Index, $try)
    $err = Join-Path $logd ('{0}-s{1:D2}-t{2:D2}.err.txt' -f $Tag, $Index, $try)
    $psoBefore = Get-PsoCount; $claimBefore = (Get-ClaimFiles).Count
    $claimNamesBefore = @(Get-ClaimFiles | ForEach-Object { $_.Name })
    $startAvail = Get-AvailGb
    $startTime  = Get-Date
    $p = Start-Process -FilePath $Exe -ArgumentList @('pso-precompile', $Game, '--only', 'cs', '--threads', "$Threads") `
          -NoNewWindow -PassThru -RedirectStandardOutput $out -RedirectStandardError $err
    $why = ''
    $deadline = (Get-Date).AddMinutes($ChildMinutes)
    while (-not $p.HasExited) {
      $free = Get-AvailGb
      $limit = if (((Get-Date) - $startTime).TotalSeconds -lt $GraceSec) { $FloorGb } else { $MinFree }
      if ($free -lt $limit)          { $why = ('RAM disponivel {0:N1} GB' -f $free); try { $p.Kill() } catch {}; break }
      if ((Get-Date) -gt $deadline)  { $why = 'tempo esgotado';                 try { $p.Kill() } catch {}; break }
      Start-Sleep -Seconds 2
    }
    $p.WaitForExit()
    if ($why -like 'RAM*') {
      # morte por falta de RAM: os claims novos sao de pipelines inocentes que estavam em andamento
      foreach ($c in Get-ClaimFiles) { if ($claimNamesBefore -notcontains $c.Name) { try { Remove-Item $c.FullName -Force } catch {} } }
    }
    $text = ''
    foreach ($f in @($out, $err)) { if (Test-Path $f) { $text += (Get-Content $f -Raw -ErrorAction SilentlyContinue) } }
    $crash = ($why -ne '') -or ($text -match 'LLVM ERROR') -or ($text -match 'Allocation failed')
    $done  = ($text -match 'pipelines loaded from the driver cache') -and (-not $crash)
    $made = ''; if ($text -match 'pipelines made on the GPU (\d+), refused (\d+)') { $made = ('feitos {0}, recusados {1}' -f $Matches[1], $Matches[2]) }
    $capped = ''; if ($text -match 'left to the runtime: (\d+)') { $capped = (', acima do teto: {0}' -f $Matches[1]) }
    Write-Host ('[{0}] {1} fatia {2}/{3} tentativa {4}: +{5} .pso, claims {6}->{7}, RAM ao iniciar {8:N1} GB {9}{10}{11}' -f `
      (Get-Date -Format HH:mm:ss), $Tag, $Index, $Count, $try, ((Get-PsoCount) - $psoBefore), $claimBefore, (Get-ClaimFiles).Count, $startAvail, `
      $(if ($crash) { 'CRASH(' + $why + ') ' } else { 'ok ' }), $made, $capped)
    if ($done) { return $true }
    Start-Sleep -Seconds 2
  }
  Write-Host ('  fatia {0}/{1}: reinicios esgotados' -f $Index, $Count)
  return $false
}

$t0 = Get-Date
Write-Host ('Inicio: {0} .pso, {1} claims, RAM disponivel {2:N1} GB' -f (Get-PsoCount), (Get-ClaimFiles).Count, (Get-AvailGb))
# Claims pequenos (< 1 MiB de DXIL) sao quase certamente de pipelines inocentes mortos junto com um
# vizinho gigante (vigia de RAM). Apaga so esses, para serem tentados de novo. Os grandes ficam.
foreach ($c in Get-ClaimFiles) {
  $parts = $c.Name -split '-'
  if ($parts.Count -ge 3) { try { if ([Convert]::ToInt64($parts[1], 16) -lt 1048576) { Remove-Item $c.FullName -Force; Write-Host ('  claim pequeno removido: ' + $c.Name) } } catch {} }
}

Write-Host "`n=== FASE 1: pipelines ate $Cap1Kb KiB de DXIL ($Slices1 fatias, $Threads1 compiles ao mesmo tempo) ==="
for ($i = 0; $i -lt $Slices1; $i++) { [void](Invoke-Slice -Tag 'f1' -Index $i -Count $Slices1 -Threads $Threads1 -CapKb $Cap1Kb -MinFree $MinFree1) }

Write-Host "`n=== FASE 2: pipelines grandes ate $Cap2Kb KiB ($Slices2 fatias, 1 compile por vez) ==="
for ($i = 0; $i -lt $Slices2; $i++) { [void](Invoke-Slice -Tag 'f2' -Index $i -Count $Slices2 -Threads 1 -CapKb $Cap2Kb -MinFree $MinFree2) }

Remove-Item Env:\XSTL_PRECOMPILE_SLICE -ErrorAction SilentlyContinue

Write-Host ''
Write-Host ('Tempo total: {0:N0} min. Total de .pso: {1}' -f ((Get-Date) - $t0).TotalMinutes, (Get-PsoCount))
$claims = Get-ClaimFiles
Write-Host ('Pipelines NAO construidos (claims restantes): {0}' -f $claims.Count)
$lines = @()
foreach ($c in ($claims | Sort-Object Name)) {
  # nome: <hash>-<tamanho do DXIL em hex>-<n>.pso.claim
  $parts = $c.Name -split '-'
  $kb = ''
  if ($parts.Count -ge 3) { try { $kb = '{0:N0} KB de DXIL' -f ([Convert]::ToInt64($parts[1], 16) / 1KB) } catch {} }
  $lines += ('{0}   {1}' -f $c.Name, $kb)
}
$lines | ForEach-Object { Write-Host ('  ' + $_) }
$lines | Set-Content (Join-Path $logd 'venenosos.txt')
Write-Host ('Lista salva em ' + (Join-Path $logd 'venenosos.txt'))
Write-Host 'Para tentar os venenosos de novo depois: apague os *.claim em xstl\dxil\driver (so os claims) e rode outra vez.'
