<#
.SYNOPSIS
    Download and verify the upscaling / Frame Gen / Reflex 2 backends used by Don Pollo.
.DESCRIPTION
    Mirrors the launcher "Runtimes" tab from the command line. Every file is
    pinned to the SHA-256 published for the official vendor package and checked
    after extraction; a mismatch aborts instead of installing a swapped DLL.
#>

param(
    [ValidateSet("DLSS", "DLSSRR", "LateWarp", "NR", "NRCompat", "INT8", "Streamline", "MFG", "FSR", "XeSS", "All")]
    [string[]]$Components = "All",
    [string]$OutputDir = "."
)

$ErrorActionPreference = "Stop"
Add-Type -AssemblyName System.IO.Compression.FileSystem

$dlssBase = "https://github.com/NVIDIA/DLSS/raw/9981c6350dc58c0ce21f024fd65e31e851c31689/lib/Windows_x86_64/rel"
$fsrBase = "https://github.com/GPUOpen-LibrariesAndSDKs/FidelityFX-SDK/raw/7539ae8b6568ad29ed78a753404351daf3b5cca7/Kits/FidelityFX/signedbin"
$nrUrl = "https://github.com/ShyVortex/dlss-unlocked/releases/download/NR-v0.10.11/dlss-unlocked-standalone-NR-v0.10.11.zip"
$nrPin = "ccdaeed76f8a1cf4247909b11635b79aa23a727012a7baf867c8b4796f7488e4"

$manifest = @{
    DLSS = @{
        kind = "raw"; folder = "dlss"
        files = @(@{ name = "nvngx_dlss.dll"; url = "$dlssBase/nvngx_dlss.dll"; sha256 = "d00b5b0ab29c3ca101b70c3a5ecb3a01b7ef33766a3383a28a18623083e6123e" })
    }
    DLSSRR = @{
        kind = "raw"; folder = "dlss"
        files = @(@{ name = "nvngx_dlssd.dll"; url = "$dlssBase/nvngx_dlssd.dll"; sha256 = "b49435ae346f227feafe7bbe937d88277ea0ee7323975ec06488f377fdb46cee" })
    }
    LateWarp = @{
        kind = "raw"; folder = "dlss"
        files = @(@{ name = "nvngx_latewarp.dll"; url = "https://github.com/skuza-oss/vodka-runtimes/releases/download/latewarp-310.7/nvngx_latewarp.dll"; sha256 = "4cd075c1602458f731480db39c8c84965fb15c36e77c5ecc3304a6c199a893d2" })
    }
    NR = @{
        kind = "zip"; folder = "dlss"; url = $nrUrl; sha256 = $nrPin
        members = @(@{ match = "OptiScaler/streamline/nvngx_dlssnr.dll"; exact = $false; name = "nvngx_dlssnr.dll"; sha256 = "2bc19bc09a7b89dd44f73e2ac0108fcc586e2154bdd0830f242f4f040e28789f" })
    }
    NRCompat = @{
        kind = "zip"; folder = "dlss-nr-compat"; url = $nrUrl; sha256 = $nrPin
        members = @(@{ match = "nvngx_dlssnr.dll"; exact = $true; name = "nvngx_dlssnr.dll"; sha256 = "cdfa6c1ec784867182164c7836f324f087b5c9f374d0c9fe46f54999feabf3ed" })
    }
    INT8 = @{
        kind = "zip"; folder = "dlss-int8"
        url = "https://github.com/sdli1995/dlssg_for_sm86/releases/download/0.4.3-bugfix2/dlssg-release-0.4.3-bugfix2-x64.zip"
        sha256 = "032735c063d372d52961ca4583d449fa2f800be74d5d6373da3ee9b574bc0860"
        members = @(
            @{ match = "version.dll"; exact = $false; name = "dlssg_sm86/version.dll"; sha256 = "898190fe1521027cd6b3a2a881a2558a993be7dbf9c94ec90c6128e36f634a56" },
            @{ match = "backend/sm86_backend.dll"; exact = $false; name = "dlssg_sm86/backend/sm86_backend.dll"; sha256 = "2e73ff16db16cf75bd9aecfdbe918520c112db4595572602bab0be311e472fdb" },
            @{ match = "kernels/fg_kernels.dll"; exact = $false; name = "dlssg_sm86/kernels/fg_kernels.dll"; sha256 = "1b98a185873edefbfac0fbc2874b1da85289b84c963d340f87c7cc5e7eaff7b3" },
            @{ match = "runtime/nvngx_dlssg.dll"; exact = $false; name = "dlssg_sm86/runtime/nvngx_dlssg.dll"; sha256 = "cadee1aa6db3907babdc3285da2aebc4553d92b89c38ba3eae8abd8bba1bea72" },
            @{ match = "sr/nvngx_dlss.dll"; exact = $false; name = "dlssg_sm86/sr/nvngx_dlss.dll"; sha256 = "858ccff96360c3098db9264cd6f13d04a027e09b6ce7ad5bbc297570e824b4f2" },
            @{ match = "sr/sr_kernels.dll"; exact = $false; name = "dlssg_sm86/sr/sr_kernels.dll"; sha256 = "da77fb2ee39137145545511b68a179c85942b32615ddc615dcc4807a9c48801c" },
            @{ match = "rr/nvngx_dlssd.dll"; exact = $false; name = "dlssg_sm86/rr/nvngx_dlssd.dll"; sha256 = "8be37e0da7a04852a84e45315f7d231ca59a3c3c71f6b4ea9680e883966b3cbf" },
            @{ match = "rr/rr_kernels.dll"; exact = $false; name = "dlssg_sm86/rr/rr_kernels.dll"; sha256 = "66450c1e516c8341323adb95eb4b872b8165ee6bec0edc0c7919368c94d4cc7a" }
        )
    }
    Streamline = @{
        kind = "zip"; folder = "streamline"
        url = "https://github.com/NVIDIA-RTX/Streamline/releases/download/v2.14.16/streamline-sdk-v2.14.16.zip"
        sha256 = "32041e51db0cab709a271b72a352281b690c2abbd669a827809401a5dd23956b"
        members = @(
            @{ match = "bin/x64/sl.interposer.dll"; exact = $false; name = "sl.interposer.dll"; sha256 = "b1d7395aebd7b9722841d64dcf7433680020b6a8e421f851c16d5ba0c2182edf" },
            @{ match = "bin/x64/sl.common.dll"; exact = $false; name = "sl.common.dll"; sha256 = "38eea3b4209afc455636ea372b5933d65fcc13becec6c84d101dcfc4d8648f75" },
            @{ match = "bin/x64/sl.dlss_g.dll"; exact = $false; name = "sl.dlss_g.dll"; sha256 = "3ed9538df724993bea8a050195a6a78b9c8c8a566d5b05ade477aab3c390e90f" },
            @{ match = "bin/x64/sl.reflex.dll"; exact = $false; name = "sl.reflex.dll"; sha256 = "443577e869352436ff7ec8f4d9c90418d3e95368436ce219261e0f4f07a38122" },
            @{ match = "bin/x64/sl.pcl.dll"; exact = $false; name = "sl.pcl.dll"; sha256 = "5698c38e722318681f215c9fe68e45b9bedd51378acc699d8eee26e961e57770" },
            @{ match = "bin/x64/nvngx_dlssg.dll"; exact = $false; name = "nvngx_dlssg.dll"; sha256 = "8d59d49b36410dd6b62fef2503a5871d347415bd85d943fa0848563a95dd50c7" }
        )
    }
    MFG = @{
        kind = "zip"; folder = "mfg"
        url = "https://github.com/dashdogy/MFG-Unlocker/releases/download/v1.7.3/MFGUnlocker-v1.7.3.zip"
        sha256 = "004a22747fd00aa0ea906b5d9a6f2f7ef35578631b7f3849da73cba811cd1222"
        members = @(@{ match = "MFGUnlocker.dll"; exact = $false; name = "MFGUnlocker.dll"; sha256 = "ae31d1d40ad47c017e7a61c94b40ee828475ebc544bf4a84711c70b7fa46db7c" })
    }
    FSR = @{
        kind = "raw"; folder = "fsr"
        files = @(
            @{ name = "amd_fidelityfx_loader_dx12.dll"; url = "$fsrBase/amd_fidelityfx_loader_dx12.dll"; sha256 = "e2191d3c0828be45eb8affd4e3ec0378f2293adc345b772a7170edcf3b021ecb" },
            @{ name = "amd_fidelityfx_upscaler_dx12.dll"; url = "$fsrBase/amd_fidelityfx_upscaler_dx12.dll"; sha256 = "aad4fccccb29084a655f9a4f9f613bd22c8c03fb4a0f8840148cc6543b4ccace" },
            @{ name = "amd_fidelityfx_framegeneration_dx12.dll"; url = "$fsrBase/amd_fidelityfx_framegeneration_dx12.dll"; sha256 = "e6843252f58b0341a0d80f6a20bc0d840643ee95bc48c22cac08745344577bb6" }
        )
    }
    XeSS = @{
        kind = "zip"; folder = "xess"
        url = "https://github.com/intel/xess/releases/download/v3.0.2/XeSS_SDK_3.0.2.zip"
        sha256 = "88b8a373f30e33f3558a77a93e634f11b8132fc3047ea1a8edeead32b8471990"
        members = @(
            @{ match = "bin/libxess.dll"; exact = $false; name = "libxess.dll"; sha256 = "251659dd84a3e84de67c886a4186e01f3eca49b00641906fe38bb6b807e5d5b7" },
            @{ match = "bin/libxess_fg.dll"; exact = $false; name = "libxess_fg.dll"; sha256 = "ec5e0c65e075570c6ede72618bb666d0be0c2e10b2ea9762c0fe8cb8e375ab27" },
            @{ match = "bin/libxell.dll"; exact = $false; name = "libxell.dll"; sha256 = "d2030dcd694fda8f2ec7e044b13e6db8f0b56d4ba9113a5efad334e3f3ded8c7" }
        )
    }
}

New-Item -ItemType Directory -Force -Path $OutputDir | Out-Null
$cache = @{}

function Assert-Hash($path, $expected, $label) {
    $actual = (Get-FileHash -Algorithm SHA256 $path).Hash
    if ($actual -ne $expected.ToUpperInvariant()) {
        Remove-Item -Force $path -ErrorAction SilentlyContinue
        throw "SHA-256 incorrecto para $label`: esperado $expected, obtenido $actual"
    }
    Write-Host "  -> $path  SHA256 OK" -ForegroundColor Green
}

function Save-File($url, $path, $expected) {
    Write-Host "  $url" -ForegroundColor DarkGray
    Invoke-WebRequest -Uri $url -OutFile $path -UseBasicParsing
    Assert-Hash $path $expected (Split-Path $path -Leaf)
}

function Get-Archive($url, $expected, $component) {
    if ($cache.ContainsKey($url)) {
        if (-not (Test-Path $cache[$url])) { $cache.Remove($url) } else { return $cache[$url] }
    }
    $zipPath = Join-Path $OutputDir "$component.zip"
    Save-File $url $zipPath $expected
    $cache[$url] = $zipPath
    return $zipPath
}

foreach ($component in ($manifest.Keys | Where-Object { $Components -contains "All" -or $Components -contains $_ })) {
    $info = $manifest[$component]
    $dest = Join-Path $OutputDir $info.folder
    New-Item -ItemType Directory -Force -Path $dest | Out-Null
    Write-Host "$component ($($info.folder))" -ForegroundColor Cyan

    if ($info.kind -eq "raw") {
        foreach ($file in $info.files) {
            Save-File $file.url (Join-Path $dest $file.name) $file.sha256
        }
        continue
    }

    $zipPath = Get-Archive $info.url $info.sha256 $component
    $zip = [IO.Compression.ZipFile]::OpenRead($zipPath)
    try {
        foreach ($member in $info.members) {
            $wanted = $member.match.Replace('\', '/')
            $entry = $zip.Entries | Where-Object {
                $name = $_.FullName.Replace('\', '/')
                if ($member.exact) { $name -eq $wanted } else { $name -eq $wanted -or $name.EndsWith("/$wanted") }
            } | Select-Object -First 1
            if (-not $entry) { throw "$component`: no se encontro $($member.match) dentro del paquete" }
            $target = Join-Path $dest $member.name
            $parent = Split-Path $target -Parent
            New-Item -ItemType Directory -Force -Path $parent | Out-Null
            [IO.Compression.ZipFileExtensions]::ExtractToFile($entry, $target, $true)
            Assert-Hash $target $member.sha256 $member.name
        }
    } finally {
        $zip.Dispose()
    }
}

foreach ($zip in $cache.Values) { Remove-Item -Force $zip -ErrorAction SilentlyContinue }

Write-Host "Listo. Runtimes verificados en $OutputDir. Copia cada carpeta junto a don-pollo.dll y al ejecutable del juego." -ForegroundColor Cyan
