# Origin & attribution

Don Pollo is an experimental community project. It does not start from zero: it takes ideas, techniques and portions of code from earlier projects. The original techniques belong to their authors.

## Main upstream projects

### LarpCity

- **Repository:** https://github.com/larpcity/larp
- **Contribution:** compatibility base, cross-platform approach, launcher ideas, save migration and several of the features Don Pollo tries to bring together.
- **License:** GPL-3.0.

### VODKA (original)

- **Repository:** https://github.com/skuza-oss/vodka
- **Contribution:** original Xbox Series compatibility layer, D3D12 translation approach, launcher concepts and the `larp-shader` DXBC/DXIL-to-host translator (adapted into `crates/larp-shader`, with `crates/larp-tracy`).
- **License:** GPL-3.0-or-later.

### VODKA RDNA

- **Repository:** https://github.com/VGLALALA/vodka-rdna
- **Contribution:** AMD Radeon performance work, LiveSlab VRAM allocation, descriptor handling, command submission and pipeline cache.
- **License:** GPL-3.0. It is a fork of `skuza-oss/vodka`, so both projects are credited.

### larp-amd

- **Repository:** https://github.com/iceboerg00/larp-amd
- **Contribution:** AMD optimizations, frame pacing, GPU crash learning and compatibility tweaks.
- **License:** GPL-3.0.

### LarpCity Neo

- **Repository:** https://github.com/larpcity/larpcity-neo
- **Contribution:** experiments from the C++ edition of LarpCity.
- **License:** GPL-3.0.

## Other components and dependencies

- **MFG-Unlocker:** https://github.com/dashdogy/MFG-Unlocker — MIT
- **dlss-unlocked (DLSS 5 Neural Rendering builds):** https://github.com/ShyVortex/dlss-unlocked — see the repository license.
- **dlssg_for_sm86 (DLSS INT8 / SM86):** https://github.com/sdli1995/dlssg_for_sm86 — see the repository license.
- **VODKA runtimes (Reflex 2 Frame Warp binary):** https://github.com/skuza-oss/vodka-runtimes — see the repository license.
- **MinHook:** https://github.com/TsudaKageyu/minhook — BSD-2-Clause (function hooking in `don-pollo.dll`)
- **D3D12MemoryAllocator:** https://github.com/GPUOpen-LibrariesAndSDKs/D3D12MemoryAllocator — MIT (VRAM allocator used by the hook DLL)
- **Tauri:** https://tauri.app/
- **Rust:** https://www.rust-lang.org/
- **WebView2:** https://developer.microsoft.com/microsoft-edge/webview2/
- **NVIDIA DLSS / Streamline:** https://github.com/NVIDIA/Streamline
- **AMD FidelityFX / FSR:** https://github.com/GPUOpen-Effects/FidelityFX-SDK
- **Intel XeSS:** https://github.com/intel/xess
- **PortWatch VI:** https://portwatch-vi.xyz/

## A note on licensing

Don Pollo is distributed under GPL-3.0-or-later. If a file comes from another project with a compatible license, its credits and license obligations are preserved. If you are an author and believe a credit is missing or inaccurate, open an issue in the repository and it will be corrected.
