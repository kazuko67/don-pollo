<p align="center">
  <img src="launcher/dist/assets/dp-logo.png" alt="Don Pollo logo" width="150">
</p>

<h1 align="center">Don Pollo</h1>

<p align="center">
  <strong>Experimental Xbox Series compatibility launcher for Windows</strong><br>
  Red &amp; gold interface · 8 tabs · CLI · Diagnostics · Rust + Tauri
</p>

<p align="center">
  <a href="LICENSE"><img alt="License: GPL-3.0-or-later" src="https://img.shields.io/badge/license-GPL--3.0--or--later-red"></a>
  <img alt="Rust 1.78+" src="https://img.shields.io/badge/Rust-1.78%2B-orange">
  <img alt="Tauri 2.x" src="https://img.shields.io/badge/Tauri-2.x-yellow">
  <img alt="Platform: Windows" src="https://img.shields.io/badge/platform-Windows-blue">
  <img alt="Status: experimental" src="https://img.shields.io/badge/status-experimental-red">
</p>

> [!IMPORTANT]
> **Don Pollo is an experimental, educational project.** The launcher, the CLI and the diagnostics work, but real *frame generation*, *upscaling* and in-game graphics hooks are **not implemented yet**. This repository contains no game files, is not a port of any game, and does not guarantee that any specific title will boot or be playable.

![Don Pollo launcher — Home](docs/screenshots/home.png)

## What is Don Pollo?

Don Pollo is a launcher and a work-in-progress compatibility layer for Xbox Series titles on Windows. It brings together the settings, runtimes and diagnostic tools that are usually scattered across several community projects, behind a single red & gold interface.

The project has two working pieces and two unfinished ones:

| Component | Status | What it does |
|-----------|--------|--------------|
| **Tauri launcher** (`don-pollo-launcher.exe`) | ✅ Working | Detects the GPU, stores settings, renders the 8 tabs and launches the CLI. |
| **CLI & diagnostics** (`don-pollo.exe`, `don-pollo-diag.exe`) | ✅ Working | `doctor`, `config`, `run`, `zip-logs`, runtime checks. |
| **D3D12 engine** (`larp-core`) | ⚠️ In development | Does not compile yet; not included in the portable package. |
| **Frame Gen / real upscaling** | ❌ Not implemented | The UI exposes the settings, but no graphics hook applies them yet. |

## Current status (no hype)

**What you can do today:**

- Open the launcher and use the red & gold interface with the DP logo.
- Detect your GPU and save the configuration to `%APPDATA%\DonPollo\config.json`.
- Change resolution, upscaler, frame generation, Reflex, HDR and ultrawide settings.
- Inspect the runtime table (D3D12 Agility, DLSS, FSR, XeSS, Streamline, MFG-Unlocker, SDL3).
- Browse the Controls, Problems, Language, Saves and Diagnostics tabs.
- Run `don-pollo.exe doctor` and `don-pollo.exe config` from a terminal.
- Create a log bundle with `don-pollo-diag.exe zip-logs`.

**What you still cannot do:**

- Enable frame generation or upscaling inside a real game.
- Run GTA VI or any other Xbox Series title playably.
- Use the D3D12 engine (`larp-core`), which is still under construction.
- Install runtimes automatically without downloading them yourself.

If you are looking for a playable port, this is not it. If you want a launcher, configuration and diagnostics base to keep experimenting with, it is.

> [!NOTE]
> The interface currently ships in Spanish. The Language tab lists 11 languages and stores the preference, but the UI translation layer is not wired up yet, so the visible strings remain Spanish. This is documented here on purpose rather than hidden.

## Screenshots

| Graphics | Controls |
|----------|----------|
| ![Graphics tab](docs/screenshots/graphics.png) | ![Controls tab](docs/screenshots/controls.png) |

| Problems | Runtimes |
|----------|----------|
| ![Problems tab](docs/screenshots/problems.png) | ![Runtimes tab](docs/screenshots/runtimes.png) |

| Saves | Diagnostics |
|-------|-------------|
| ![Saves tab](docs/screenshots/saves.png) | ![Diagnostics tab](docs/screenshots/diagnostics.png) |

## The 8 tabs

| Tab | Purpose |
|-----|---------|
| **Home** | GPU detection, game folder, recommended settings and the Play button. |
| **Graphics** | Resolution, upscaler, frame generation, Reflex, HDR, ultrawide and post-FX. |
| **Controls** | Mouse & keyboard, DualSense, prompts and the binding editor. |
| **Problems** | One-click fixes: wave32, GPU crash learning, pipeline wait, pagefile, FSR pacing. |
| **Runtimes** | Status of D3D12, DLSS, FSR, XeSS, Streamline, MFG-Unlocker and SDL3. |
| **Language** | Language preference (translation layer still incomplete). |
| **Saves** | Save migration from Darner, Victory, Foxhound and LarpCity. |
| **Diagnostics** | Log bundle, offline shader preparation and performance stats. |

## Download & run

### Option 1: portable package (recommended)

1. Open the **Releases** section of this repository.
2. Download `Don-Pollo-Complete.zip`.
3. Extract it into a normal folder; no installer is required.
4. Run `don-pollo-launcher.exe` (or `Don Pollo Launcher.bat` on a fresh machine).

The ZIP contains:

```text
Don-Pollo-Complete/
├── Don Pollo Launcher.bat
├── don-pollo-launcher.exe
├── don-pollo.exe
├── don-pollo-diag.exe
├── Jugar.bat
└── LEEME.txt
```

> The launcher uses WebView2, which ships with up-to-date Windows 10/11. If it is missing, the `.bat` helper downloads and installs the official Microsoft bootstrapper.

### Option 2: build from source

Requirements:

- Windows 10/11 x64.
- Rust 1.78 or newer (via `rustup`).
- Visual Studio 2022 Build Tools with the C++ workload.
- WebView2 Runtime (bundled with Windows 11).
- Node.js is **not** required: the interface is static HTML/CSS/JS.

```powershell
# 1. Clone the repository (use the URL from the Code button)
git clone <repository-url>
cd don-pollo

# 2. Build the CLI and diagnostics binaries
cargo build --release -p don-pollo --bins

# 3. Build the launcher
cd launcher
cargo build --release
```

The binaries are written to `target\release\`:

- `don-pollo.exe`
- `don-pollo-diag.exe`
- `don-pollo-launcher.exe`

> **Do not build the whole workspace with a bare `cargo build --release`.** The `larp-core` crate does not compile yet and would break the build. Build the packages listed above.

## Quick CLI usage

```powershell
# Hardware and runtime diagnostics
don-pollo.exe doctor

# Show and edit the configuration
don-pollo.exe config

# Open the launcher from the CLI
don-pollo.exe launcher

# Try an executable (once the engine is ready)
don-pollo.exe run "C:\Games\game.exe" --execute --console series-x

# Create a ZIP with the logs
don-pollo-diag.exe zip-logs
```

### Environment variables

The CLI reads `LARP_*` variables:

```cmd
set LARP_RESOLUTION=1920x1080
set LARP_UPSCALER=dlss
set LARP_FRAME_GENERATION=2x
set LARP_REFLEX=1
set LARP_HDR=1
set LARP_ULTRAWIDE=1
```

### Configuration locations

- Launcher settings: `%APPDATA%\DonPollo\config.json`
- Launcher logs and backups: `%APPDATA%\DonPollo\logs\` and `%APPDATA%\DonPollo\backups\`
- CLI data and cache: the standard per-user AppData folders (`don-pollo`).

## Project structure

```text
don-pollo/
├── Cargo.toml                  # Rust workspace
├── build-60fps.ps1             # Optimized build helper
├── crates/
│   ├── don-pollo/              # Main binaries (don-pollo.exe / diag)
│   ├── larp-core/              # D3D12 engine (in development, does not compile yet)
│   ├── larp-runtime/           # CLI, configuration and launching
│   ├── larp-input/             # Raw Input, DualSense, XInput, SDL3
│   ├── larp-upscaler/          # DLSS, FSR, XeSS, DittoSR, MVFG
│   ├── larp-framegen/          # Frame generation backends
│   ├── larp-ultrawide/         # Ultrawide support
│   ├── larp-postfx/            # Motion blur, DoF, vignette, heat haze
│   ├── larp-audio/             # XMA/Opus audio and buffers
│   ├── larp-mods/              # .dll/.asi loading
│   ├── larp-diag/              # Logs, hitches and diagnostics
│   └── larp-platform/          # Windows/Linux abstraction
├── launcher/
│   ├── src/                    # Tauri backend (Rust)
│   ├── dist/                   # HTML/CSS/JS interface
│   └── icons/                  # Application icons
├── scripts/
│   ├── build-release.ps1       # Release packaging
│   ├── check.ps1               # Check + clippy + fmt + tests
│   └── get-runtimes.ps1        # Runtime downloader
└── docs/
    ├── preview.png             # Early preview
    └── screenshots/            # Screenshots used in this README
```

## PortWatch VI

Don Pollo is published on GitHub so it can take part in the **[PortWatch VI](https://portwatch-vi.xyz/)** program. If you are coming from there:

- This repository contains **code and tools**, not game files.
- No game download links or leaked builds are published.
- The launcher is **not a playable port**; it is a base for configuration, diagnostics and experimentation.
- Any PortWatch Lab nomination should describe it as an experimental launcher/tool, not as a functional build.

## Origin & credits

Don Pollo is not built from scratch. It is a reimplementation and derivative of ideas and code from community projects. The original techniques belong to their authors. Full attribution is in [CREDITS.md](CREDITS.md).

| Project | Repository | Contribution |
|---------|------------|--------------|
| **LarpCity** | [larpcity/larp](https://github.com/larpcity/larp) | Compatibility base, cross-platform approach, launcher ideas and save migration. |
| **VODKA** | [skuza-oss/vodka](https://github.com/skuza-oss/vodka) | Original Xbox Series compatibility layer and launcher concepts. |
| **VODKA RDNA** | [VGLALALA/vodka-rdna](https://github.com/VGLALALA/vodka-rdna) | AMD Radeon performance work, LiveSlab VRAM, descriptors, command submission and pipeline cache. |
| **larp-amd** | [iceboerg00/larp-amd](https://github.com/iceboerg00/larp-amd) | AMD optimizations, frame pacing and GPU crash learning. |
| **LarpCity Neo** | [larpcity/larpcity-neo](https://github.com/larpcity/larpcity-neo) | Experimental C++ edition of LarpCity. |
| **MFG-Unlocker** | [dashdogy/MFG-Unlocker](https://github.com/dashdogy/MFG-Unlocker) | Frame generation and multi-frame generation unlocks. |
| **PortWatch VI** | [portwatch-vi.xyz](https://portwatch-vi.xyz/) | Community tracking and comparison. |

Also built on **Tauri**, **Rust**, **WebView2**, **NVIDIA DLSS / Streamline**, **AMD FidelityFX / FSR** and **Intel XeSS**. Each dependency keeps its own license.

> If you are the author of one of these projects and a credit is missing or incorrect, open an issue and it will be fixed. Don Pollo does not claim authorship of the original techniques.

## FAQ

**Is this GTA VI on PC?**  
No. It is a launcher and an in-development compatibility layer. It does not include the game and does not make it playable.

**Why does the UI show Frame Generation if it does not work?**  
Because the interface and the settings already exist, but the real graphics hook does not. It shows the intended state, not a promise that it works.

**Why does the whole workspace not compile?**  
Because `larp-core` is unfinished. Build `don-pollo` and `launcher` separately, as shown above.

**Where are the runtimes?**  
They are not bundled for licensing reasons. You can fetch them with `scripts/get-runtimes.ps1` or place them next to the executables manually.

**Can I contribute?**  
Yes. Open an issue or a pull request. If you plan to touch the D3D12 engine, say so first: that part is a construction site.

## License

GPL-3.0-or-later. See [LICENSE](LICENSE).

---

<p align="center">Made with 🐔 and plenty of red &amp; gold. If something breaks, the diagnostics are there for a reason.</p>
