<#
.SYNOPSIS
    Run all checks for LARP Unified (runtime + launcher)
#>

param(
    [ValidateSet("Runtime", "Launcher", "All")]
    [string]$Scope = "All",
    [switch]$Fix
)

$ErrorActionPreference = "Stop"

function Run-CargoCheck($args) {
    Write-Host "  cargo check $args" -ForegroundColor Gray
    & cargo check @args
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
}

function Run-CargoFmt($args) {
    Write-Host "  cargo fmt $args" -ForegroundColor Gray
    & cargo fmt @args
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
}

function Run-CargoClippy($args) {
    Write-Host "  cargo clippy $args" -ForegroundColor Gray
    & cargo clippy @args -- -D warnings
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
}

Write-Host "Running LARP Unified checks (Scope: $Scope)..." -ForegroundColor Cyan

if ($Scope -in @("Runtime", "All")) {
    Write-Host "`n[1/3] Checking Rust runtime crates..." -ForegroundColor Yellow
    Run-CargoFmt "--all --check"
    Run-CargoCheck "--workspace --exclude launcher"
    Run-CargoClippy "--workspace --exclude launcher --all-targets"
    Write-Host "  Runtime checks PASSED" -ForegroundColor Green
}

if ($Scope -in @("Launcher", "All")) {
    Write-Host "`n[2/3] Checking Launcher (Tauri)..." -ForegroundColor Yellow
    Push-Location launcher
    
    # Check Rust side
    Run-CargoFmt "--check"
    Run-CargoCheck
    Run-CargoClippy "--all-targets"
    
    # Check UI side
    Write-Host "  Checking UI (TypeScript/React)..." -ForegroundColor Gray
    if (-not (Test-Path "node_modules")) {
        Write-Host "  Installing dependencies..." -ForegroundColor Gray
        & pnpm install --frozen-lockfile
    }
    & pnpm run lint
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    & pnpm run typecheck
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    
    Pop-Location
    Write-Host "  Launcher checks PASSED" -ForegroundColor Green
}

Write-Host "`n[3/3] Running tests..." -ForegroundColor Yellow
& cargo test --workspace --exclude launcher
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
Write-Host "  Tests PASSED" -ForegroundColor Green

Write-Host "`n✓ All checks passed!" -ForegroundColor Green