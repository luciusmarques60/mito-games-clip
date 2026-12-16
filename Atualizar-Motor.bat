@echo off
setlocal
powershell.exe -NoProfile -ExecutionPolicy Bypass -File "%~dp0installer\Componentes.ps1" -Update
set "RC=%ERRORLEVEL%"
pause
exit /b %RC%
