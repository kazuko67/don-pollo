<#
.SYNOPSIS
    Package LARP Unified release (portable ZIP + NSIS installer + SHA256)
.DESCRIPTION
    Creates production-ready distribution packages from a clean or dirty build.
#>

param(
    [switch]$AllowDirty,
    [switch]$SkipInstaller,
    [switch]$SkipBuild,
    [string]$TargetDir,
    [string]$Version = "0.2.0"
)

$ErrorActionPreference = "Stop"

Write-Host "Packaging LARP Unified v$Version..." -ForegroundColor Cyan

if (-not $SkipBuild) {
    Write-Host "`nBuilding release..." -ForegroundColor Yellow
    .\build-60fps.ps1 @PSBoundParameters
}

$distDir = "dist/larp-unified-v$Version"
if (Test-Path $distDir) { Remove-Item -Recurse -Force $distDir }
New-Item -ItemType Directory -Force -Path $distDir | Out-Null

# â”€â”€â”€ Copy Runtime â”€â”€â”€
$runtimeFiles = @(
    "target/release/don-pollo.exe",
    "target/release/don-pollo-diag.exe",
)

Write-Host "Copying runtime binaries..." -ForegroundColor Gray
New-Item -ItemType Directory -Force -Path "$distDir/bin" | Out-Null
foreach ($f in $runtimeFiles) {
    if (Test-Path $f) { Copy-Item $f "$distDir/bin/" -Force }
}

# â”€â”€â”€ Copy Launcher â”€â”€â”€
if (Test-Path "launcher/target/release/bundle") {
    Write-Host "Copying launcher..." -ForegroundColor Gray
    $bundles = Get-ChildItem "launcher/target/release/bundle" -Directory
    foreach ($b in $bundles) {
        Copy-Item $b.FullName "$distDir/launcher" -Recurse -Force
    }
}

# â”€â”€â”€ Copy Shaders â”€â”€â”€
if (Test-Path "shaders/replace") {
    Write-Host "Copying shaders..." -ForegroundColor Gray
    Copy-Item "shaders/replace" "$distDir/shader-replace" -Recurse -Force
}

# â”€â”€â”€ Copy Runtimes â”€â”€â”€
$runtimes = @("D3D12", "dlss", "fsr", "xess", "streamline", "mfg", "SDL3")
foreach ($rt in $runtimes) {
    if (Test-Path $rt) {
        Copy-Item $rt "$distDir/bin/$rt" -Recurse -Force
    }
}

# â”€â”€â”€ Launch Scripts â”€â”€â”€
@"
@echo off
cd /d "%~dp0"
bin\don-pollo.exe run "%GAME_PATH%" --execute --console series-s
"@ | Set-Content "$distDir/series-s.cmd" -Encoding ASCII

@"
@echo off
cd /d "%~dp0"
bin\don-pollo.exe run "%GAME_PATH%" --execute --console series-x
"@ | Set-Content "$distDir/series-x.cmd" -Encoding ASCII

@"
@echo off
cd /d "%~dp0"
bin\don-pollo.exe nv-profile --mb 2048
"@ | Set-Content "$distDir/configure.cmd" -Encoding ASCII

@"
@echo off
cd /d "%~dp0"
launcher\don-pollo-launcher.exe
"@ | Set-Content "$distDir/launcher.cmd" -Encoding ASCII

# â”€â”€â”€ Portable marker â”€â”€â”€
New-Item -ItemType File -Force -Path "$distDir/don-pollo-portable.txt" | Out-Null

# â”€â”€â”€ SHA256SUMS â”€â”€â”€
Write-Host "Generating SHA256SUMS.txt..." -ForegroundColor Gray
$files = Get-ChildItem -Recurse -File $distDir | Where-Object { $_.Extension -in @(".exe", ".dll", ".cmd", ".txt", ".ini") }
$hashes = @()
foreach ($f in $files) {
    $hash = Get-FileHash -Algorithm SHA256 $f.FullName
    $rel = $f.FullName.Substring($distDir.Length + 1).Replace('\', '/')
    $hashes += "$($hash.Hash)  $rel"
}
[System.IO.File]::WriteAllLines("$distDir/SHA256SUMS.txt", $hashes)

# â”€â”€â”€ Portable ZIP â”€â”€â”€
Write-Host "Creating portable ZIP..." -ForegroundColor Gray
Compress-Archive -Path "$distDir\*" -DestinationPath "$distDir-portable.zip" -CompressionLevel Optimal

# â”€â”€â”€ NSIS Installer â”€â”€â”€
if (-not $SkipInstaller) {
    Write-Host "Building NSIS installer..." -ForegroundColor Gray
    $nsisScript = @"
!include "MUI2.nsh"
!include "FileFunc.nsh"
!include "x64.nsh"

Name "LARP Unified"
OutFile "$distDir\LARP-Unified-$Version-Setup.exe"
InstallDir "\$LOCALAPPDATA\LARP Unified"
RequestExecutionLevel user

!define MUI_ABORTWARNING
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_LANGUAGE "English"
!insertmacro MUI_LANGUAGE "Spanish"
!insertmacro MUI_LANGUAGE "French"
!insertmacro MUI_LANGUAGE "German"
!insertmacro MUI_LANGUAGE "PortugueseBR"
!insertmacro MUI_LANGUAGE "Russian"
!insertmacro MUI_LANGUAGE "ChineseSimp"
!insertmacro MUI_LANGUAGE "ChineseTrad"
!insertmacro MUI_LANGUAGE "Polish"
!insertmacro MUI_LANGUAGE "Italian"
!insertmacro MUI_LANGUAGE "Turkish"

Section "Main"
    SetOutPath \$INSTDIR
    File /r "$distDir\bin\*.*"
    File /r "$distDir\shader-replace\*.*"
    File /r "$distDir\launcher\*.*"
    File "$distDir\series-s.cmd"
    File "$distDir\series-x.cmd"
    File "$distDir\configure.cmd"
    File "$distDir\launcher.cmd"
    File "$distDir\vodka-portable.txt"
    File "$distDir\SHA256SUMS.txt"
    
    CreateDirectory \$SMPROGRAMS\LARP Unified
    CreateShortCut \$SMPROGRAMS\LARP Unified\LARP Launcher.lnk \$INSTDIR\launcher\larp-launcher.exe
    CreateShortCut \$SMPROGRAMS\LARP Unified\Configure.lnk \$INSTDIR\configure.cmd
    CreateShortCut \$SMPROGRAMS\LARP Unified\Play Series S.lnk \$INSTDIR\series-s.cmd
    CreateShortCut \$SMPROGRAMS\LARP Unified\Play Series X.lnk \$INSTDIR\series-x.cmd
SectionEnd

Section "Desktop Shortcut" SecDesktop
    CreateShortCut \$DESKTOP\LARP Launcher.lnk \$INSTDIR\launcher\larp-launcher.exe
SectionEnd

Function .onInit
    # Check for existing installation
FunctionEnd
"@
    [System.IO.File]::WriteAllText("$distDir/installer.nsi", $nsisScript)
    & makensis "$distDir/installer.nsi"
    if ($LASTEXITCODE -ne 0) { Write-Host "NSIS build failed" -ForegroundColor Red }
}

Write-Host "`nâœ“ Packaging complete!" -ForegroundColor Green
Write-Host "Portable: $distDir-portable.zip" -ForegroundColor Cyan
if (-not $SkipInstaller) { Write-Host "Installer: $distDir\LARP-Unified-$Version-Setup.exe" -ForegroundColor Cyan }
Write-Host "SHA256: $distDir\SHA256SUMS.txt" -ForegroundColor Cyan
