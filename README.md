<p align="center">
  <img src="launcher/dist/assets/dp-logo.png" alt="Don Pollo logo" width="150">
</p>

<h1 align="center">Don Pollo</h1>

<p align="center">
  <strong>Xbox Series compatibility launcher and hook layer for Windows</strong><br>
  Red &amp; gold interface · 8 tabs · CLI · Diagnostics · C++ hooks + Rust + Tauri
</p>

> [!IMPORTANT]
> **Don Pollo is an experimental, educational project.** It contains no game files, is not a port of any game, and does not guarantee that any specific title will boot or be playable. Use it only with games you own.

## What is Don Pollo?

Don Pollo combines three pieces that usually live in separate community projects:

| Component | Status | What it really does |
|-----------|--------|---------------------|
| **Launcher** (`don-pollo-launcher.exe`) | Working | Detects the GPU through DXGI, stores settings, checks the PC, downloads upscaling/Frame Gen backends, manages saves and updates itself from GitHub releases. |
| **CLI + runtime** (`don-pollo.exe`) | Working | Parses the configuration, creates the game process suspended and injects `don-pollo.dll` into it (remote `LoadLibraryW`), then resumes it. |
| **Hook DLL** (`don-pollo.dll`) | Working | Hooks DXGI/D3D12 (swapchain, device, queue, command list, draw/dispatch counters), hardens exclusive fullscreen, inventories and arms the installed NGX/Streamline/SM86 backends, applies Reflex 2 Frame Warp and DLSS 5 Neural Rendering when their DLLs exist, reports real VRAM/RAM/commit and p50/p99 frame times, applies XInput deadzone/Y-inversion and exposes an F10 overlay plus F9 log snapshots. |
| **Rust D3D12 crates** (`crates/`) | Experimental | Engine, upscaler, post-FX, input, audio and diagnostics building blocks used by the CLI and kept as a reference. They are not the injection path. |

## What's new in 0.2.0

- **Five-DLL NGX set:** DLSS Super Resolution, Ray Reconstruction, Reflex 2 Frame Warp, DLSS 5 Neural Rendering (signed + openNR compat) and SM86 INT8, plus Streamline 2.14.16, FSR 2.4 and XeSS 3.0.2. All pinned with SHA-256 per archive and per member. See [`docs/runtimes.md`](docs/runtimes.md).
- **Reflex 2 Frame Warp** with a 0.5–15° reach slider, keep-with-FG toggle and real armed/missing/unsupported states. See [`docs/frame-warp.md`](docs/frame-warp.md).
- **DLSS 5 Neural Rendering** resolution order (`native` → `compat`) and separate folders so the unsigned build never reaches the signed search path.
- **Launcher:** one-click "Install recommended" set chosen from the real GPU vendor, full re-verification of installed files, and per-target copy errors that no longer abort the whole install.
- **Hook:** p50/p99 frame times, process RAM/commit, F10 overlay with feature states, F9 log snapshots, View+Menu chord, fullscreen recovery counter, clean overlay/module shutdown.
- **CLI:** `--frame-warp`, `--frame-warp-reach`, `--frame-warp-with-fg`, `--neural-rendering`.
- **Real shader translation:** the DXBC/DXIL-to-host translator (`larp-shader`, adapted from VODKA, GPL-3.0-or-later) is part of the workspace; `don-pollo prepare-shaders` now finds shader containers inside files, translates them and writes host DXIL with a manifest. See [`docs/shaders.md`](docs/shaders.md).
- **Repository:** working `build-60fps.ps1`, Windows CI that builds the actual package, and reproducible `scripts/get-runtimes.ps1`.

## Current status (no hype)

**What works today:**

- The launcher opens, detects the GPU (real adapter memory via DXGI), and persists every setting to `%APPDATA%\DonPollo\config.json`.
- The Play button launches the game through `don-pollo.exe run`, which injects the hook DLL into the game process.
- The hook DLL installs its DXGI/D3D12 hooks and reports live FPS, presents, draws, dispatches, copies, barriers, real VRAM budget, process RAM/commit and p50/p99 frame times.
- Frame Gen and upscaling work through the backend DLLs the launcher can download (DLSS 310.9, DLSS Ray Reconstruction, DLSS 5 Neural Rendering, Reflex 2 Frame Warp, Streamline, SM86 INT8, FSR 2.4, XeSS 3.0.2, MFG Unlocker) or that you already have next to the game. Every download is pinned to a SHA-256. Don Pollo does not redistribute those SDKs.
- Frame Warp, Neural Rendering and Frame Generation only arm when the matching DLL is present. The real state (armed / missing DLL / unsupported) is written to the log, to `DonPollo_GetFeatureStatus`, and to the in-game overlay.
- In-game hotkeys: **F10** toggles the telemetry overlay, **F9** writes a full status snapshot to the log, and **View + Menu** on an Xbox controller toggles the overlay.
- The Problems tab performs real Windows checks (pagefile, hardware GPU scheduling, engine files, game path, OneDrive, driver) and applies registry fixes through UAC.
- `don-pollo.exe prepare-shaders` scans a game folder for Xbox shader containers (even embedded in pipeline libraries), translates them with the in-repo `larp-shader` translator and writes host DXIL shaders to `%LOCALAPPDATA%\DonPollo\cache\shaders` with a manifest. See [`docs/shaders.md`](docs/shaders.md).
- Saves can be discovered, imported and backed up; logs can be zipped; the launcher updates itself from GitHub releases.

**What still does not work:**

- Running any Xbox Series title playably. The compatibility layer is experimental and no specific game is supported or tested.
- Frame Gen/upscaling without a backend DLL installed.
- Frame Warp and DLSS 5 Neural Rendering on non-NVIDIA hardware. They are detected and configured everywhere, but they can only arm on supported RTX GPUs with the right DLL installed.
- The Rust D3D12 engine is not a finished renderer.

## The 8 tabs

| Tab | What it does |
|-----|--------------|
| **Inicio** | GPU detection, game folder, recommended settings, Play/Stop, update check. |
| **Gráficos** | Resolution, console preset, fullscreen, VSync, FPS limit, upscaler, Frame Gen, Reflex, HDR, ultrawide, Reflex 2 Frame Warp (reach in degrees) and DLSS 5 Neural Rendering. |
| **Controles** | Controller deadzone and Y inversion (applied by the XInput hook) plus a live controller tester. |
| **Problemas** | Real system checks with one-click fixes (UAC for registry changes). |
| **Runtimes** | Detects and downloads DLSS 310.9, DLSS RR, Reflex 2 Frame Warp, DLSS 5 NR (signed and openNR compat), Streamline 2.14.16, SM86 INT8, FSR 2.4, XeSS 3.0.2 and MFG Unlocker, then copies each package (including nested folders) next to the engine and the game. |
| **Idioma** | Launcher language (Español / English), applied instantly. |
| **Partidas** | Detects, imports, backs up and restores saves. |
| **Diagnóstico** | CPU/RAM/GPU/VRAM stats, last log, log bundle, shader preparation and data folders. |

## Download & run

### Option 1: portable package

1. Download `Don-Pollo-Complete.zip` from the Releases section.
2. Extract it into a normal folder; no installer is required.
3. Run `don-pollo-launcher.exe` (or `Don Pollo Launcher.bat`).

The launcher uses WebView2, which ships with up-to-date Windows 10/11.

### Option 2: build from source

Requirements: Windows 10/11 x64, Rust 1.78+, Visual Studio 2022 Build Tools with the C++ workload, and WebView2. Node.js is **not** required.

```powershell
# Rust CLI, diagnostics and launcher
cargo build --release -p don-pollo --bins
cargo build --release -p larp-launcher

# Native hook DLL (MSBuild)
msbuild cpp\don-pollo.vcxproj /p:Configuration=Release /p:Platform=x64
```

Outputs:

- `target\release\don-pollo.exe`, `don-pollo-diag.exe`
- `target\release\don-pollo-launcher.exe`
- `cpp\bin\Release\don-pollo.dll`

Keep `don-pollo.exe` and `don-pollo.dll` in the same folder: the CLI injects the DLL that sits next to it.

The whole Rust workspace compiles with `cargo check --workspace`.

## Quick CLI usage

```powershell
# Hardware and runtime diagnostics
don-pollo.exe doctor

# Show the configuration
don-pollo.exe config

# Prepare shaders for a game folder
don-pollo.exe prepare-shaders "C:\Games\MyGame" --pipelines

# Run a game with a console preset (injects don-pollo.dll)
don-pollo.exe run "C:\Games\MyGame\game.exe" --execute --console series-x --resolution 1920x1080 --upscaler fsr --frame-gen 2x

# Same run with Reflex 2 Frame Warp and DLSS 5 Neural Rendering armed
don-pollo.exe run "C:\Games\MyGame\game.exe" --execute --console series-x --frame-warp --frame-warp-reach 1.9 --frame-warp-with-fg --neural-rendering
```

### Environment variables

`LARP_*` variables are read by the runtime and the hook DLL:

```cmd
set LARP_RESOLUTION=1920x1080
set LARP_UPSCALER=dlss
set LARP_FRAME_GENERATION=2x
set LARP_REFLEX=1
set LARP_HDR=1
set LARP_ULTRAWIDE=1
set LARP_DEADZONE=0.15
set LARP_INVERT_Y=0
set LARP_LANGUAGE=en
set LARP_FRAME_WARP=1
set LARP_FRAME_WARP_MAX_DEG=1.9
set LARP_FRAME_WARP_WITH_FG=1
set LARP_NEURAL_RENDERING=1
set LARP_NR_BACKEND=auto
set LARP_FG_BACKEND=auto
```

`LARP_FRAME_WARP_MAX_DEG` accepts 0.5–15 degrees (`1.9` is the default and the value VODKA documents). `LARP_NR_BACKEND` accepts `auto`, `native` or `compat`. `LARP_FG_BACKEND` accepts `auto`, `streamline`, `sm86`, `mfg`, `fsr`, `xess` or `opti`; `off` disables frame generation.

### Configuration locations

- Launcher settings: `%APPDATA%\DonPollo\config.json`
- Launcher logs and backups: `%APPDATA%\DonPollo\logs\` and `%APPDATA%\DonPollo\backups\`
- Downloaded runtimes: `%APPDATA%\DonPollo\runtimes\`
- Saves managed by the launcher: `%APPDATA%\DonPollo\saves\`

## Project structure

```text
don-pollo/
├── Cargo.toml                  # Rust workspace
├── crates/
│   ├── don-pollo/              # Main binaries (don-pollo.exe / diag)
│   ├── larp-core/              # D3D12 engine building blocks
│   ├── larp-runtime/           # CLI, configuration, process creation + DLL injection
│   ├── larp-input/             # Raw Input, DualSense, XInput, SDL3
│   ├── larp-upscaler/          # DLSS, FSR, XeSS, DittoSR, MVFG integration types
│   ├── larp-ultrawide/         # Ultrawide support
│   ├── larp-postfx/            # Motion blur, DoF, vignette, heat haze
│   ├── larp-audio/             # XMA/Opus audio and buffers
│   ├── larp-mods/              # .dll/.asi loading
│   ├── larp-diag/              # Logs, hitches and diagnostics
│   └── larp-platform/          # Windows/Linux abstraction
├── cpp/                        # Native hook DLL (MinHook + D3D12MemoryAllocator)
│   ├── src/hooks/              # DXGI/D3D12/XInput hooks
│   ├── src/vram/               # VRAM allocator shim
│   └── tests/hook_smoke.cpp    # Real D3D12 smoke test
├── launcher/
│   ├── src/                    # Tauri backend (Rust)
│   └── dist/                   # HTML/CSS/JS interface
├── scripts/
└── docs/
```

## PortWatch VI

Don Pollo is published on GitHub so it can take part in the **[PortWatch VI](https://portwatch-vi.xyz/)** program.

- This repository contains **code and tools**, not game files.
- No game download links or leaked builds are published.
- It is a launcher/hook layer, not a playable port.

## Origin & credits

Don Pollo is a reimplementation and derivative of ideas and code from community projects. Full attribution is in [CREDITS.md](CREDITS.md).

| Project | Repository | Contribution |
|---------|------------|--------------|
| **LarpCity** | [larpcity/larp](https://github.com/larpcity/larp) | Compatibility base, launcher ideas and save migration. |
| **VODKA** | [skuza-oss/vodka](https://github.com/skuza-oss/vodka) | Original Xbox Series compatibility layer and launcher concepts. |
| **VODKA RDNA** | [VGLALALA/vodka-rdna](https://github.com/VGLALALA/vodka-rdna) | AMD Radeon performance work, descriptors, command submission and pipeline cache. |
| **larp-amd** | [iceboerg00/larp-amd](https://github.com/iceboerg00/larp-amd) | AMD optimizations, frame pacing and GPU crash learning. |
| **MFG-Unlocker** | [dashdogy/MFG-Unlocker](https://github.com/dashdogy/MFG-Unlocker) | Multi-frame generation unlocks. |
| **PortWatch VI** | [portwatch-vi.xyz](https://portwatch-vi.xyz/) | Community tracking and comparison. |

Also built on **Tauri**, **Rust**, **WebView2**, **MinHook**, **D3D12MemoryAllocator**, **NVIDIA DLSS / Streamline**, **AMD FidelityFX / FSR** and **Intel XeSS**. Each dependency keeps its own license.

## FAQ

**Does Frame Generation actually work?**
Only with a real backend DLL (DLSS-G, FSR FG, XeSS FG, SM86 INT8 or MFG Unlocker) present next to the game or the injected DLL. The launcher can download those backends in the Runtimes tab. Without them, the option is logged as unavailable instead of pretending to work.

**What do Frame Warp and Neural Rendering need?**
Frame Warp needs `nvngx_latewarp.dll` and a driver that supports Reflex 2. Neural Rendering needs `nvngx_dlssnr.dll`: the NVIDIA-signed build for RTX 50, or the openNR compatibility build for RTX 20/30/40. On other GPUs the launcher still stores the setting and the hook logs the exact reason it stayed off.

**Why does Windows ask for UAC?**
Some fixes (pagefile, hardware GPU scheduling) write to `HKLM`. UAC is requested only when you press the fix button.

**Where are the runtimes?**
They are not bundled for licensing reasons. The Runtimes tab downloads them from the official vendor sources.

**Can I contribute?**
Yes. Open an issue or a pull request.

## License

GPL-3.0-or-later. See [LICENSE](LICENSE).

---

<p align="center">Made with 🐔 and plenty of red &amp; gold.</p>
