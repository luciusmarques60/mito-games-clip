param([switch]$Update)
$ErrorActionPreference = 'Stop'
$host.UI.RawUI.WindowTitle = 'Mito Games Clip | Componentes multimidia'
function Refresh-Path {
    $env:Path = "$PSScriptRoot\tools;$PSScriptRoot;$env:LOCALAPPDATA\Microsoft\WinGet\Links;$env:LOCALAPPDATA\Microsoft\WindowsApps;$env:USERPROFILE\.deno\bin;" + [Environment]::GetEnvironmentVariable('Path','Machine') + ';' + [Environment]::GetEnvironmentVariable('Path','User') + ';' + $env:Path
}
function Has([string]$Name) { return [bool](Get-Command $Name -CommandType Application -ErrorAction SilentlyContinue) }
function Install([string]$Id) {
    Write-Host "Instalando $Id via WinGet (fonte oficial de pacotes)..." -ForegroundColor Cyan
    & winget.exe install --id $Id --exact --source winget --accept-package-agreements --accept-source-agreements
    if ($LASTEXITCODE -ne 0) { Write-Warning "WinGet retornou $LASTEXITCODE para $Id. Verificando arquivos instalados." }
    Refresh-Path
}
try {
    Refresh-Path
    if ($Update -and (Test-Path -LiteralPath "$PSScriptRoot\tools\yt-dlp.exe")) {
        & "$PSScriptRoot\tools\yt-dlp.exe" -U
        if ($LASTEXITCODE -ne 0) { throw 'Atualizacao do yt-dlp local falhou.' }
    } elseif ($Update -and (Has 'yt-dlp.exe')) {
        if (!(Has 'winget.exe')) { throw 'WinGet ausente. Atualize o yt-dlp pela sua fonte original.' }
        & winget.exe upgrade --id yt-dlp.yt-dlp --exact --source winget --accept-package-agreements --accept-source-agreements
        if ($LASTEXITCODE -ne 0) { Write-Warning "Atualizacao retornou $LASTEXITCODE. Consulte as mensagens do WinGet."; exit 1 }
    }
    if (!(Has 'yt-dlp.exe') -or !(Has 'ffmpeg.exe') -or !(Has 'ffprobe.exe') -or !(Has 'ffplay.exe') -or !(Has 'deno.exe')) {
        if (!(Has 'winget.exe')) { throw 'WinGet ausente. Instale App Installer pela Microsoft Store ou use a edicao offline.' }
        if (!(Has 'yt-dlp.exe')) { Install 'yt-dlp.yt-dlp' }
        if (!(Has 'ffmpeg.exe') -or !(Has 'ffprobe.exe') -or !(Has 'ffplay.exe')) { Install 'Gyan.FFmpeg' }
        if (!(Has 'deno.exe')) { Install 'DenoLand.Deno' }
    }
    $missing = @(@('yt-dlp.exe','ffmpeg.exe','ffprobe.exe','ffplay.exe','deno.exe') | Where-Object { !(Has $_) })
    if ($missing.Count -gt 0) { throw ('Componentes nao detectados: ' + ($missing -join ', ') + '. Reinicie o Mito Games Clip ou consulte o manual.') }
    Write-Host 'Componentes detectados. Pronto!' -ForegroundColor Green
    exit 0
} catch { Write-Host "ERRO: $($_.Exception.Message)" -ForegroundColor Red; Start-Sleep -Seconds 4; exit 1 }
