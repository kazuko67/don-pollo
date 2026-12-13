<# 
.SYNOPSIS
    Build Don Pollo with 60 FPS optimized profile (Fat LTO + PGO ready)
.DESCRIPTION
    Compiles the entire workspace with maximum performance settings:
    - Fat LTO + single codegen unit
    - x86-64-v3 baseline (AVX2+)
    - PGO instrumentation ready
    - Stripped, panic=abort
    - Parallel shader compilation (4 DXC workers)
.NOTES
    Run from repository root in PowerShell 7+ (pwsh) or Windows PowerShell 5.1
    Requires: Rust (rustup), VS Build Tools 2022, Windows SDK, DXC, Node.js 24, pnpm 11
#>

param(
    [switch]$AllowDirty,
    [switch]$SkipLauncher,
    [switch]$SkipShaders,
    [switch]$PgoInstrument,
    [switch]$PgoOptimize,
    [string]$TargetDir,
    [int]$ShaderWorkers = 4,
    [int]$CargoJobs = 0
)

$ErrorActionPreference = "Stop"
$ProgressPreference = "SilentlyContinue"

Write-Host "╔════════════════════════════════════════════════════════════════════╗" -ForegroundColor Cyan
Write-Host "║          DON POLLO - 60 FPS OPTIMIZED BUILD                        ║" -ForegroundColor Cyan
Write-Host "╚════════════════════════════════════════════════════════════════════╝" -ForegroundColor Cyan

# ──────────────────────────────────────────────────────────────────────
# Environment Checks
# ──────────────────────────────────────────────────────────────────────

function Check-Command($cmd, $name, $versionFlag = "--version") {
    try {
        $result = & $cmd $versionFlag 2>&1 | Select-Object -First 1
        Write-Host "  ✓ $name: $result" -ForegroundColor Green
        return $true
    } catch {
        Write-Host "  ✗ $name: NOT FOUND" -ForegroundColor Red
        return $false
    }
}

Write-Host "`n[1/6] Checking toolchain..." -ForegroundColor Yellow
$ok = $true
$ok &= Check-Command "cargo" "Cargo"
$ok &= Check-Command "rustc" "Rustc"
$ok &= Check-Command "dxc" "DXC (DirectX Shader Compiler)"
$ok &= Check-Command "clang" "Clang (for LLD)"
if (-not $SkipLauncher) {
    $ok &= Check-Command "node" "Node.js"
    $ok &= Check-Command "pnpm" "pnpm"
}
if (-not $ok) {
    Write-Host "`nMissing required tools. Install and retry." -ForegroundColor Red
    exit 1
}

# ──────────────────────────────────────────────────────────────────────
# Build Configuration
# ──────────────────────────────────────────────────────────────────────

$profile = if ($PgoOptimize) { "release-pgo" } elseif ($PgoInstrument) { "release" } else { "release" }
$cargoArgs = @("build", "--workspace", "--profile", $profile, "--exclude", "launcher")
if ($AllowDirty) { $cargoArgs += "--allow-dirty" }
if ($TargetDir) { $cargoArgs += "--target-dir", $TargetDir }
if ($CargoJobs -gt 0) { $cargoArgs += "-j", $CargoJobs }

$env:RUSTFLAGS = "-C target-cpu=x86-64-v3 -C panic=abort -C lto=fat -C codegen-units=1 -C strip=symbols -C opt-level=3"
if ($PgoInstrument) {
    $env:RUSTFLAGS += " -C profile-generate=$PWD/target/pgo-data"
    Write-Host "`n[PGO] Instrumentation build - run workloads then re-run with -PgoOptimize" -ForegroundColor Yellow
}
if ($PgoOptimize) {
    $env:RUSTFLAGS += " -C profile-use=$PWD/target/pgo-data"
    Write-Host "`n[PGO] Optimization build using profile data" -ForegroundColor Yellow
}

Write-Host "`n[2/6] Building Rust workspace (profile: $profile)..." -ForegroundColor Yellow
Write-Host "  RUSTFLAGS: $env:RUSTFLAGS" -ForegroundColor Gray
$sw = [System.Diagnostics.Stopwatch]::StartNew()
& cargo @cargoArgs
if ($LASTEXITCODE -ne 0) { Write-Host "Build failed!" -ForegroundColor Red; exit $LASTEXITCODE }
Write-Host "  Done in $($sw.Elapsed.TotalSeconds.ToString('F1'))s" -ForegroundColor Green

# ──────────────────────────────────────────────────────────────────────
# Shader Compilation
# ──────────────────────────────────────────────────────────────────────

if (-not $SkipShaders) {
    Write-Host "`n[3/6] Compiling replacement shaders ($ShaderWorkers workers)..." -ForegroundColor Yellow
    $shaderDir = "shaders/replace"
    if (Test-Path $shaderDir) {
        $hlslFiles = Get-ChildItem -Recurse -Filter "*.hlsl" $shaderDir | Select-Object -ExpandProperty FullName
        Write-Host "  Found $($hlslFiles.Count) HLSL files" -ForegroundColor Gray
        
        $jobs = @()
        foreach ($file in $hlslFiles) {
            $outFile = $file.Replace(".hlsl", ".dxil")
            $job = Start-Job -ScriptBlock {
                param($dxc, $input, $output)
                & $dxc -T ps_6_6 -E main -spirv -fspv-target-env=vulkan1.2 -O3 -Qstrip_debug -Qstrip_reflect -Fo $output $input
            } -ArgumentList "dxc", $file, $outFile
            $jobs += $job
            
            if ($jobs.Count -ge $ShaderWorkers) {
                $done = Wait-Job -Job $jobs -Any
                $jobs = $jobs | Where-Object { $_.State -eq "Running" }
            }
        }
        Wait-Job -Job $jobs | Receive-Job
        Remove-Job -Job $jobs -Force
        Write-Host "  Shader compilation complete" -ForegroundColor Green
    }
}

# ──────────────────────────────────────────────────────────────────────
# Launcher Build (Tauri)
# ──────────────────────────────────────────────────────────────────────

if (-not $SkipLauncher) {
    Write-Host "`n[4/6] Building Launcher (Tauri)..." -ForegroundColor Yellow
    Push-Location launcher
    
    if (-not (Test-Path "node_modules")) {
        Write-Host "  Installing npm dependencies..." -ForegroundColor Gray
        & pnpm install --frozen-lockfile
    }
    
    Write-Host "  Building UI..." -ForegroundColor Gray
    & pnpm run build
    
    Write-Host "  Building Tauri app..." -ForegroundColor Gray
    $tauriArgs = @("build", "--profile", $profile)
    if ($AllowDirty) { $tauriArgs += "--allow-dirty" }
    if ($TargetDir) { $tauriArgs += "--target-dir", "$TargetDir/launcher" }
    & cargo @tauriArgs
    
    Pop-Location
    Write-Host "  Launcher build complete" -ForegroundColor Green
}

# ──────────────────────────────────────────────────────────────────────
# Package Distribution
# ──────────────────────────────────────────────────────────────────────

Write-Host "`n[5/6] Creating distribution package..." -ForegroundColor Yellow
$distDir = "dist/larp-unified-$(Get-Date -Format 'yyyyMMdd-HHmm')"
New-Item -ItemType Directory -Force -Path $distDir | Out-Null

# Copy runtime binaries
$binaries = @(
    "target/$profile/don-pollo.exe",
    "target/$profile/don-pollo-diag.exe",
)
if (-not $SkipLauncher) {
    $binaries += "launcher/target/$profile/bundle/msi/*"
    $binaries += "launcher/target/$profile/bundle/nsis/*"
}

foreach ($bin in $binaries) {
    $resolved = Resolve-Path $bin -ErrorAction SilentlyContinue
    if ($resolved) {
        Copy-Item -Path $resolved.ProviderPath -Destination "$distDir/bin/" -Recurse -Force
    }
}

# Copy shaders
if (Test-Path "shaders/replace") {
    Copy-Item -Path "shaders/replace" -Destination "$distDir/shader-replace" -Recurse -Force
}

# Copy runtimes (from get-runtimes.ps1 output)
$runtimes = @("dlss", "fsr", "xess", "streamline", "mfg", "D3D12", "SDL3")
foreach ($rt in $runtimes) {
    if (Test-Path $rt) {
        Copy-Item -Path $rt -Destination "$distDir/bin/$rt" -Recurse -Force
    }
}

# Create launch scripts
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

# SHA256 sums
Write-Host "`n[6/6] Generating SHA256SUMS.txt..." -ForegroundColor Yellow
$files = Get-ChildItem -Recurse -File $distDir | Where-Object { $_.Extension -in @(".exe", ".dll", ".cmd", ".zip") }
$hashes = @()
foreach ($f in $files) {
    $hash = Get-FileHash -Algorithm SHA256 $f.FullName
    $rel = $f.FullName.Substring($distDir.Length + 1)
    $hashes += "$($hash.Hash)  $rel"
}
[System.IO.File]::WriteAllLines("$distDir/SHA256SUMS.txt", $hashes)

# Create portable ZIP
Write-Host "  Creating portable ZIP..." -ForegroundColor Gray
Compress-Archive -Path "$distDir\*" -DestinationPath "$distDir.zip" -CompressionLevel Optimal

Write-Host "`n╔════════════════════════════════════════════════════════════════════╗" -ForegroundColor Cyan
Write-Host "║  BUILD COMPLETE - 60 FPS OPTIMIZED                                ║" -ForegroundColor Cyan
Write-Host "╚════════════════════════════════════════════════════════════════════╝" -ForegroundColor Cyan
Write-Host "Output: $distDir" -ForegroundColor Green
Write-Host "Portable: $distDir.zip" -ForegroundColor Green
Write-Host "SHA256: $distDir/SHA256SUMS.txt" -ForegroundColor Green