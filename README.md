<p align="center">
  <img src="launcher/dist/assets/dp-logo.png" alt="Don Pollo logo" width="150">
</p>

<h1 align="center">Don Pollo</h1>

<p align="center">
  <strong>Experimental Xbox Series compatibility launcher for Windows</strong><br>
  Configuration, runtime inspection and diagnostics in a single Rust + Tauri application
</p>

<p align="center">
  <a href="LICENSE"><img alt="License: GPL-3.0-or-later" src="https://img.shields.io/badge/license-GPL--3.0--or--later-red"></a>
  <img alt="Rust 1.78+" src="https://img.shields.io/badge/Rust-1.78%2B-orange">
  <img alt="Tauri 2.x" src="https://img.shields.io/badge/Tauri-2.x-yellow">
  <img alt="Platform: Windows" src="https://img.shields.io/badge/platform-Windows-blue">
  <img alt="Status: experimental" src="https://img.shields.io/badge/status-experimental-red">
  <a href="https://github.com/Donpollo666/don-pollo/issues"><img alt="GitHub issues" src="https://img.shields.io/github/issues/Donpollo666/don-pollo"></a>
  <a href="https://github.com/Donpollo666/don-pollo/commits/main"><img alt="Last commit" src="https://img.shields.io/github/last-commit/Donpollo666/don-pollo"></a>
</p>

<p align="center">
  <a href="#overview">Overview</a> ·
  <a href="#project-status">Project status</a> ·
  <a href="#screenshots">Screenshots</a> ·
  <a href="#getting-started">Getting started</a> ·
  <a href="#command-line-interface">CLI</a> ·
  <a href="#project-structure">Project structure</a> ·
  <a href="#roadmap">Roadmap</a> ·
  <a href="#faq">FAQ</a> ·
  <a href="#contributing">Contributing</a>
</p>

> [!IMPORTANT]
> **Don Pollo is an experimental, educational project.** The launcher, CLI and diagnostics are functional, but real frame generation, upscaling and in-game graphics hooks are **not implemented yet**. This repository contains no game files, is not a port of any game, and does not guarantee that any specific title will boot or be playable.

![Don Pollo launcher — Home](docs/screenshots/home.png)

## Overview

Don Pollo is a launcher and work-in-progress compatibility layer for Xbox Series titles on Windows. It brings configuration, runtime inspection and diagnostic tools together in one red-and-gold interface, instead of spreading them across several unrelated utilities.

The current release focuses on the foundation around the future compatibility engine:

- A desktop launcher built with **Rust and Tauri 2**
- GPU detection and persistent configuration
- Runtime and dependency inspection
- Input, language, save and troubleshooting sections
- A command-line interface for configuration and diagnostics
- Portable log bundles for reporting problems

## Project status

| Component | Status | Description |
| --- | --- | --- |
| **Tauri launcher** (`don-pollo-launcher.exe`) | Available | Detects the GPU, stores settings, renders the eight interface sections and launches the CLI. |
| **CLI and diagnostics** (`don-pollo.exe`, `don-pollo-diag.exe`) | Available | Provides `doctor`, `config`, `run` and `zip-logs` commands, plus runtime checks. |
| **D3D12 engine** (`larp-core`) | In development | Does not compile yet and is not included in the portable package. |
| **Frame generation and real upscaling** | Not implemented | Settings exist in the interface, but no graphics hook applies them in-game yet. |

### Available today

- Use the complete launcher interface and its eight sections.
- Detect the installed GPU and save configuration to `%APPDATA%\DonPollo\config.json`.
- Configure resolution, upscaler, frame generation, Reflex, HDR and ultrawide preferences.
- Inspect the status of D3D12 Agility, DLSS, FSR, XeSS, Streamline, MFG-Unlocker and SDL3.
- Review controls, troubleshooting options, language preferences, saves and diagnostics.
- Run hardware and runtime checks from the terminal.
- Create a ZIP bundle containing diagnostic logs.

### Current limitations

- Frame generation and upscaling cannot yet be enabled inside a real game.
- GTA VI and other Xbox Series titles are not playable through Don Pollo.
- The D3D12 engine (`larp-core`) remains under construction.
- Third-party runtimes are not installed automatically.
- The interface is currently presented in Spanish. The Language section stores a preference among 11 languages, but the translation layer is not connected yet.

## Launcher sections

| Section | Purpose |
| --- | --- |
| **Home** | GPU detection, game folder selection, recommended settings and launch controls. |
| **Graphics** | Resolution, upscaler, frame generation, Reflex, HDR, ultrawide and post-processing settings. |
| **Controls** | Mouse and keyboard, DualSense, controller prompts and the binding editor. |
| **Problems** | Troubleshooting options for wave32, GPU crashes, pipeline waits, pagefile configuration and FSR pacing. |
| **Runtimes** | Status of D3D12, DLSS, FSR, XeSS, Streamline, MFG-Unlocker and SDL3. |
| **Language** | Language preference selection; full interface translation is still pending. |
| **Saves** | Save migration from Darner, Victory, Foxhound and LarpCity. |
| **Diagnostics** | Log bundles, offline shader preparation and performance statistics. |

## Screenshots

| Graphics | Controls |
| --- | --- |
| ![Graphics section](docs/screenshots/graphics.png) | ![Controls section](docs/screenshots/controls.png) |

| Problems | Runtimes |
| --- | --- |
| ![Problems section](docs/screenshots/problems.png) | ![Runtimes section](docs/screenshots/runtimes.png) |

| Saves | Diagnostics |
| --- | --- |
| ![Saves section](docs/screenshots/saves.png) | ![Diagnostics section](docs/screenshots/diagnostics.png) |

## Getting started

### Portable package

When a portable build is published in the repository's **Releases** section:

1. Download `Don-Pollo-Complete.zip`.
2. Extract it into a regular folder. No installer is required.
3. Run `don-pollo-launcher.exe`, or `Don Pollo Launcher.bat` on a new system.

The package is expected to contain:

```text
Don-Pollo-Complete/
├── Don Pollo Launcher.bat
├── don-pollo-launcher.exe
├── don-pollo.exe
├── don-pollo-diag.exe
├── Jugar.bat
└── LEEME.txt
```

> [!NOTE]
> The launcher requires Microsoft WebView2, which is included with up-to-date Windows 10 and Windows 11 installations. If it is missing, the included batch helper can download and install Microsoft's official bootstrapper.

### Build from source

#### Requirements

- Windows 10 or Windows 11 (x64)
- Rust 1.78 or newer, installed through `rustup`
- Visual Studio 2022 Build Tools with the C++ workload
- Microsoft WebView2 Runtime

Node.js is not required because the interface uses static HTML, CSS and JavaScript.

#### Build commands

```powershell
# Clone the repository
git clone https://github.com/Donpollo666/don-pollo.git
cd don-pollo

# Build the CLI and diagnostics binaries
cargo build --release -p don-pollo --bins

# Build the launcher
cd launcher
cargo build --release
```

The resulting executables are written to `target\release\`:

- `don-pollo.exe`
- `don-pollo-diag.exe`
- `don-pollo-launcher.exe`

> [!WARNING]
> Do not build the entire workspace with a bare `cargo build --release` yet. The unfinished `larp-core` crate does not compile and will cause the workspace build to fail. Build the packages shown above instead.

## Command-line interface

```powershell
# Run hardware and runtime diagnostics
don-pollo.exe doctor

# Display and edit the configuration
don-pollo.exe config

# Open the launcher from the CLI
don-pollo.exe launcher

# Launch an executable when engine support is available
don-pollo.exe run "C:\Games\game.exe" --execute --console series-x

# Create a ZIP archive containing diagnostic logs
don-pollo-diag.exe zip-logs
```

### Environment variables

The CLI reads the following `LARP_*` environment variables:

| Variable | Example | Purpose |
| --- | --- | --- |
| `LARP_RESOLUTION` | `1920x1080` | Output resolution |
| `LARP_UPSCALER` | `dlss` | Selected upscaler |
| `LARP_FRAME_GENERATION` | `2x` | Frame-generation mode |
| `LARP_REFLEX` | `1` | NVIDIA Reflex preference |
| `LARP_HDR` | `1` | HDR preference |
| `LARP_ULTRAWIDE` | `1` | Ultrawide preference |

```cmd
set LARP_RESOLUTION=1920x1080
set LARP_UPSCALER=dlss
set LARP_FRAME_GENERATION=2x
set LARP_REFLEX=1
set LARP_HDR=1
set LARP_ULTRAWIDE=1
```

### Configuration and data locations

| Data | Location |
| --- | --- |
| Launcher settings | `%APPDATA%\DonPollo\config.json` |
| Launcher logs | `%APPDATA%\DonPollo\logs\` |
| Configuration backups | `%APPDATA%\DonPollo\backups\` |
| CLI data and cache | Standard per-user AppData folders for `don-pollo` |

## Project structure

```text
don-pollo/
├── Cargo.toml                  # Rust workspace
├── build-60fps.ps1             # Optimized build helper
├── crates/
│   ├── don-pollo/              # Main CLI and diagnostics binaries
│   ├── larp-core/              # D3D12 engine (in development)
│   ├── larp-runtime/           # CLI, configuration and launching
│   ├── larp-input/             # Raw Input, DualSense, XInput and SDL3
│   ├── larp-upscaler/          # DLSS, FSR, XeSS, DittoSR and MVFG
│   ├── larp-framegen/          # Frame-generation backends
│   ├── larp-ultrawide/         # Ultrawide support
│   ├── larp-postfx/            # Motion blur, depth of field and vignette
│   ├── larp-audio/             # XMA/Opus audio and buffers
│   ├── larp-mods/              # DLL/ASI loading
│   ├── larp-diag/              # Logs, frame hitches and diagnostics
│   └── larp-platform/          # Windows/Linux abstraction
├── launcher/
│   ├── src/                    # Tauri backend (Rust)
│   ├── dist/                   # HTML/CSS/JavaScript interface
│   └── icons/                  # Application icons
├── scripts/
│   ├── build-release.ps1       # Release packaging
│   ├── check.ps1               # Format, Clippy, checks and tests
│   └── get-runtimes.ps1        # Runtime downloader
└── docs/
    ├── preview.png             # Early project preview
    └── screenshots/            # Screenshots used in this README
```

## Roadmap

Development priorities are:

- [ ] Make the `larp-core` D3D12 engine compile as part of the workspace
- [ ] Connect the graphics settings to real in-game hooks
- [ ] Implement frame generation and upscaling backends
- [ ] Improve runtime discovery, validation and installation guidance
- [ ] Connect the interface translation layer
- [ ] Expand automated tests and contributor documentation

This roadmap describes intended work, not release dates or compatibility guarantees.

## PortWatch VI

Don Pollo is published on GitHub so it can participate in the **[PortWatch VI](https://portwatch-vi.xyz/)** program. For clarity:

- This repository contains code and tools, not game files.
- It does not publish game downloads or leaked builds.
- The launcher is not a playable port.
- It should be described as an experimental launcher and diagnostics tool, not as a functional game build.

## Credits and attribution

Don Pollo builds on ideas and code from community projects. The original techniques belong to their respective authors, and full attribution is available in [CREDITS.md](CREDITS.md).

| Project | Contribution |
| --- | --- |
| [LarpCity](https://github.com/larpcity/larp) | Compatibility foundation, cross-platform approach, launcher ideas and save migration |
| [VODKA](https://github.com/skuza-oss/vodka) | Original Xbox Series compatibility layer and launcher concepts |
| [VODKA RDNA](https://github.com/VGLALALA/vodka-rdna) | AMD Radeon performance work, LiveSlab VRAM, descriptors, command submission and pipeline cache |
| [larp-amd](https://github.com/iceboerg00/larp-amd) | AMD optimizations, frame pacing and GPU crash learning |
| [LarpCity Neo](https://github.com/larpcity/larpcity-neo) | Experimental C++ edition of LarpCity |
| [MFG-Unlocker](https://github.com/dashdogy/MFG-Unlocker) | Frame-generation and multi-frame-generation unlocks |
| [PortWatch VI](https://portwatch-vi.xyz/) | Community tracking and comparison |

Don Pollo also uses **Tauri**, **Rust**, **WebView2**, **NVIDIA DLSS / Streamline**, **AMD FidelityFX / FSR** and **Intel XeSS**. Each dependency remains subject to its own license.

If a credit is missing or incorrect, please open an issue so it can be corrected.

## FAQ

### Is this GTA VI on PC?

No. Don Pollo is a launcher and an in-development compatibility layer. It does not include GTA VI and does not make it playable.

### Why does the interface include frame-generation settings if they do not work yet?

The interface and configuration model are already implemented, while the graphics hook that would apply those settings is not. The controls represent the intended configuration, not a claim that the feature is functional.

### Why does the complete workspace not compile?

The `larp-core` crate is unfinished. Build the `don-pollo` package and the launcher separately, as shown in [Build from source](#build-from-source).

### Where are the third-party runtimes?

They are not bundled for licensing reasons. Use `scripts/get-runtimes.ps1`, or place the required runtime files next to the executables manually.

### Can I contribute?

Yes. Issues and pull requests are welcome. Please coordinate before starting substantial work on the D3D12 engine, since that area is changing rapidly.

## Contributing

Contributions should keep the project's status clear and avoid implying that unfinished compatibility features already work.

1. Open an issue describing the bug, proposal or documentation change.
2. Create a focused branch from `main`.
3. Make the smallest change that addresses the issue.
4. Run the available checks:

   ```powershell
   .\scripts\check.ps1
   ```

5. Open a pull request explaining what changed, why it changed and how it was tested.

When reporting a bug, include:

- Windows version
- GPU model and driver version
- Don Pollo version or commit
- Steps required to reproduce the problem
- Relevant output from `don-pollo.exe doctor`
- A log bundle created with `don-pollo-diag.exe zip-logs`, when appropriate

Do not attach game files, leaked builds, credentials or other copyrighted or sensitive material to issues or pull requests.

## License

Don Pollo is licensed under the **GNU General Public License v3.0 or later**. See [LICENSE](LICENSE) for the full text.

---

<p align="center">
  <sub>Don Pollo is an independent experimental project and is not affiliated with Microsoft, Xbox or any game publisher.</sub>
</p>
