@echo off
wsl --install -d Ubuntu-22.04
if errorlevel 1 echo Verifique se WSL ja esta instalado com wsl -l -v.
echo Abra Ubuntu 22.04 no menu Iniciar e crie usuario e senha. Reinicie se solicitado.
pause
