<#
.SYNOPSIS
    Build the portable Don Pollo release package.
.DESCRIPTION
    Thin wrapper around the repository build script. The canonical packaging
    logic lives in build-60fps.ps1 (Rust CLI + launcher + native hook DLL,
    SHA256SUMS.txt and Don-Pollo-Complete.zip).
.EXAMPLE
    pwsh -File .\scripts\build-release.ps1
.EXAMPLE
    pwsh -File .\scripts\build-release.ps1 -SkipBuild
#>

param(
    [switch]$SkipBuild,
    [switch]$SkipDllCheck,
    [string]$TargetDir = "",
    [string]$Version = "0.2.0"
)

$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
$script = Join-Path $root "build-60fps.ps1"

if (-not (Test-Path $script)) {
    throw "No se encontró build-60fps.ps1 en $root"
}

Write-Host "Don Pollo v$Version" -ForegroundColor Cyan

$arguments = @{
    Version      = $Version
    SkipBuild    = $SkipBuild
    SkipDllCheck = $SkipDllCheck
}
if ($TargetDir) { $arguments.TargetDir = $TargetDir }

& $script @arguments
if ($LASTEXITCODE -ne 0 -and $null -ne $LASTEXITCODE) {
    throw "El empaquetado falló con código $LASTEXITCODE"
}
