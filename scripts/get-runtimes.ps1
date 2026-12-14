<#
.SYNOPSIS
    Download the upscaling / Frame Gen backends used by Don Pollo.
.DESCRIPTION
    Mirrors the launcher "Runtimes" tab from the command line. Downloads the
    official vendor packages, extracts the DLLs and prints their SHA-256 so
    they can be pinned later. No checksum is invented: the launcher verifies
    what it can and otherwise relies on HTTPS plus the PE/zip structure.
#>

param(
    [ValidateSet("DLSS", "FSR", "XeSS", "MFG", "All")]
    [string[]]$Components = "All",
    [string]$OutputDir = "."
)

$ErrorActionPreference = "Stop"
Add-Type -AssemblyName System.IO.Compression.FileSystem

$manifest = @{
    DLSS = @{
        kind = "raw"
        files = @(
            @{ name = "nvngx_dlss.dll"; url = "https://github.com/NVIDIA/DLSS/raw/9981c6350dc58c0ce21f024fd65e31e851c31689/lib/Windows_x86_64/rel/nvngx_dlss.dll" },
            @{ name = "nvngx_dlssg.dll"; url = "https://github.com/NVIDIA/DLSS/raw/9981c6350dc58c0ce21f024fd65e31e851c31689/lib/Windows_x86_64/rel/nvngx_dlssg.dll" }
        )
    }
    FSR = @{
        kind = "raw"
        files = @(
            @{ name = "amd_fidelityfx_upscaler_dx12.dll"; url = "https://github.com/GPUOpen-LibrariesAndSDKs/FidelityFX-SDK/raw/7539ae8b6568ad29ed78a753404351daf3b5cca7/Kits/FidelityFX/signedbin/amd_fidelityfx_upscaler_dx12.dll" },
            @{ name = "amd_fidelityfx_framegeneration_dx12.dll"; url = "https://github.com/GPUOpen-LibrariesAndSDKs/FidelityFX-SDK/raw/7539ae8b6568ad29ed78a753404351daf3b5cca7/Kits/FidelityFX/signedbin/amd_fidelityfx_framegeneration_dx12.dll" }
        )
    }
    XeSS = @{
        kind = "zip"
        url = "https://github.com/intel/xess/releases/download/v3.0.2/XeSS_SDK_3.0.2.zip"
        members = @(
            @{ suffix = "/bin/libxess.dll"; name = "libxess.dll" },
            @{ suffix = "/bin/libxess_fg.dll"; name = "libxess_fg.dll" }
        )
    }
    MFG = @{
        kind = "zip"
        url = "https://github.com/dashdogy/MFG-Unlocker/releases/download/v1.7.3/MFGUnlocker-v1.7.3.zip"
        members = @(@{ suffix = "MFGUnlocker.dll"; name = "MFGUnlocker.dll" })
    }
}

New-Item -ItemType Directory -Force -Path $OutputDir | Out-Null

function Save-File($url, $path) {
    Write-Host "  $url" -ForegroundColor DarkGray
    Invoke-WebRequest -Uri $url -OutFile $path -UseBasicParsing
    $hash = (Get-FileHash -Algorithm SHA256 $path).Hash
    Write-Host "  -> $path  SHA256 $hash" -ForegroundColor Green
}

foreach ($component in ($manifest.Keys | Where-Object { $Components -contains "All" -or $Components -contains $_ })) {
    $info = $manifest[$component]
    $dest = Join-Path $OutputDir $component.ToLower()
    New-Item -ItemType Directory -Force -Path $dest | Out-Null
    Write-Host "$component" -ForegroundColor Cyan

    if ($info.kind -eq "raw") {
        foreach ($file in $info.files) {
            Save-File $file.url (Join-Path $dest $file.name)
        }
        continue
    }

    $zipPath = Join-Path $OutputDir "$component.zip"
    Save-File $info.url $zipPath
    $zip = [IO.Compression.ZipFile]::OpenRead($zipPath)
    try {
        foreach ($member in $info.members) {
            $entry = $zip.Entries | Where-Object { $_.FullName.Replace('\', '/').EndsWith($member.suffix) } | Select-Object -First 1
            if (-not $entry) { throw "$component`: no se encontro $($member.suffix) dentro del paquete" }
            $target = Join-Path $dest $member.name
            [IO.Compression.ZipFileExtensions]::ExtractToFile($entry, $target, $true)
            Write-Host "  -> $target" -ForegroundColor Green
        }
    } finally {
        $zip.Dispose()
    }
    Remove-Item -Force $zipPath
}

Write-Host "Listo. Copia las DLL a la carpeta del juego o junto a don-pollo.exe." -ForegroundColor Cyan
