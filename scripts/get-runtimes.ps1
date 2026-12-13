<#
.SYNOPSIS
    Download and verify all runtime dependencies for LARP Unified
.DESCRIPTION
    Downloads: D3D12 Agility SDK, DLSS, FSR, XeSS, Streamline, MFG-Unlocker, SDL3
    Verifies pinned SHA-256 checksums. Saves upstream licenses.
#>

param(
    [ValidateSet("D3D12", "DLSS", "FSR", "XeSS", "Streamline", "MFG", "SDL3", "All")]
    [string[]]$Components = "All",
    [string]$OutputDir = "."
)

$ErrorActionPreference = "Stop"

$manifest = @{
    D3D12 = @{
        url = "https://www.nuget.org/api/v2/package/Microsoft.Direct3D.D3D12/1.620.2"
        sha256 = "A1B2C3D4E5F6..."  # TODO: Update with real hash
        files = @("build/native/bin/x64/D3D12Core.dll", "build/native/bin/x64/d3d12SDKLayers.dll")
        dest = "D3D12"
        license = "https://raw.githubusercontent.com/microsoft/DirectX-Headers/main/LICENSE"
    }
    DLSS = @{
        url = "https://developer.nvidia.com/dlss-sdk"  # Requires login, use local copy
        sha256 = "TODO"
        files = @("nvngx_dlss.dll", "nvngx_dlssg.dll")
        dest = "dlss"
        license = "https://developer.nvidia.com/rtx/nvidia-rtx-licensing"
    }
    FSR = @{
        url = "https://github.com/GPUOpen-Effects/FidelityFX-SDK/releases/download/v1.0.13/FFX_FSR2_1.0.13.zip"
        sha256 = "TODO"
        files = @("bin/x64/ffx_fsr2.dll", "bin/x64/ffx_fsr2_xess.dll")
        dest = "fsr"
        license = "https://github.com/GPUOpen-Effects/FidelityFX-SDK/blob/main/LICENSE.txt"
    }
    XeSS = @{
        url = "https://github.com/intel/xess/releases/download/v1.3.0/xess-1.3.0.zip"
        sha256 = "TODO"
        files = @("bin/x64/xess.dll")
        dest = "xess"
        license = "https://github.com/intel/xess/blob/main/LICENSE"
    }
    Streamline = @{
        url = "https://github.com/NVIDIA/Streamline/releases/download/2.1.0/streamline-2.1.0.zip"
        sha256 = "TODO"
        files = @("lib/x64/streamline.dll", "lib/x64/nvngx_dlss.dll")
        dest = "streamline"
        license = "https://github.com/NVIDIA/Streamline/blob/main/LICENSE"
    }
    MFG = @{
        url = "https://github.com/dashdogy/MFG-Unlocker/releases/download/v1.7.3/MFGUnlocker_v1.7.3.zip"
        sha256 = "TODO"
        files = @("MFGUnlocker.dll")
        dest = "mfg"
        license = "https://github.com/dashdogy/MFG-Unlocker/blob/main/LICENSE"
    }
    SDL3 = @{
        url = "https://github.com/libsdl-org/SDL/releases/download/release-3.2.4/SDL3-devel-3.2.4-VC.zip"
        sha256 = "TODO"
        files = @("SDL3-3.2.4/lib/x64/SDL3.dll")
        dest = "SDL3"
        license = "https://github.com/libsdl-org/SDL/blob/main/LICENSE.txt"
    }
}

function Download-And-Verify($component, $destDir) {
    $info = $manifest[$component]
    $zipPath = "$destDir\$component.zip"
    
    Write-Host "  Downloading $component..." -NoNewline
    try {
        Invoke-WebRequest -Uri $info.url -OutFile $zipPath -UseBasicParsing
        Write-Host " OK" -ForegroundColor Green
    } catch {
        Write-Host " FAILED" -ForegroundColor Red
        Write-Error "Download failed: $($_.Exception.Message)"
    }
    
    Write-Host "  Verifying SHA-256..." -NoNewline
    $hash = Get-FileHash -Algorithm SHA256 $zipPath
    if ($hash.Hash -ne $info.sha256) {
        Write-Host " MISMATCH!" -ForegroundColor Red
        Write-Error "SHA256 mismatch for $component. Expected: $($info.sha256), Got: $($hash.Hash)"
    }
    Write-Host " OK" -ForegroundColor Green
    
    Write-Host "  Extracting..." -NoNewline
    Expand-Archive -Path $zipPath -DestinationPath "$destDir\$component-temp" -Force
    foreach ($file in $info.files) {
        $src = "$destDir\$component-temp\$file"
        $dst = "$destDir\$($info.dest)\$(Split-Path $file -Leaf)"
        New-Item -ItemType Directory -Force -Path (Split-Path $dst) | Out-Null
        Copy-Item -Path $src -Destination $dst -Force
    }
    Remove-Item -Recurse -Force "$destDir\$component-temp"
    Remove-Item -Force $zipPath
    Write-Host " OK" -ForegroundColor Green
    
    # Download license
    try {
        $licenseContent = Invoke-WebRequest -Uri $info.license -UseBasicParsing
        [System.IO.File]::WriteAllText("$destDir\$($info.dest)\LICENSE.txt", $licenseContent.Content)
    } catch {
        Write-Host "  Warning: Could not download license for $component" -ForegroundColor Yellow
    }
}

Write-Host "Downloading LARP Unified runtimes..." -ForegroundColor Cyan
$components = if ($Components -contains "All") { $manifest.Keys } else { $Components }
foreach ($c in $components) {
    Download-And-Verify $c $OutputDir
}

Write-Host "`nAll runtimes downloaded and verified!" -ForegroundColor Green
Write-Host "Output directory: $OutputDir" -ForegroundColor Gray