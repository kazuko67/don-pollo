@echo off
chcp 65001 >nul
title Don Pollo Launcher - Auto Installer
echo.
echo ============================================
echo   Don Pollo Launcher - Auto Setup
echo ============================================
echo.

set "LAUNCHER=%~dp0don-pollo-launcher.exe"
set "WEBVIEW2_URL=https://go.microsoft.com/fwlink/p/?LinkId=2124703"
set "INSTALLER=%TEMP%\webview2_bootstrapper.exe"

:: Check if launcher exists
if not exist "%LAUNCHER%" (
    echo [ERROR] No se encuentra don-pollo-launcher.exe junto a este script.
    echo Coloca este .bat en la misma carpeta que don-pollo-launcher.exe
    pause
    exit /b 1
)

:: Check if WebView2 is already installed (registry check)
reg query "HKLM\SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}" /v "pv" >nul 2>&1
if %errorlevel% equ 0 (
    echo [OK] WebView2 Runtime ya instalado.
    goto :LAUNCH
)

reg query "HKCU\SOFTWARE\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}" /v "pv" >nul 2>&1
if %errorlevel% equ 0 (
    echo [OK] WebView2 Runtime ya instalado (usuario).
    goto :LAUNCH
)

echo [INFO] WebView2 Runtime no detectado. Descargando e instalando...
echo.

:: Download WebView2 bootstrapper
powershell -Command "Invoke-WebRequest -Uri '%WEBVIEW2_URL%' -OutFile '%INSTALLER%' -UseBasicParsing" 2>nul
if not exist "%INSTALLER%" (
    echo [ERROR] Fallo al descargar WebView2. Intenta instalarlo manualmente:
    echo https://developer.microsoft.com/en-us/microsoft-edge/webview2/
    pause
    exit /b 1
)

echo [INFO] Instalando WebView2 Runtime (silencioso)... Esto puede tardar un minuto.
"%INSTALLER%" /silent /install
if %errorlevel% neq 0 (
    echo [WARN] El instalador devolvio codigo %errorlevel%. Intentando continuar...
)

:: Cleanup
del "%INSTALLER%" 2>nul

:LAUNCH
echo.
echo [OK] Iniciando Don Pollo Launcher...
echo.
start "" "%LAUNCHER%"
