@echo off
cd /d "%~dp0"
call Gerar-Instalador.bat
if errorlevel 1 exit /b 1
call Gerar-AppImage.bat
if errorlevel 1 exit /b 1
call Gerar-APK.bat
exit /b %ERRORLEVEL%
