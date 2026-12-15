# Reflex 2 Frame Warp and DLSS 5 Neural Rendering

Both features are **conditional**: the launcher stores the user preference, the
CLI forwards it through environment variables, and the hook arms the feature
only when the required DLL is present. If it cannot arm, it writes the exact
reason to the log instead of pretending to be active.

## Frame Warp

| Variable | Default | Range / values |
|----------|---------|----------------|
| `LARP_FRAME_WARP` | `0` | `0` / `1` |
| `LARP_FRAME_WARP_MAX_DEG` | `1.9` | `0.5` – `15.0` degrees |
| `LARP_FRAME_WARP_WITH_FG` | `1` | keep warping with DLSS Frame Generation |
| `LARP_FRAME_WARP_FG_FIELD` | `1` | generate a field usable by DLSS-G |
| `LARP_FRAME_WARP_ORBIT` | `0.0` | `0.0` – `1.0` rotation contribution |
| `LARP_FRAME_WARP_PITCH` | `0.0` | `0.0` – `1.0` pitch contribution |
| `LARP_FRAME_WARP_EDGE_PAD` | `96` | 0 – 256 px, rounded to 8 |
| `LARP_FRAME_WARP_INPUT_DELAY_MS` | `0` | 0 – 50 ms |
| `LARP_FRAME_WARP_TRACE` | `0` | verbose tracing |

States reported by `DonPollo_GetFeatureStatus` and the F10 overlay:

| State | Meaning |
|-------|---------|
| `off` | disabled by the user |
| `armed` | `nvngx_latewarp.dll` loaded |
| `no latewarp DLL` | package not installed |
| `FG unsupported (FSR/XeSS FG)` | FSR/XeSS frame generation cannot consume the distortion field |
| `latewarp load failed` | the DLL exists but `LoadLibraryW` failed |

Bundled tuning is exposed in the launcher: enable, reach slider (0.5–15°,
default 1.9°), keep-with-FG toggle. The CLI accepts `--frame-warp`,
`--frame-warp-reach` and `--frame-warp-with-fg`.

## DLSS 5 Neural Rendering

| Variable | Default | Values |
|----------|---------|--------|
| `LARP_NEURAL_RENDERING` | `0` | `0` / `1` |
| `LARP_NR_BACKEND` | `auto` | `auto`, `native`, `compat` |

Resolution order in `auto`:

1. `dlss/nvngx_dlssnr.dll` (NVIDIA-signed, RTX 50)
2. `dlss-nr-compat/nvngx_dlssnr.dll` (openNR compatibility)
3. `nvngx_dlssnr.dll` in any scanned directory

The signed and unsigned builds live in separate folders. The launcher never
puts the unsigned build on the NGX search path used by the signed one.

States: `off`, `armed (NVIDIA-signed)`, `armed (openNR compat)`,
`no nvngx_dlssnr.dll`, `DLSS NR load failed`.

## Frame generation pairing

`LARP_FG_BACKEND` accepts `auto`, `streamline`, `sm86`, `mfg`, `fsr`, `xess`,
`opti` or `off`. In `auto` the hook prefers MFG Unlocker, OptiScaler, SM86,
then Streamline/`nvngx_dlssg.dll`, then FSR/XeSS frame generation. Streamline's
interposer is loaded before its DLSS-G plugin so the plugin can resolve its
exports.

## Telemetry

`DonPollo_GetTelemetry` returns fps, p50/p99 frame time, present/draw/dispatch
counts, VRAM used/budget, process RAM and commit, free system RAM/commit, and
the three feature states. The same data feeds the overlay:

- **F10** toggles the overlay.
- **F9** writes a status snapshot to the log.
- **View + Menu** on a controller toggles the overlay.

## Fullscreen hardening

`IDXGISwapChain::SetFullscreenState` is detoured. If entering exclusive
fullscreen fails, the hook retries once with the swapchain's own display mode
and otherwise returns to windowed mode, logging the HRESULT and incrementing
`fullscreen_recoveries`.
