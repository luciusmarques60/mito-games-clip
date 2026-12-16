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
function Get-Release([string]$Repo) {
    Invoke-RestMethod -UseBasicParsing -Headers $headers -Uri "https://api.github.com/repos/$Repo/releases/latest" -TimeoutSec 60
}
function Get-Asset($Release, [string]$Name) {
    $asset = @($Release.assets | Where-Object { $_.name -eq $Name })
    if ($asset.Count -ne 1) { throw "Arquivo oficial nao localizado: $Name" }
    $asset[0].browser_download_url
}
function Fetch([string]$Url, [string]$Path) {
    if (!$Url.StartsWith('https://')) { throw 'URL de dependencia nao HTTPS.' }
    Write-Host "Baixando $Url" -ForegroundColor Cyan
    Invoke-WebRequest -UseBasicParsing -Headers $headers -Uri $Url -OutFile $Path -TimeoutSec 1200
    if (!(Test-Path -LiteralPath $Path -PathType Leaf) -or (Get-Item -LiteralPath $Path).Length -eq 0) { throw "Download vazio: $Path" }
}
function Assert-Hash([string]$Path, [string]$Expected) {
    if ($Expected -notmatch '^[0-9a-fA-F]{64}$') { throw "SHA256 publicado invalido: $Path" }
    $actual = (Get-FileHash -LiteralPath $Path -Algorithm SHA256).Hash
    if ($actual -ne $Expected) { throw "SHA256 divergente: $Path. Nao sera empacotado." }
}
function Get-HashToken([string]$Path) {
    $match = [regex]::Match((Get-Content -LiteralPath $Path -Raw), '(?i)\b[0-9a-f]{64}\b')
    if (!$match.Success) { throw "SHA256 ausente em $Path" }
    $match.Value
}
function Find-OnlyFile([string]$Dir, [string]$Name) {
    $files = @(Get-ChildItem -LiteralPath $Dir -Recurse -File -Filter $Name | Where-Object { $_.Name -eq $Name })
    if ($files.Count -ne 1) { throw "Esperado exatamente um $Name em $Dir; encontrados $($files.Count)." }
    $files[0].FullName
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
$work = $null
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
    $work = Join-Path ([IO.Path]::GetTempPath()) ('Mito Games Clip-' + [guid]::NewGuid().ToString('N'))
    New-Item -ItemType Directory -Path $work | Out-Null
    $package = Join-Path $root 'package'
    # Only the dedicated generated staging directory is replaced.
    if (Test-Path -LiteralPath $package) {
        if ((Get-Item -LiteralPath $package -Force).Attributes -band [IO.FileAttributes]::ReparsePoint) { throw 'package e um link; remova-o manualmente.' }
        Remove-Item -LiteralPath $package -Recurse -Force
    }
    $tools = Join-Path $package 'tools'
    $licenses = Join-Path $package 'licenses'
    New-Item -ItemType Directory -Path $tools,$licenses -Force | Out-Null
    Copy-Item -LiteralPath $app -Destination (Join-Path $package 'MitoGamesClip.exe')
    Copy-Item -LiteralPath (Join-Path $root 'installer\assets\mito.ico') -Destination $package
    Copy-Item -LiteralPath (Join-Path $root 'installer\Atualizar-Motor.bat') -Destination $package
    Copy-Item -LiteralPath (Join-Path $root 'installer\Componentes.ps1') -Destination $package
    Copy-Item -LiteralPath (Join-Path $root 'installer\README-USUARIO.md') -Destination (Join-Path $package 'README.md')

    $yt = Get-Release 'yt-dlp/yt-dlp'
    $ytUrl = Get-Asset $yt 'yt-dlp.exe'
    $ytExe = Join-Path $tools 'yt-dlp.exe'
    $ytSums = Join-Path $work 'yt-sums.txt'
    Fetch (Get-Asset $yt 'SHA2-256SUMS') $ytSums
    $ytMatch = [regex]::Match((Get-Content -LiteralPath $ytSums -Raw), '(?im)^([a-f0-9]{64})\s+\*?yt-dlp\.exe\s*$')
    if (!$ytMatch.Success) { throw 'SHA256 de yt-dlp.exe nao encontrado.' }
    Fetch $ytUrl $ytExe
    Assert-Hash $ytExe $ytMatch.Groups[1].Value
    Fetch "https://raw.githubusercontent.com/yt-dlp/yt-dlp/$($yt.tag_name)/LICENSE" (Join-Path $licenses 'yt-dlp-LICENSE.txt')

    $ffUrl = 'https://www.gyan.dev/ffmpeg/builds/ffmpeg-release-essentials.zip'
    $ffZip = Join-Path $work 'ffmpeg.zip'
    $ffSum = Join-Path $work 'ffmpeg.sha256'
    Fetch "$ffUrl.sha256" $ffSum
    Fetch $ffUrl $ffZip
    Assert-Hash $ffZip (Get-HashToken $ffSum)
    $ffDir = Join-Path $work 'ffmpeg'
    Expand-Archive -LiteralPath $ffZip -DestinationPath $ffDir
    foreach ($name in @('ffmpeg.exe','ffprobe.exe','ffplay.exe')) {
        Copy-Item -LiteralPath (Find-OnlyFile $ffDir $name) -Destination $tools
    }
    $ffRoot = Get-ChildItem -LiteralPath $ffDir -Directory | Select-Object -First 1
    if (!$ffRoot) { throw 'Estrutura FFmpeg inesperada.' }
    $ffDocs = Join-Path $licenses 'ffmpeg'
    New-Item -ItemType Directory -Path $ffDocs -Force | Out-Null
    foreach ($doc in @(Get-ChildItem -LiteralPath $ffRoot.FullName -File | Where-Object { $_.Name -match '^(license|copying|readme|notice)' })) {
        Copy-Item -LiteralPath $doc.FullName -Destination $ffDocs
    }
    if (!(Get-ChildItem -LiteralPath $ffDocs -File | Where-Object { $_.Name -match '^(license|copying)' })) { throw 'Licenca FFmpeg ausente no pacote oficial.' }

    $deno = Get-Release 'denoland/deno'
    $denoName = 'deno-x86_64-pc-windows-msvc.zip'
    $denoUrl = Get-Asset $deno $denoName
    $denoZip = Join-Path $work 'deno.zip'
    $denoSum = Join-Path $work 'deno.sha256'
    Fetch (Get-Asset $deno "$denoName.sha256sum") $denoSum
    Fetch $denoUrl $denoZip
    Assert-Hash $denoZip (Get-HashToken $denoSum)
    $denoDir = Join-Path $work 'deno'
    Expand-Archive -LiteralPath $denoZip -DestinationPath $denoDir
    Copy-Item -LiteralPath (Find-OnlyFile $denoDir 'deno.exe') -Destination $tools
    Fetch "https://raw.githubusercontent.com/denoland/deno/$($deno.tag_name)/LICENSE.md" (Join-Path $licenses 'deno-LICENSE.md')

    foreach ($name in @('yt-dlp','ffmpeg','ffprobe','ffplay','deno')) {
        $tool = Join-Path $tools "$name.exe"
        Assert-X64PE $tool
        $versionFlag = if ($name -in @('yt-dlp','deno')) { '--version' } else { '-version' }
        Run-Checked $tool @($versionFlag) | Out-Host
    }
    $ffVersion = (& (Join-Path $tools 'ffmpeg.exe') -version | Select-Object -First 1)
    @(
      'Mito Games Clip - componentes externos (distribuidos sem modificacoes)',
      "yt-dlp: $($yt.tag_name) | $ytUrl", "Fonte: https://github.com/yt-dlp/yt-dlp/tree/$($yt.tag_name)",
      "Licencas de binarios: https://github.com/yt-dlp/yt-dlp/blob/$($yt.tag_name)/README.md#licensing",
      "FFmpeg: $ffVersion | $ffUrl", "Pacote: $($ffRoot.Name)", 'Fonte e informacoes do build: https://www.gyan.dev/ffmpeg/builds/ ; https://github.com/FFmpeg/FFmpeg ; https://github.com/GyanD/codexffmpeg',
      "Deno: $($deno.tag_name) | $denoUrl", "Fonte: https://github.com/denoland/deno/tree/$($deno.tag_name)",
      'Verifique as licencas e disponibilize o codigo-fonte correspondente exigido antes de redistribuir os binarios. Os links nao substituem todas as obrigacoes de licenca.',
      '', 'SHA256 dos executaveis empacotados:'
    ) + @(Get-ChildItem -LiteralPath $tools -File | ForEach-Object { "{0}  {1}" -f (Get-FileHash -LiteralPath $_.FullName -Algorithm SHA256).Hash, $_.Name }) | Set-Content -LiteralPath (Join-Path $package 'DEPENDENCIAS.txt') -Encoding UTF8
    $release = Join-Path $root 'release'
    New-Item -ItemType Directory -Path $release -Force | Out-Null
    $setup = Join-Path $release 'MitoGamesClip_Setup_Offline.exe'
    if (Test-Path -LiteralPath $setup) { Remove-Item -LiteralPath $setup -Force }
    Run-Checked $iscc @((Join-Path $root 'installer\MitoGamesClip-Offline.iss'))
    if (!(Test-Path -LiteralPath $setup -PathType Leaf)) { throw 'ISCC nao gerou MitoGamesClip_Setup_Offline.exe.' }
    $portable = Join-Path $release 'MitoGamesClip_Portable_Offline.zip'
    Compress-Archive -Path (Join-Path $package '*') -DestinationPath $portable -Force
    foreach ($file in @($setup,$portable)) {
        $hash = (Get-FileHash -LiteralPath $file -Algorithm SHA256).Hash
        "$hash  $([IO.Path]::GetFileName($file))" | Set-Content -LiteralPath "$file.sha256" -Encoding ASCII
    }
    Write-Host "Pronto: $setup" -ForegroundColor Green
    Write-Host "Versao portatil: $portable" -ForegroundColor Green
    exit 0
} catch {
    Write-Host "ERRO: $($_.Exception.Message)" -ForegroundColor Red
    exit 1
} finally {
    if ($work -and (Test-Path -LiteralPath $work)) { Remove-Item -LiteralPath $work -Recurse -Force -ErrorAction SilentlyContinue }
}
