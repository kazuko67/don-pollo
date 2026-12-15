# Runtime packages

Don Pollo installs third-party upscaling, frame-generation and latency DLLs
that are **not** bundled with the repository. Every package is downloaded from
its official vendor source and pinned to a SHA-256, both for the archive and for
each extracted DLL.

## Packages

| ID | Version | Folder | Primary files |
|----|---------|--------|---------------|
| `dlss` | DLSS 310.9.16 | `dlss/` | `nvngx_dlss.dll` |
| `dlss-rr` | Ray Reconstruction 310.9.16 | `dlss/` | `nvngx_dlssd.dll` |
| `dlss-latewarp` | Reflex 2 Frame Warp 310.7 | `dlss/` | `nvngx_latewarp.dll` |
| `dlss-nr` | DLSS 5 NR 310.9.16 (NVIDIA-signed) | `dlss/` | `nvngx_dlssnr.dll` |
| `dlss-nr-compat` | DLSS 5 NR 310.9.16 (openNR) | `dlss-nr-compat/` | `nvngx_dlssnr.dll` |
| `dlss-int8` | SM86 INT8 0.4.3-bugfix2 | `dlss-int8/` | `dlssg_sm86/**` (loader, backend, kernels, runtime, SR, RR) |
| `streamline` | Streamline 2.14.16 | `streamline/` | `sl.interposer`, `sl.common`, `sl.dlss_g`, `sl.reflex`, `sl.pcl`, `nvngx_dlssg` |
| `mfg` | MFG Unlocker 1.7.3 | `mfg/` | `MFGUnlocker.dll` |
| `fsr` | FidelityFX 2.4.0 | `fsr/` | loader, upscaler and frame-generation DLLs |
| `xess` | XeSS 3.0.2 | `xess/` | `libxess.dll`, `libxess_fg.dll`, `libxell.dll` |

The NR archive is 745 MB, so it is never part of "Install recommended". The
signed build is meant for RTX 50; the compatibility build is for RTX 20/30/40.

## Where files go

1. Canonical copy: `%APPDATA%\DonPollo\runtimes\<folder>\...`
2. Engine copy: next to `don-pollo.dll`, preserving `<folder>/...`
3. Game copy: next to the selected game executable, preserving `<folder>/...`

The hook scans both the DLL directory and the game directory, then the vendor
subfolders (`dlss`, `streamline`, `dlss-nr-compat`, `dlss-int8`,
`dlssg_sm86`, `fsr`, `xess`, `mfg`). Flat copies of public DLLs are also placed
next to the game so titles that load them directly keep working.

## Integrity

- The launcher streams downloads to a temporary file and aborts above the
  per-package size limit.
- Archives are hashed before extraction.
- Each extracted member is hashed before it replaces an existing file.
- A hash mismatch deletes the staged file and reports expected/actual values.
- `scripts/get-runtimes.ps1` performs the same verification from PowerShell.

## CLI

```powershell
# All packages
powershell -NoProfile -ExecutionPolicy Bypass -File scripts/get-runtimes.ps1 -Components All -OutputDir .\runtimes

# Only the small NVIDIA set
powershell -NoProfile -ExecutionPolicy Bypass -File scripts/get-runtimes.ps1 -Components DLSS,DLSSRR,LateWarp,Streamline -OutputDir .\runtimes
```
