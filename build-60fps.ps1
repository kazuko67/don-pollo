<#
.SYNOPSIS
    Build and package the portable Don Pollo release.
.DESCRIPTION
    Compiles the CLI + launcher, copies the native hook DLL, assembles the
    Don-Pollo-Complete folder with its launchers and documentation, writes
    SHA256SUMS.txt and produces the ZIP used by GitHub releases.
.NOTES
    Run from the repository root:
        pwsh -File .\build-60fps.ps1
    Requires Rust (MSVC toolchain). The native DLL must already be built with
    MSBuild into cpp\bin\Release\don-pollo.dll.
#>

param(
    [string]$Version = "0.2.0",
    [switch]$SkipBuild,
    [switch]$SkipDllCheck,
    [string]$TargetDir = ""
)

$ErrorActionPreference = "Stop"
$root = $PSScriptRoot
Set-Location $root

$distRoot = Join-Path $root "dist"
$stage = Join-Path $distRoot "Don-Pollo-Complete"
$zipPath = Join-Path $distRoot "Don-Pollo-Complete.zip"

Write-Host "Don Pollo $Version - release build" -ForegroundColor Cyan

if (-not $SkipBuild) {
    if ($TargetDir) { $env:CARGO_TARGET_DIR = $TargetDir }
    Write-Host "`n[1/4] Compiling CLI and launcher..." -ForegroundColor Yellow
    & cargo build --release -p don-pollo -p larp-launcher
    if ($LASTEXITCODE -ne 0) { throw "cargo build failed" }
} else {
    Write-Host "`n[1/4] Skipping build (-SkipBuild)" -ForegroundColor DarkGray
}

$target = if ($TargetDir) { $TargetDir } else { Join-Path $root "target" }
$release = Join-Path $target "release"

$files = @{
    "don-pollo.exe"          = Join-Path $release "don-pollo.exe"
    "don-pollo-diag.exe"     = Join-Path $release "don-pollo-diag.exe"
    "don-pollo-launcher.exe" = Join-Path $release "don-pollo-launcher.exe"
    "don-pollo.dll"          = Join-Path $root "cpp\bin\Release\don-pollo.dll"
    "Jugar.bat"              = Join-Path $root "packaging\Jugar.bat"
    "Don Pollo Launcher.bat" = Join-Path $root "packaging\Don Pollo Launcher.bat"
    "LEEME.txt"              = Join-Path $root "packaging\LEEME.txt"
}

Write-Host "`n[2/4] Staging $stage" -ForegroundColor Yellow
if (Test-Path $stage) { Remove-Item -Recurse -Force $stage }
New-Item -ItemType Directory -Force -Path $stage | Out-Null

foreach ($name in $files.Keys) {
    $source = $files[$name]
    if (-not (Test-Path $source)) {
        if ($name -eq "don-pollo.dll" -and $SkipDllCheck) {
            Write-Host "  missing $name (skipped)" -ForegroundColor DarkYellow
            continue
        }
        throw "Missing release file: $source"
    }
    Copy-Item $source (Join-Path $stage $name) -Force
    $size = (Get-Item $source).Length
    Write-Host ("  {0,-26} {1,10:N0} bytes" -f $name, $size) -ForegroundColor Gray
}

Write-Host "`n[3/4] Writing SHA256SUMS.txt" -ForegroundColor Yellow
$staged = Get-ChildItem -Recurse -File $stage | Where-Object { $_.Name -ne "SHA256SUMS.txt" }
$sums = foreach ($file in $staged) {
    $relative = $file.FullName.Substring($stage.Length + 1)
    "$((Get-FileHash -Algorithm SHA256 $file.FullName).Hash)  $relative"
}
[IO.File]::WriteAllLines((Join-Path $stage "SHA256SUMS.txt"), $sums)

Write-Host "`n[4/4] Creating ZIP" -ForegroundColor Yellow
if (Test-Path $zipPath) { Remove-Item -Force $zipPath }
Compress-Archive -Path "$stage/*" -DestinationPath $zipPath -CompressionLevel Optimal
$zip = Get-Item $zipPath
$hash = (Get-FileHash -Algorithm SHA256 $zip.FullName).Hash

Write-Host ""
Write-Host "Done." -ForegroundColor Green
Write-Host ("  ZIP:    {0}" -f $zip.FullName)
Write-Host ("  Size:   {0:N0} bytes" -f $zip.Length)
Write-Host ("  SHA256: {0}" -f $hash)

