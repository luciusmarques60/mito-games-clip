param([ValidateSet('prepare','linux','appimage','android')][string]$Mode='linux')
$ErrorActionPreference='Stop'
$root=Split-Path -Parent $PSScriptRoot
try {
  if (!(Get-Command wsl.exe -ErrorAction SilentlyContinue)) { throw 'WSL ausente. Execute Preparar-WSL.bat como administrador.' }
  $distro='Ubuntu-22.04'
  $path=(& wsl.exe -d $distro -- wslpath -a $root | Out-String).Trim()
  if ($LASTEXITCODE -ne 0 -or !$path.StartsWith('/')) { throw 'Abra Ubuntu 22.04 uma vez e configure seu usuario; execute Preparar-WSL.bat se necessario.' }
  & wsl.exe -d $distro -- bash "$path/linux/wsl-build.sh" $path $Mode
  if ($LASTEXITCODE -ne 0) { throw 'A compilacao no WSL falhou. Consulte a saida acima.' }
  Write-Host "Concluido. Arquivos em $root\release" -ForegroundColor Green
} catch { Write-Host "ERRO: $($_.Exception.Message)" -ForegroundColor Red; exit 1 }
