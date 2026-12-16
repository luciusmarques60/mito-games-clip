@echo off
setlocal
cd /d "%~dp0"
powershell.exe -NoProfile -ExecutionPolicy Bypass -File "%~dp0scripts\Publish-GitHub.ps1"
set "rc=%errorlevel%"
echo.
if not "%rc%"=="0" echo Falhou. Veja a mensagem acima.
pause
exit /b %rc%
