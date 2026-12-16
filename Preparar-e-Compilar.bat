@echo off
setlocal
cd /d "%~dp0"
powershell.exe -NoProfile -ExecutionPolicy Bypass -File "%~dp0scripts\Build.ps1" -Prepare
set "RC=%ERRORLEVEL%"
echo.
if not "%RC%"=="0" echo Falha. Consulte as mensagens acima e o README.md.
pause
exit /b %RC%
