@echo off
rem Abre o Horizon Launcher com o Ferrugem, para uma pessoa jogar. Basta dois cliques neste arquivo.
rem Usa so a pasta .runtime deste projeto: os mundos e as contas de outro Horizon nao sao tocados.
rem Na primeira vez o launcher pede a conta da Microsoft que tem o Minecraft: Java Edition.
setlocal
set "HORIZON_LAUNCHER_HOME=%~dp0.runtime\launcher"
set "HORIZON_HOME=%~dp0.runtime\game"
set "LAUNCHER=%LOCALAPPDATA%\Programs\Horizon Launcher\horizon-launcher.exe"
if not exist "%LAUNCHER%" (
  echo Horizon Launcher nao encontrado. Instale por https://playhorizon.dev e tente de novo.
  pause
  exit /b 1
)
if not exist "%HORIZON_LAUNCHER_HOME%\versions\native-*" (
  echo Nenhuma build do mod aqui. Veja "Compilar e testar" no README.md.
  pause
  exit /b 1
)
start "" /wait "%LAUNCHER%" instance select frg-dev
if errorlevel 1 (
  echo A instancia frg-dev nao foi encontrada. Veja "Compilar e testar" no README.md.
  pause
  exit /b 1
)
start "" "%LAUNCHER%"
