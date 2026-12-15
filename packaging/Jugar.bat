@echo off
setlocal EnableExtensions
chcp 65001 >nul
title Don Pollo - Lanzador portatil
cd /d "%~dp0"

if not exist "don-pollo.exe" (
  echo [ERROR] No se encuentra don-pollo.exe junto a este archivo.
  pause
  exit /b 1
)

if not exist "don-pollo.dll" (
  echo [ERROR] No se encuentra don-pollo.dll junto a este archivo.
  echo Sin la DLL no se puede inyectar el juego.
  pause
  exit /b 1
)

set "CONSOLE=series-s"
set "RES=1920x1080"

if not "%~1"=="" (
  set "GAME=%~1"
  goto lanzar
)

:menu
cls
echo ============================================
echo             DON POLLO - 60 FPS
echo ============================================
echo.
echo   1. Jugar  (Series S - 1080p - Frame Gen 2x)
echo   2. Jugar  (Series X - 1440p - Frame Gen 2x)
echo   3. Diagnosticos del equipo
echo   4. Preparar shaders de un juego
echo   5. Comprimir logs (para soporte)
echo   6. Ver configuracion actual
echo   7. Salir
echo.
set "OPC="
set /p "OPC=Elige una opcion: "
if not defined OPC goto menu
if "%OPC%"=="1" goto pedir_s
if "%OPC%"=="2" goto pedir_x
if "%OPC%"=="3" goto diag
if "%OPC%"=="4" goto shaders
if "%OPC%"=="5" goto logs
if "%OPC%"=="6" goto config
if "%OPC%"=="7" exit /b 0
goto menu

:pedir_s
set "CONSOLE=series-s"
set "RES=1920x1080"
goto pedir_juego

:pedir_x
set "CONSOLE=series-x"
set "RES=2560x1440"
goto pedir_juego

:pedir_juego
echo.
echo Arrastra el .exe del juego a esta ventana y pulsa Enter,
echo o escribe la ruta completa.
echo.
set "GAME="
set /p "GAME=Ruta del juego: "
if not defined GAME goto menu
set "GAME=%GAME:"=%"
if not exist "%GAME%" (
  echo [ERROR] No existe: %GAME%
  pause
  goto menu
)
goto lanzar

:lanzar
echo.
echo Lanzando: %GAME%
echo Consola: %CONSOLE%   Resolucion: %RES%   Frame Gen: 2x
echo.
"don-pollo.exe" run "%GAME%" --console %CONSOLE% --resolution %RES% --frame-gen 2x --upscaler auto
echo.
echo El juego termino. Pulsa una tecla para volver al menu.
pause >nul
goto menu

:diag
echo.
"don-pollo.exe" doctor
echo.
pause
goto menu

:shaders
echo.
set "GDIR="
set /p "GDIR=Carpeta del juego (o Enter para volver): "
if not defined GDIR goto menu
set "GDIR=%GDIR:"=%"
"don-pollo.exe" prepare-shaders "%GDIR%"
echo.
pause
goto menu

:logs
echo.
"don-pollo.exe" zip-logs
echo.
pause
goto menu

:config
echo.
"don-pollo.exe" config
echo.
pause
goto menu
