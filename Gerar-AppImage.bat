@echo off
cd /d "%~dp0"
powershell.exe -NoProfile -ExecutionPolicy Bypass -File "%~dp0scripts\WSL.ps1" -Mode appimage
set "RC=%ERRORLEVEL%"
pause
exit /b %RC%
