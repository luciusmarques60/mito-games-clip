$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
Set-Location -LiteralPath $root
function Run-Checked([string]$Exe, [string[]]$ArgsList) {
    & $Exe @ArgsList
    if ($LASTEXITCODE -ne 0) { throw "$Exe falhou (codigo $LASTEXITCODE)." }
}
function Refresh-Path {
    $env:Path = "$env:Path;" + [Environment]::GetEnvironmentVariable('Path','Machine') + ';' + [Environment]::GetEnvironmentVariable('Path','User') + ";$env:ProgramFiles\Git\cmd;$env:ProgramFiles\GitHub CLI;$env:LOCALAPPDATA\Microsoft\WinGet\Links"
}
try {
    Refresh-Path
    foreach ($tool in @(@{Exe='git.exe'; Id='Git.Git'}, @{Exe='gh.exe'; Id='GitHub.cli'})) {
        if (!(Get-Command $tool.Exe -ErrorAction SilentlyContinue)) {
            if (!(Get-Command winget.exe -ErrorAction SilentlyContinue)) { throw 'Instale Git e GitHub CLI em https://git-scm.com/download/win e https://cli.github.com/.' }
            if ((Read-Host "Instalar $($tool.Id) pelo WinGet? [S/N]") -notmatch '^[sS]$') { throw 'Instalacao cancelada.' }
            Run-Checked 'winget.exe' @('install','--id',$tool.Id,'--exact','--source','winget','--accept-package-agreements','--accept-source-agreements')
            Refresh-Path
            if (!(Get-Command $tool.Exe -ErrorAction SilentlyContinue)) { throw 'Feche e execute o BAT novamente para atualizar PATH.' }
        }
    }
    & gh auth status --hostname github.com
    if ($LASTEXITCODE -ne 0) { Run-Checked 'gh' @('auth','login','--hostname','github.com','--git-protocol','https','--web') }
    Run-Checked 'gh' @('auth','setup-git','--hostname','github.com')
    $login = (& gh api user --jq '.login')
    if ($LASTEXITCODE -ne 0 -or !$login) { throw 'Nao foi possivel identificar a conta GitHub.' }
    $uid = (& gh api user --jq '.id')
    if ($LASTEXITCODE -ne 0 -or !$uid) { throw 'Nao foi possivel identificar a conta GitHub.' }
    $remote = $null
    if (Test-Path -LiteralPath (Join-Path $root '.git')) {
        $remote = (& git remote get-url origin 2>$null)
        if ($LASTEXITCODE -ne 0) { $remote = $null }
    }
    if ($remote) {
        throw 'Este projeto ja possui remote origin. Para atualizar, use git status, git add/commit e git push manualmente. Abra Actions no repositorio existente.'
    }
    $name = Read-Host 'Nome do novo repositorio [mito-games-clip]'
    if (!$name) { $name = 'mito-games-clip' }
    if ($name -notmatch '^[A-Za-z0-9][A-Za-z0-9_.-]{0,99}$') { throw 'Nome invalido.' }
    $repo = "$login/$name"
    Write-Host "Destino: https://github.com/$repo"
    Write-Host 'Privado: so voce e colaboradores. Publico: qualquer pessoa ve o codigo e arquivos enviados.'
    $visibility = '--private'
    if ((Read-Host 'Digite PUBLICO para publicar o codigo; Enter para manter PRIVADO') -ceq 'PUBLICO') { $visibility = '--public' }
    Write-Host "Visibilidade: $visibility. Somente arquivos do projeto serao enviados; revise a pasta antes de continuar."
    if ((Read-Host 'Confirma criar repositorio e enviar codigo? [S/N]') -notmatch '^[sS]$') { throw 'Envio cancelado.' }
    if (!(Test-Path -LiteralPath (Join-Path $root '.git'))) { Run-Checked 'git' @('init','-b','main') }
    Run-Checked 'git' @('config','--local','user.name',$login)
    Run-Checked 'git' @('config','--local','user.email',"$uid+$login@users.noreply.github.com")
    # Explicit project allowlist: do not include arbitrary files in the root.
    $paths = @('.github','.gitignore','Cargo.toml','build.rs','src','ui','installer','linux','android','scripts','README.md','INSTALADOR.md','GITHUB-ACTIONS.md','Publicar-No-GitHub.bat','Abrir-Compilacao-Na-Nuvem.bat')
    $paths += @(Get-ChildItem -File -Filter '*.bat' | ForEach-Object { $_.Name })
    $paths = @($paths | Sort-Object -Unique)
    Run-Checked 'git' (@('add','--') + $paths)
    $staged = @(& git diff --cached --name-only)
    if ($LASTEXITCODE -ne 0) { throw 'Nao foi possivel verificar arquivos.' }
    if ($staged | Where-Object { $_ -match '(?i)(^|/)(\.env[^/]*|[^/]+\.(p12|pfx|jks|keystore|pem|key|pass))$' }) { throw 'Possivel arquivo de chave detectado. Nao envie chaves.' }
    Run-Checked 'git' @('status','--short')
    if ((Read-Host 'Revise a lista acima. Confirmar commit e upload? [S/N]') -notmatch '^[sS]$') { throw 'Envio cancelado.' }
    Run-Checked 'git' @('commit','-m','Mito Games Clip 5.0 - compilacao na nuvem')
    Run-Checked 'gh' @('repo','create',$repo,$visibility,'--source=.','--remote=origin','--push')
    Write-Host "Repositorio criado: https://github.com/$repo" -ForegroundColor Green
    Start-Process "https://github.com/$repo/actions"
    Write-Host 'Abra Compilar Mito Games Clip > Run workflow. Escolha a plataforma e inicie.'
    exit 0
} catch { Write-Host "ERRO: $($_.Exception.Message)" -ForegroundColor Red; exit 1 }
