@echo off
setlocal
cd /d "%~dp0"
where gh.exe >nul 2>&1
if errorlevel 1 set "PATH=%PATH%;%ProgramFiles%\GitHub CLI"
gh repo view --web
if errorlevel 1 (
 echo Execute Publicar-No-GitHub.bat primeiro ou abra seu repositorio pelo navegador.
 pause
 exit /b 1
)
echo Abra a aba Actions e selecione Compilar Mito Games Clip.
pause
