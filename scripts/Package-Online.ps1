param([switch]$UseExistingExe)
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
$root = Split-Path -Parent $PSScriptRoot
Set-Location -LiteralPath $root
$headers = @{ 'User-Agent' = 'Mito Games Clip-Packager/5.0' }

function Find-Iscc {
    $cmd = Get-Command ISCC.exe -CommandType Application -ErrorAction SilentlyContinue
    if ($cmd) { return $cmd.Source }
    foreach ($base in @($env:LOCALAPPDATA, $env:ProgramFiles, ${env:ProgramFiles(x86)})) {
        if (!$base) { continue }
        foreach ($suffix in @('Inno Setup 6\ISCC.exe','Inno Setup 7\ISCC.exe','Programs\Inno Setup 6\ISCC.exe','Programs\Inno Setup 7\ISCC.exe')) {
            $candidate = Join-Path $base $suffix
            if (Test-Path -LiteralPath $candidate -PathType Leaf) { return $candidate }
        }
    }
    foreach ($key in @('HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*','HKLM:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*','HKLM:\Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\*')) {
        foreach ($entry in @(Get-ItemProperty $key -ErrorAction SilentlyContinue | Where-Object { $_.DisplayName -like 'Inno Setup*' })) {
            if ($entry.InstallLocation) {
                $candidate = Join-Path $entry.InstallLocation 'ISCC.exe'
                if (Test-Path -LiteralPath $candidate -PathType Leaf) { return $candidate }
            }
        }
    }
}
function Run-Checked([string]$File, [string[]]$Arguments) {
    & $File @Arguments
    if ($LASTEXITCODE -ne 0) { throw "$File falhou (codigo $LASTEXITCODE)." }
}
function Assert-X64PE([string]$Path) {
    $stream = [IO.File]::OpenRead($Path)
    $reader = New-Object IO.BinaryReader($stream)
    try {
        if ($stream.Length -lt 64 -or $reader.ReadUInt16() -ne 0x5A4D) { throw "EXE invalido: $Path" }
        $stream.Position = 60
        $offset = $reader.ReadInt32()
        if ($offset -lt 64 -or $offset -gt ($stream.Length - 6)) { throw "Cabecalho PE invalido: $Path" }
        $stream.Position = $offset
        if ($reader.ReadUInt32() -ne 0x4550 -or $reader.ReadUInt16() -ne 0x8664) { throw "EXE nao e Windows x64: $Path" }
    } finally { $reader.Dispose() }
}
try {
    if (![Environment]::Is64BitOperatingSystem -or $env:OS -ne 'Windows_NT') { throw 'Execute em Windows x64.' }
    $iscc = Find-Iscc
    if (!$iscc) {
        if (!(Get-Command winget.exe -ErrorAction SilentlyContinue)) { throw 'Instale Inno Setup 6.3+ em https://jrsoftware.org/isdl.php e execute novamente.' }
        Run-Checked 'winget.exe' @('install','--id','JRSoftware.InnoSetup','--exact','--source','winget','--accept-package-agreements','--accept-source-agreements')
        $iscc = Find-Iscc
        if (!$iscc) { throw 'ISCC.exe nao localizado. Instale Inno Setup 6.3+ e execute novamente.' }
    }
    $app = Join-Path $root 'dist\MitoGamesClip.exe'
    if (!$UseExistingExe) {
        Write-Host 'Compilando Mito Games Clip e executando testes Rust...' -ForegroundColor Cyan
        # Static MSVC CRT reduces dependency on separately installed VC++ runtime.
        $oldFlags = $env:RUSTFLAGS
        try {
            $env:RUSTFLAGS = (($oldFlags + ' -C target-feature=+crt-static').Trim())
            Run-Checked 'powershell.exe' @('-NoProfile','-ExecutionPolicy','Bypass','-File',(Join-Path $PSScriptRoot 'Build.ps1'))
        } finally { $env:RUSTFLAGS = $oldFlags }
    } else { Write-Warning 'Usando EXE existente sem recompilar. Verifique a origem, versao e runtime VC++.' }
    if (!(Test-Path -LiteralPath $app -PathType Leaf)) { throw 'dist\MitoGamesClip.exe nao encontrado. Execute Preparar-e-Compilar.bat.' }
    Assert-X64PE $app
    $package = Join-Path $root 'package-online'
    if (Test-Path -LiteralPath $package) {
        if ((Get-Item -LiteralPath $package -Force).Attributes -band [IO.FileAttributes]::ReparsePoint) { throw 'package-online e um link; remova-o manualmente.' }
        Remove-Item -LiteralPath $package -Recurse -Force
    }
    New-Item -ItemType Directory -Path $package -Force | Out-Null
    Copy-Item -LiteralPath $app -Destination (Join-Path $package 'MitoGamesClip.exe')
    Copy-Item -LiteralPath (Join-Path $root 'installer\assets\mito.ico') -Destination $package
    foreach ($name in @('Componentes.ps1','Atualizar-Motor.bat')) { Copy-Item -LiteralPath (Join-Path $root "installer\$name") -Destination $package }
    Copy-Item -LiteralPath (Join-Path $root 'installer\README-USUARIO.md') -Destination (Join-Path $package 'README.md')
    $release = Join-Path $root 'release'
    New-Item -ItemType Directory -Path $release -Force | Out-Null
    $setup = Join-Path $release 'MitoGamesClip_Setup_Online.exe'
    if (Test-Path -LiteralPath $setup) { Remove-Item -LiteralPath $setup -Force }
    Run-Checked $iscc @((Join-Path $root 'installer\MitoGamesClip.iss'))
    if (!(Test-Path -LiteralPath $setup -PathType Leaf)) { throw 'ISCC nao gerou o instalador online.' }
    $portable = Join-Path $release 'MitoGamesClip_Portable_Online.zip'
    Compress-Archive -Path (Join-Path $package '*') -DestinationPath $portable -Force
    foreach ($file in @($setup,$portable)) {
        $hash = (Get-FileHash -LiteralPath $file -Algorithm SHA256).Hash
        "$hash  $([IO.Path]::GetFileName($file))" | Set-Content -LiteralPath "$file.sha256" -Encoding ASCII
        Write-Host ("{0} - {1:N2} MB" -f $file, ((Get-Item -LiteralPath $file).Length / 1MB)) -ForegroundColor Green
    }
    exit 0
} catch { Write-Host "ERRO: $($_.Exception.Message)" -ForegroundColor Red; exit 1 }
