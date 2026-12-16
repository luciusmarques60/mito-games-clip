param([switch]$Prepare)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
Set-Location -LiteralPath $root

function Refresh-Path {
    $machine = [Environment]::GetEnvironmentVariable('Path', 'Machine')
    $user = [Environment]::GetEnvironmentVariable('Path', 'User')
    $env:Path = "$env:USERPROFILE\.cargo\bin;$env:USERPROFILE\.deno\bin;$env:LOCALAPPDATA\Microsoft\WinGet\Links;$machine;$user;$env:Path"
}
function Run-Checked([string]$File, [string[]]$Arguments) {
    & $File @Arguments
    if ($LASTEXITCODE -ne 0) { throw "$File falhou (codigo $LASTEXITCODE)." }
}
function Has-Tool([string]$Name) { return [bool](Get-Command $Name -CommandType Application -ErrorAction SilentlyContinue) }
function Install-Package([string]$Id, [string[]]$Extra = @()) {
    Write-Host "Instalando $Id ..." -ForegroundColor Cyan
    Run-Checked -File 'winget.exe' -Arguments (@('install','--id',$Id,'--exact','--source','winget','--accept-package-agreements','--accept-source-agreements') + $Extra)
    Refresh-Path
}
function Has-Cpp {
    $vswhere = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio\Installer\vswhere.exe'
    if (!(Test-Path -LiteralPath $vswhere)) { return $false }
    $result = & $vswhere -latest -products '*' -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath
    return [bool]($result | Select-Object -First 1)
}
try {
    Refresh-Path
    if ($Prepare) {
        if (!(Has-Tool 'winget.exe')) { throw 'WinGet ausente. Instale/atualize App Installer na Microsoft Store ou use as instrucoes manuais do README.' }
        Write-Host 'Mito Games Clip - preparacao do ambiente Windows x64' -ForegroundColor Cyan
        Write-Host 'Serão instaladas dependencias ausentes. O Windows pode pedir permissao de administrador.'
        if (!(Has-Tool 'yt-dlp.exe')) { Install-Package 'yt-dlp.yt-dlp' }
        if (!(Has-Tool 'ffmpeg.exe') -or !(Has-Tool 'ffprobe.exe')) { Install-Package 'Gyan.FFmpeg' }
        if (!(Has-Tool 'deno.exe')) { Install-Package 'DenoLand.Deno' }
        if (!(Has-Cpp)) {
            Install-Package 'Microsoft.VisualStudio.2022.BuildTools' @('--override','--wait --passive --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended')
            if (!(Has-Cpp)) { throw 'Ferramentas C++ nao detectadas. Abra Visual Studio Installer, selecione Desktop development with C++ e Windows SDK, reinicie se necessario.' }
        }
        if (!(Has-Tool 'rustup.exe')) { Install-Package 'Rustlang.Rustup' }
    }
    Refresh-Path
    if (!(Has-Tool 'rustup.exe')) { throw 'Rustup nao encontrado. Execute Preparar-e-Compilar.bat ou instale em https://rustup.rs/.' }
    if (!(Has-Cpp)) { throw 'Visual Studio Build Tools C++ ausentes. Veja README.md.' }
    $toolchain = 'stable-x86_64-pc-windows-msvc'
    Run-Checked -File 'rustup.exe' -Arguments @('toolchain','install',$toolchain,'--profile','minimal')
    Write-Host 'Executando testes...' -ForegroundColor Cyan
    Run-Checked -File 'rustup.exe' -Arguments @('run',$toolchain,'cargo','test','--target','x86_64-pc-windows-msvc')
    Write-Host 'Compilando executavel otimizado...' -ForegroundColor Cyan
    Run-Checked -File 'rustup.exe' -Arguments @('run',$toolchain,'cargo','build','--release','--target','x86_64-pc-windows-msvc')
    $dist = Join-Path $root 'dist'
    New-Item -ItemType Directory -Path $dist -Force | Out-Null
    Copy-Item -LiteralPath (Join-Path $root 'installer\Componentes.ps1') -Destination $dist -Force
    Copy-Item -LiteralPath (Join-Path $root 'target\x86_64-pc-windows-msvc\release\mito-games-clip.exe') -Destination (Join-Path $dist 'MitoGamesClip.exe') -Force
    Write-Host "Pronto: $dist\MitoGamesClip.exe" -ForegroundColor Green
    if (!(Has-Tool 'yt-dlp.exe') -or !(Has-Tool 'ffmpeg.exe') -or !(Has-Tool 'ffprobe.exe')) { Write-Warning 'Dependencias de download ainda nao detectadas. Instale-as e abra novamente o programa.' }
    if (!(Has-Tool 'ffplay.exe')) { Write-Warning 'FFplay ausente. Para ouvir previas, instale Gyan.FFmpeg completo ou coloque ffplay.exe em dist\tools.' }
    exit 0
} catch {
    Write-Host "ERRO: $($_.Exception.Message)" -ForegroundColor Red
    exit 1
}
