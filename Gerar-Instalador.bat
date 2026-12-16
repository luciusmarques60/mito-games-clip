@echo off
setlocal
cd /d "%~dp0"
powershell.exe -NoProfile -ExecutionPolicy Bypass -File "%~dp0scripts\Package-Online.ps1"
set "RC=%ERRORLEVEL%"
echo.
if not "%RC%"=="0" echo Falha. Consulte as mensagens acima e o arquivo INSTALADOR.md.
pause
exit /b %RC%
