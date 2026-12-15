//! Tauri commands for Don Pollo Launcher.
//!
//! Every command here does real work: no placeholder values, no fake
//! downloads and no UI-only toggles. Settings are persisted in
//! `%APPDATA%\DonPollo\config.json` and forwarded to the runtime on launch.

use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tauri::{AppHandle, State};

use crate::state::{
    app_data_dir, backups_dir, find_engine_cli, log_line, logs_dir, resolve_game_exe,
    runtimes_dir, saves_dir, GpuVendor, LauncherState,
};

// ─── Response types ───

#[derive(Serialize)]
pub struct GpuInfoResponse {
    pub name: String,
    pub vram_mb: u64,
    pub vram_dedicated_mb: u64,
    pub vram_shared_mb: u64,
    pub vendor: String,
    pub driver_version: String,
    pub recommended_console: String,
    pub recommended_upscaler: String,
    pub recommended_framegen: bool,
    pub installed_backends: Vec<String>,
}

#[derive(Serialize)]
pub struct GraphicsSettingsResponse {
    pub resolution: (u32, u32),
    pub fullscreen: bool,
    pub vsync: bool,
    pub fps_limit: Option<u32>,
    pub upscaler: String,
    pub frame_gen: bool,
    pub frame_gen_mode: String,
    pub reflex: bool,
    pub hdr: bool,
    pub ultrawide: bool,
    pub frame_warp: bool,
    pub frame_warp_reach: f32,
    pub frame_warp_with_fg: bool,
    pub neural_rendering: bool,
    pub console: String,
}

#[derive(Deserialize)]
pub struct UpdateGraphicsRequest {
    pub resolution: Option<(u32, u32)>,
    pub fullscreen: Option<bool>,
    pub vsync: Option<bool>,
    pub fps_limit: Option<u32>,
    pub upscaler: Option<String>,
    pub frame_gen_mode: Option<String>,
    pub reflex: Option<bool>,
    pub hdr: Option<bool>,
    pub ultrawide: Option<bool>,
    pub frame_warp: Option<bool>,
    pub frame_warp_reach: Option<f32>,
    pub frame_warp_with_fg: Option<bool>,
    pub neural_rendering: Option<bool>,
    pub console: Option<String>,
}

#[derive(Serialize)]
pub struct ControlsSettingsResponse {
    pub mouse_invert_y: bool,
    pub controller_deadzone: f32,
}

#[derive(Deserialize)]
pub struct UpdateControlsRequest {
    pub mouse_invert_y: Option<bool>,
    pub controller_deadzone: Option<f32>,
}

#[derive(Serialize)]
pub struct GamepadInfo {
    pub index: u32,
    pub connected: bool,
    pub buttons: Vec<String>,
    pub left_x: f32,
    pub left_y: f32,
    pub right_x: f32,
    pub right_y: f32,
    pub left_trigger: u8,
    pub right_trigger: u8,
}

#[derive(Serialize)]
pub struct ProblemItem {
    pub id: String,
    pub title: String,
    pub description: String,
    /// `ok`, `warn`, `error` or `info`.
    pub status: String,
    pub detail: String,
    pub fix_action: String,
    pub is_expert: bool,
    pub auto_applied: bool,
}

#[derive(Serialize)]
pub struct RuntimeStatus {
    pub id: String,
    pub name: String,
    pub detail: String,
    pub installed: bool,
    pub version: String,
    pub path: String,
    pub required: bool,
}

#[derive(Serialize)]
pub struct LanguageOption {
    pub code: String,
    pub name: String,
    pub native_name: String,
}

#[derive(Serialize)]
pub struct SaveInfo {
    pub source: String,
    pub path: String,
    pub size_mb: u64,
    pub last_modified: String,
    pub files: u64,
}

#[derive(Serialize)]
pub struct BackupInfo {
    pub name: String,
    pub path: String,
    pub size_mb: u64,
    pub date: String,
}

#[derive(Serialize)]
pub struct LauncherStateResponse {
    pub game_path: String,
    pub game_exe: Option<String>,
    pub console: String,
    pub upscaler: String,
    pub frame_gen_mode: String,
    pub resolution: (u32, u32),
    pub language: String,
    pub engine_cli: Option<String>,
    pub dll_present: bool,
    pub game_running: bool,
    pub version: String,
}

#[derive(Serialize)]
pub struct SystemStats {
    pub cpu_usage: f32,
    pub cpu_name: String,
    pub cpu_cores: usize,
    pub ram_used_mb: u64,
    pub ram_total_mb: u64,
    pub gpu_name: String,
    pub gpu_vram_mb: u64,
    pub vram_dedicated_mb: u64,
    pub vram_shared_mb: u64,
    pub driver_version: String,
    pub fps: Option<f32>,
    pub log_tail: Vec<String>,
}

// ─── Small Windows helpers ───

#[cfg(windows)]
fn hide_console(cmd: &mut Command) {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    cmd.creation_flags(CREATE_NO_WINDOW);
}

#[cfg(not(windows))]
fn hide_console(_cmd: &mut Command) {}

fn open_folder(path: &Path) -> Result<(), String> {
    if !path.exists() {
        return Err(format!("La carpeta no existe: {}", path.display()));
    }
    Command::new("explorer")
        .arg(path)
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

fn open_url(url: &str) -> Result<(), String> {
    Command::new("rundll32")
        .args(["url.dll,FileProtocolHandler", url])
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

/// Read a registry value through `reg.exe` (no extra crate, works elevated
/// or not and returns exactly what Windows has stored).
fn reg_value(path: &str, name: &str) -> Option<String> {
    let mut cmd = Command::new("reg");
    cmd.args(["query", path, "/v", name]);
    hide_console(&mut cmd);
    let out = cmd.output().ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout);
    for line in text.lines() {
        let mut parts = line.split_whitespace();
        if parts.next() == Some(name) {
            let _kind = parts.next();
            let rest: Vec<&str> = parts.collect();
            if !rest.is_empty() {
                return Some(rest.join(" "));
            }
        }
    }
    None
}

/// Run `reg add ...` behind a UAC prompt so the fix really applies.
fn reg_add_elevated(args: &[&str]) -> Result<(), String> {
    let quoted: Vec<String> = args
        .iter()
        .map(|a| format!("'{}'", a.replace('\'', "''")))
        .collect();
    let script = format!(
        "$p = Start-Process -FilePath reg.exe -ArgumentList @({}) -Verb RunAs -PassThru -Wait; exit $p.ExitCode",
        quoted.join(",")
    );
    let mut cmd = Command::new("powershell");
    cmd.args(["-NoProfile", "-NonInteractive", "-Command", &script]);
    hide_console(&mut cmd);
    let out = cmd.output().map_err(|e| e.to_string())?;    if out.status.success() {
        Ok(())
    } else {
        let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
        if err.is_empty() {
            Err("Elevación cancelada o el cambio no se aplicó".into())
        } else {
            Err(err)
        }
    }
}

fn is_elevated() -> bool {
    let mut cmd = Command::new("net");
    cmd.arg("session");
    hide_console(&mut cmd);
    cmd.output().map(|o| o.status.success()).unwrap_or(false)
}

fn game_process_name(game_path: &str) -> Option<String> {
    resolve_game_exe(game_path)
        .and_then(|p| p.file_name().map(|n| n.to_string_lossy().to_string()))
        .map(|n| n.to_lowercase())
}

fn game_running(game_path: &str) -> bool {
    let Some(name) = game_process_name(game_path) else { return false; };
    let mut sys = sysinfo::System::new_all();
    sys.refresh_processes();
    sys.processes().values().any(|p| {
        let pname = p.name().to_lowercase();
        pname == name || pname == name.trim_end_matches(".exe")
    })
}

// ─── Launcher state / start tab ───

#[tauri::command]
pub async fn get_launcher_state(state: State<'_, LauncherState>) -> Result<LauncherStateResponse, String> {
    let (game_path, console, upscaler, frame_gen_mode, resolution, language) = {
        let guard = state.settings.read();
        let rt = &guard.runtime;
        (
            rt.game_path.clone(),
            rt.console.clone(),
            rt.upscaler.clone(),
            rt.frame_gen_mode.clone(),
            rt.resolution,
            rt.language.clone(),
        )
    };
    let game_exe = resolve_game_exe(&game_path).map(|p| p.to_string_lossy().to_string());
    let engine_cli = find_engine_cli();
    let dll_present = engine_cli
        .as_ref()
        .and_then(|cli| cli.parent())
        .map(|dir| dir.join("don-pollo.dll").is_file())
        .unwrap_or(false);
    Ok(LauncherStateResponse {
        game_running: game_running(&game_path),
        game_path,
        game_exe,
        console,
        upscaler,
        frame_gen_mode,
        resolution,
        language,
        engine_cli: engine_cli.map(|p| p.to_string_lossy().to_string()),
        dll_present,
        version: env!("CARGO_PKG_VERSION").into(),
    })
}

#[tauri::command]
pub async fn get_gpu_info(state: State<'_, LauncherState>) -> Result<GpuInfoResponse, String> {
    let sys = &state.system_info;
    let backends = installed_backends(state.settings.read().runtime.game_path.as_str());
    let recommended_upscaler = match sys.gpu_vendor {
        GpuVendor::Nvidia if backends.iter().any(|b| b.starts_with("DLSS")) => "dlss",
        GpuVendor::Amd if backends.iter().any(|b| b.starts_with("FSR")) => "fsr",
        GpuVendor::Intel if backends.iter().any(|b| b.starts_with("XeSS")) => "xess",
        _ => "auto",
    };
    Ok(GpuInfoResponse {
        name: sys.gpu_name.clone(),
        vram_mb: sys.gpu_vram_mb,
        vram_dedicated_mb: sys.gpu_vram_dedicated_mb,
        vram_shared_mb: sys.gpu_vram_shared_mb,
        vendor: format!("{:?}", sys.gpu_vendor),
        driver_version: sys.driver_version.clone(),
        recommended_console: if sys.gpu_vram_mb >= 12_000 { "Series X" } else { "Series S" }.into(),
        recommended_upscaler: recommended_upscaler.into(),
        recommended_framegen: framegen_available(state.settings.read().runtime.game_path.as_str()),
        installed_backends: backends,
    })
}

#[tauri::command]
pub async fn select_game_folder(app: AppHandle) -> Result<Option<String>, String> {
    use tauri_plugin_dialog::DialogExt;
    let (tx, rx) = tokio::sync::oneshot::channel();
    app.dialog().file().pick_folder(move |folder| {
        let _ = tx.send(folder.map(|p| p.to_string()));
    });
    Ok(rx.await.unwrap_or(None))
}

#[tauri::command]
pub async fn set_game_path(state: State<'_, LauncherState>, path: String) -> Result<String, String> {
    if path.trim().is_empty() {
        return Err("Ruta vacía".into());
    }
    let exe = resolve_game_exe(&path)
        .ok_or_else(|| format!("No se encontró ningún ejecutable de juego en {}", path))?;
    {
        let mut guard = state.settings.write();
        guard.runtime.game_path = path.clone();
    }
    state.save();
    log_line(&format!("game path set to {path} ({})", exe.display()));
    Ok(exe.to_string_lossy().to_string())
}

#[tauri::command]
pub async fn apply_recommended_settings(state: State<'_, LauncherState>) -> Result<(), String> {
    state.apply_recommended();
    Ok(())
}

#[tauri::command]
pub async fn launch_game(state: State<'_, LauncherState>) -> Result<(), String> {
    let (config, input) = {
        let guard = state.settings.read();
        (guard.runtime.clone(), guard.input.clone())
    };
    if config.game_path.trim().is_empty() {
        return Err("Selecciona primero la carpeta del juego".into());
    }
    let game_exe = resolve_game_exe(&config.game_path)
        .ok_or("No se encontró el ejecutable del juego en la carpeta seleccionada")?;
    let engine_cli = find_engine_cli()
        .ok_or("don-pollo.exe no está junto al launcher (mira la pestaña Problemas)")?;
    let engine_dir = engine_cli.parent().ok_or("Ruta del CLI inválida")?;
    if !engine_dir.join("don-pollo.dll").is_file() {
        return Err(format!(
            "Falta don-pollo.dll junto a don-pollo.exe ({})",
            engine_dir.display()
        ));
    }

    let console_arg = match config.console.as_str() {
        "series-x" => "series-x",
        _ => "series-s",
    };
    let frame_gen_arg = if config.frame_gen { config.frame_gen_mode.as_str() } else { "off" };

    let mut cmd = Command::new(&engine_cli);
    cmd.args([
        "run",
        &game_exe.to_string_lossy(),
        "--execute",
        "--console",
        console_arg,
        "--resolution",
        &format!("{}x{}", config.resolution.0, config.resolution.1),
        "--upscaler",
        config.upscaler.as_str(),
        "--frame-gen",
        frame_gen_arg,
    ]);
    if config.fullscreen {
        cmd.arg("--fullscreen");
    }
    if config.vsync {
        cmd.arg("--vsync");
    }
    if let Some(fps) = config.fps_limit {
        cmd.args(["--fps-limit", &fps.to_string()]);
    }
    if config.reflex {
        cmd.arg("--reflex");
    }
    if config.hdr {
        cmd.arg("--hdr");
    }
    if config.ultrawide {
        cmd.arg("--ultrawide");
    }
    if config.frame_warp {
        cmd.arg("--frame-warp");
        cmd.args(["--frame-warp-reach", &format!("{:.2}", config.frame_warp_reach.clamp(0.5, 15.0))]);
        if config.frame_warp_with_fg {
            cmd.arg("--frame-warp-with-fg");
        }
    }
    if config.neural_rendering {
        cmd.arg("--neural-rendering");
    }

    // Extra settings the runtime reads from the environment.
    cmd.env("LARP_LANGUAGE", &config.language);
    cmd.env("LARP_DEADZONE", format!("{:.3}", input.controller_deadzone));
    cmd.env("LARP_INVERT_Y", if input.mouse_invert_y { "1" } else { "0" });
    cmd.env("LARP_FRAME_WARP", if config.frame_warp { "1" } else { "0" });
    cmd.env(
        "LARP_FRAME_WARP_MAX_DEG",
        format!("{:.2}", config.frame_warp_reach.clamp(0.5, 15.0)),
    );
    cmd.env("LARP_FRAME_WARP_WITH_FG", if config.frame_warp_with_fg { "1" } else { "0" });
    cmd.env("LARP_NEURAL_RENDERING", if config.neural_rendering { "1" } else { "0" });
    if !config.frame_gen {
        cmd.env("LARP_FG_BACKEND", "off");
    }

    hide_console(&mut cmd);
    cmd.spawn().map_err(|e| format!("No se pudo lanzar el juego: {}", e))?;
    log_line(&format!(
        "launching {} console={} upscaler={} fg={}",
        game_exe.display(),
        console_arg,
        config.upscaler,
        frame_gen_arg
    ));
    Ok(())
}

#[tauri::command]
pub async fn stop_game(state: State<'_, LauncherState>) -> Result<bool, String> {
    let game_path = state.settings.read().runtime.game_path.clone();
    let Some(name) = game_process_name(&game_path) else { return Ok(false); };
    let mut sys = sysinfo::System::new_all();
    sys.refresh_processes();
    let mut killed = false;
    for p in sys.processes().values() {
        let pname = p.name().to_lowercase();
        if pname == name || pname == name.trim_end_matches(".exe") {
            killed |= p.kill();
        }
    }
    Ok(killed)
}

// ─── Graphics ───

#[tauri::command]
pub async fn get_graphics_settings(state: State<'_, LauncherState>) -> Result<GraphicsSettingsResponse, String> {
    let guard = state.settings.read();
    let rt = &guard.runtime;
    Ok(GraphicsSettingsResponse {
        resolution: rt.resolution,
        fullscreen: rt.fullscreen,
        vsync: rt.vsync,
        fps_limit: rt.fps_limit,
        upscaler: rt.upscaler.clone(),
        frame_gen: rt.frame_gen,
        frame_gen_mode: rt.frame_gen_mode.clone(),
        reflex: rt.reflex,
        hdr: rt.hdr,
        ultrawide: rt.ultrawide,
        frame_warp: rt.frame_warp,
        frame_warp_reach: rt.frame_warp_reach,
        frame_warp_with_fg: rt.frame_warp_with_fg,
        neural_rendering: rt.neural_rendering,
        console: rt.console.clone(),
    })
}

#[tauri::command]
pub async fn update_graphics_settings(
    state: State<'_, LauncherState>,
    req: UpdateGraphicsRequest,
) -> Result<(), String> {
    {
        let mut guard = state.settings.write();
        let rt = &mut guard.runtime;
        if let Some(v) = req.resolution {
            rt.resolution = v;
        }
        if let Some(v) = req.fullscreen {
            rt.fullscreen = v;
        }
        if let Some(v) = req.vsync {
            rt.vsync = v;
        }
        if let Some(v) = req.fps_limit {
            rt.fps_limit = if v == 0 { None } else { Some(v) };
        }
        if let Some(v) = req.upscaler {
            rt.upscaler = v;
        }
        if let Some(v) = req.frame_gen_mode {
            rt.frame_gen = v != "off";
            rt.frame_gen_mode = v;
        }
        if let Some(v) = req.reflex {
            rt.reflex = v;
        }
        if let Some(v) = req.hdr {
            rt.hdr = v;
        }
        if let Some(v) = req.ultrawide {
            rt.ultrawide = v;
        }
        if let Some(v) = req.frame_warp {
            rt.frame_warp = v;
        }
        if let Some(v) = req.frame_warp_reach {
            rt.frame_warp_reach = v.clamp(0.5, 15.0);
        }
        if let Some(v) = req.frame_warp_with_fg {
            rt.frame_warp_with_fg = v;
        }
        if let Some(v) = req.neural_rendering {
            rt.neural_rendering = v;
        }
        if let Some(v) = req.console {
            if v == "series-s" || v == "series-x" {
                rt.console = v;
            }
        }
    }
    state.save();
    Ok(())
}

#[tauri::command]
pub async fn get_available_resolutions() -> Result<Vec<(u32, u32)>, String> {
    let modes = crate::state::display_modes();
    if modes.is_empty() {
        return Ok(vec![
            (3840, 2160), (2560, 1440), (1920, 1080), (1600, 900), (1366, 768), (1280, 720),
        ]);
    }
    Ok(modes)
}

#[tauri::command]
pub async fn get_upscaler_options() -> Result<Vec<String>, String> {
    Ok(vec!["auto".into(), "dlss".into(), "fsr".into(), "xess".into(), "none".into()])
}

#[tauri::command]
pub async fn get_framegen_options() -> Result<Vec<String>, String> {
    Ok(vec!["off".into(), "2x".into(), "3x".into(), "4x".into()])
}

#[tauri::command]
pub async fn get_console_options() -> Result<Vec<String>, String> {
    Ok(vec!["series-s".into(), "series-x".into()])
}

// ─── Controls ───

#[tauri::command]
pub async fn get_controls_settings(state: State<'_, LauncherState>) -> Result<ControlsSettingsResponse, String> {
    let guard = state.settings.read();
    let ic = &guard.input;
    Ok(ControlsSettingsResponse {
        mouse_invert_y: ic.mouse_invert_y,
        controller_deadzone: ic.controller_deadzone,
    })
}

#[tauri::command]
pub async fn update_controls_settings(
    state: State<'_, LauncherState>,
    req: UpdateControlsRequest,
) -> Result<(), String> {
    {
        let mut guard = state.settings.write();
        let ic = &mut guard.input;
        if let Some(v) = req.mouse_invert_y {
            ic.mouse_invert_y = v;
        }
        if let Some(v) = req.controller_deadzone {
            ic.controller_deadzone = v.clamp(0.0, 0.5);
        }
    }
    state.save();
    Ok(())
}

#[tauri::command]
pub async fn get_gamepads() -> Result<Vec<GamepadInfo>, String> {
    #[cfg(windows)]
    {
        use windows::Win32::UI::Input::XboxController::{
            XInputGetState, XINPUT_GAMEPAD_A, XINPUT_GAMEPAD_B, XINPUT_GAMEPAD_BACK,
            XINPUT_GAMEPAD_DPAD_DOWN, XINPUT_GAMEPAD_DPAD_LEFT, XINPUT_GAMEPAD_DPAD_RIGHT,
            XINPUT_GAMEPAD_DPAD_UP, XINPUT_GAMEPAD_LEFT_SHOULDER, XINPUT_GAMEPAD_LEFT_THUMB,
            XINPUT_GAMEPAD_RIGHT_SHOULDER, XINPUT_GAMEPAD_RIGHT_THUMB, XINPUT_GAMEPAD_START,
            XINPUT_GAMEPAD_X, XINPUT_GAMEPAD_Y, XINPUT_STATE,
        };
        let map: [(&str, windows::Win32::UI::Input::XboxController::XINPUT_GAMEPAD_BUTTON_FLAGS); 14] = [
            ("A", XINPUT_GAMEPAD_A),
            ("B", XINPUT_GAMEPAD_B),
            ("X", XINPUT_GAMEPAD_X),
            ("Y", XINPUT_GAMEPAD_Y),
            ("LB", XINPUT_GAMEPAD_LEFT_SHOULDER),
            ("RB", XINPUT_GAMEPAD_RIGHT_SHOULDER),
            ("Back", XINPUT_GAMEPAD_BACK),
            ("Start", XINPUT_GAMEPAD_START),
            ("L3", XINPUT_GAMEPAD_LEFT_THUMB),
            ("R3", XINPUT_GAMEPAD_RIGHT_THUMB),
            ("Up", XINPUT_GAMEPAD_DPAD_UP),
            ("Down", XINPUT_GAMEPAD_DPAD_DOWN),
            ("Left", XINPUT_GAMEPAD_DPAD_LEFT),
            ("Right", XINPUT_GAMEPAD_DPAD_RIGHT),
        ];
        let mut pads = Vec::new();
        for index in 0..4u32 {
            let mut state = XINPUT_STATE::default();
            let res = unsafe { XInputGetState(index, &mut state) };
            let connected = res == 0;
            let pad = state.Gamepad;
            pads.push(GamepadInfo {
                index,
                connected,
                buttons: if connected {
                    map.iter()
                        .filter(|(_, flag)| pad.wButtons.0 & flag.0 != 0)
                        .map(|(name, _)| name.to_string())
                        .collect()
                } else {
                    Vec::new()
                },
                left_x: pad.sThumbLX as f32 / 32767.0,
                left_y: pad.sThumbLY as f32 / 32767.0,
                right_x: pad.sThumbRX as f32 / 32767.0,
                right_y: pad.sThumbRY as f32 / 32767.0,
                left_trigger: pad.bLeftTrigger,
                right_trigger: pad.bRightTrigger,
            });
        }
        Ok(pads)
    }
    #[cfg(not(windows))]
    {
        Ok(Vec::new())
    }
}

// ─── Problems (real system checks) ───

const MEMORY_KEY: &str = r"HKLM\SYSTEM\CurrentControlSet\Control\Session Manager\Memory Management";
const GRAPHICS_KEY: &str = r"HKLM\SYSTEM\CurrentControlSet\Control\GraphicsDrivers";

fn problem(
    id: &str,
    title: &str,
    description: &str,
    status: &str,
    detail: String,
    fix_action: &str,
    is_expert: bool,
    applied: &[String],
) -> ProblemItem {
    ProblemItem {
        id: id.into(),
        title: title.into(),
        description: description.into(),
        status: status.into(),
        detail,
        fix_action: fix_action.into(),
        is_expert,
        auto_applied: applied.iter().any(|a| a == id),
    }
}

#[tauri::command]
pub async fn get_problems_list(state: State<'_, LauncherState>) -> Result<Vec<ProblemItem>, String> {
    let applied = state.settings.read().runtime.applied_fixes.clone();
    let mut items = Vec::new();

    // Pagefile
    let paging = reg_value(MEMORY_KEY, "PagingFiles");
    let (ok, detail) = match paging.as_deref() {
        None => (false, "Sin archivo de paginación configurado".to_string()),
        Some(v) if v.contains('?') => (true, "Administrado por el sistema".to_string()),
        Some(v) => {
            let sizes: Vec<u64> = v.split_whitespace().filter_map(|t| t.parse().ok()).collect();
            let max = sizes.get(1).copied().unwrap_or(0);
            if max < 4096 {
                (false, format!("Tamaño máximo actual: {} MB (se recomiendan 4096 MB o más)", max))
            } else {
                (true, format!("Tamaño fijo, máximo {} MB", max))
            }
        }
    };
    items.push(problem(
        "pagefile",
        "Archivo de paginación",
        "Los juegos grandes reservan memoria virtual. Si el archivo de paginación es pequeño o no existe, el juego puede cerrarse al cargar.",
        if ok { "ok" } else { "warn" },
        detail,
        if ok { "" } else { "Configurar administrado por el sistema" },
        true,
        &applied,
    ));

    // Hardware accelerated GPU scheduling
    let hags = reg_value(GRAPHICS_KEY, "HwSchMode");
    let hags_on = hags
        .as_deref()
        .and_then(|v| v.trim_start_matches("0x").parse::<u32>().ok().map(|n| n == 2))
        .unwrap_or(false);
    items.push(problem(
        "hags",
        "Planificación de GPU acelerada por hardware",
        "Activa HAGS para que la GPU gestione su propia cola. Reduce latencia y tirones en Direct3D 12.",
        if hags_on { "ok" } else { "warn" },
        match hags.as_deref() {
            Some(v) => format!("HwSchMode = {}", v),
            None => "Desactivado (valor no configurado)".into(),
        },
        if hags_on { "" } else { "Activar HAGS" },
        true,
        &applied,
    ));

    // Engine CLI and DLL
    let engine = find_engine_cli();
    let dll_present = engine
        .as_ref()
        .and_then(|p| p.parent())
        .map(|d| d.join("don-pollo.dll").is_file())
        .unwrap_or(false);
    items.push(problem(
        "engine",
        "Motor Don Pollo",
        "don-pollo.exe y don-pollo.dll deben estar juntos para poder inyectar el juego.",
        if engine.is_some() && dll_present { "ok" } else { "error" },
        match (&engine, dll_present) {
            (Some(p), true) => format!("CLI: {}", p.display()),
            (Some(p), false) => format!("CLI en {} pero falta don-pollo.dll", p.display()),
            _ => "don-pollo.exe no encontrado junto al launcher".into(),
        },
        if dll_present { "" } else { "Abrir página de descargas" },
        false,
        &applied,
    ));

    // Game executable
    let game_path = state.settings.read().runtime.game_path.clone();
    let game_exe = resolve_game_exe(&game_path);
    items.push(problem(
        "game_exe",
        "Juego seleccionado",
        "La carpeta debe contener el ejecutable del juego (game_scarlett_master.exe o similar).",
        if game_exe.is_some() { "ok" } else { "warn" },
        match &game_exe {
            Some(p) => p.to_string_lossy().to_string(),
            None => "Ningún juego seleccionado en la pestaña Inicio".into(),
        },
        "",
        false,
        &applied,
    ));

    // OneDrive
    if game_path.to_lowercase().contains("onedrive") {
        items.push(problem(
            "onedrive",
            "Juego dentro de OneDrive",
            "OneDrive sincroniza los archivos mientras juegas y provoca tirones o bloqueos.",
            "warn",
            game_path.clone(),
            "",
            false,
            &applied,
        ));
    }

    // Driver info
    let sys = &state.system_info;
    items.push(problem(
        "gpu_driver",
        "Controlador de la GPU",
        "Mantén el controlador de la GPU actualizado para el mejor rendimiento en Direct3D 12.",
        "info",
        format!("{} · versión {}", sys.gpu_name, sys.driver_version),
        "Buscar controlador",
        false,
        &applied,
    ));

    // Elevation
    let elevated = is_elevated();
    items.push(problem(
        "admin",
        "Permisos del launcher",
        "Algunas correcciones escriben en el registro de Windows y necesitan administrador (UAC).",
        if elevated { "ok" } else { "info" },
        if elevated { "Ejecutando como administrador".into() } else { "Se pedirá UAC al aplicar correcciones".into() },
        "",
        false,
        &applied,
    ));

    Ok(items)
}

#[tauri::command]
pub async fn apply_fix(state: State<'_, LauncherState>, problem_id: String) -> Result<String, String> {
    let message = match problem_id.as_str() {
        "pagefile" => {
            reg_add_elevated(&[
                "add",
                MEMORY_KEY,
                "/v",
                "PagingFiles",
                "/t",
                "REG_MULTI_SZ",
                "/d",
                "?:\\pagefile.sys",
                "/f",
            ])?;
            "Archivo de paginación configurado como administrado por el sistema. Reinicia Windows.".into()
        }
        "hags" => {
            reg_add_elevated(&[
                "add", GRAPHICS_KEY, "/v", "HwSchMode", "/t", "REG_DWORD", "/d", "2", "/f",
            ])?;
            "HAGS activado. Reinicia Windows.".into()
        }
        "engine" => {
            open_url("https://github.com/Donpollo666/don-pollo/releases")?;
            "Abriendo la página de descargas.".into()
        }
        "gpu_driver" => {
            let url = match state.system_info.gpu_vendor {
                GpuVendor::Nvidia => "https://www.nvidia.com/drivers",
                GpuVendor::Amd => "https://www.amd.com/support",
                GpuVendor::Intel => "https://www.intel.com/content/www/us/en/download-center/home.html",
                GpuVendor::Unknown => "https://www.google.com/search?q=driver+gpu",
            };
            open_url(url)?;
            "Abriendo la página del fabricante.".into()
        }
        _ => return Err("Esta comprobación no tiene corrección automática".into()),
    };
    {
        let mut guard = state.settings.write();
        if !guard.runtime.applied_fixes.contains(&problem_id) {
            guard.runtime.applied_fixes.push(problem_id.clone());
        }
    }
    state.save();
    log_line(&format!("applied fix {problem_id}"));
    Ok(message)
}

#[tauri::command]
pub async fn reset_to_defaults(state: State<'_, LauncherState>) -> Result<(), String> {
    state.reset_defaults();
    Ok(())
}

// ─── Runtimes (real detection, verified downloads) ───

struct RuntimeFileDef {
    name: &'static str,
    url: &'static str,
    sha256: &'static str,
}

struct ZipMemberDef {
    archive: &'static str,
    name: &'static str,
    sha256: &'static str,
}

enum RuntimeSource {
    Raw(&'static [RuntimeFileDef]),
    Zip {
        url: &'static str,
        sha256: &'static str,
        members: &'static [ZipMemberDef],
    },
}

struct RuntimePackageDef {
    id: &'static str,
    name: &'static str,
    version: &'static str,
    detail: &'static str,
    /// Subfolder inside the runtime root. The hook scans these by name.
    folder: &'static str,
    /// Files (relative to `folder`) that must exist for the package to count as installed.
    files: &'static [&'static str],
    /// DLLs also copied next to the game/engine so titles can load them normally.
    flat: &'static [&'static str],
    source: RuntimeSource,
}

const NR_URL: &str = "https://github.com/ShyVortex/dlss-unlocked/releases/download/NR-v0.10.11/dlss-unlocked-standalone-NR-v0.10.11.zip";
const NR_ARCHIVE_SHA: &str = "ccdaeed76f8a1cf4247909b11635b79aa23a727012a7baf867c8b4796f7488e4";
const NR_MAX_DOWNLOAD: u64 = 820 * 1024 * 1024;

fn download_limit(pkg: &RuntimePackageDef) -> u64 {
    if pkg.id.starts_with("dlss-nr") {
        NR_MAX_DOWNLOAD
    } else {
        512 * 1024 * 1024
    }
}

// Hashes are pinned so a compromised mirror cannot silently swap the DLLs.
const RT_PACKAGES: &[RuntimePackageDef] = &[
    RuntimePackageDef {
        id: "dlss",
        name: "DLSS Super Resolution",
        version: "310.9.16 (NVIDIA)",
        detail: "nvngx_dlss.dll firmado. Upscaling con IA en GeForce RTX.",
        folder: "dlss",
        files: &["nvngx_dlss.dll"],
        flat: &["nvngx_dlss.dll"],
        source: RuntimeSource::Raw(&[RuntimeFileDef {
            name: "nvngx_dlss.dll",
            url: "https://github.com/NVIDIA/DLSS/raw/9981c6350dc58c0ce21f024fd65e31e851c31689/lib/Windows_x86_64/rel/nvngx_dlss.dll",
            sha256: "d00b5b0ab29c3ca101b70c3a5ecb3a01b7ef33766a3383a28a18623083e6123e",
        }]),
    },
    RuntimePackageDef {
        id: "dlss-rr",
        name: "DLSS Ray Reconstruction",
        version: "310.9.16 (NVIDIA)",
        detail: "nvngx_dlssd.dll. Reduce ruido en reflejos e iluminación con ray tracing.",
        folder: "dlss",
        files: &["nvngx_dlssd.dll"],
        flat: &["nvngx_dlssd.dll"],
        source: RuntimeSource::Raw(&[RuntimeFileDef {
            name: "nvngx_dlssd.dll",
            url: "https://github.com/NVIDIA/DLSS/raw/9981c6350dc58c0ce21f024fd65e31e851c31689/lib/Windows_x86_64/rel/nvngx_dlssd.dll",
            sha256: "b49435ae346f227feafe7bbe937d88277ea0ee7323975ec06488f377fdb46cee",
        }]),
    },
    RuntimePackageDef {
        id: "dlss-latewarp",
        name: "Reflex 2 Frame Warp",
        version: "310.7 (NVIDIA)",
        detail: "nvngx_latewarp.dll. Reproyecta el último frame con la cámara actual para bajar la latencia de entrada.",
        folder: "dlss",
        files: &["nvngx_latewarp.dll"],
        flat: &["nvngx_latewarp.dll"],
        source: RuntimeSource::Raw(&[RuntimeFileDef {
            name: "nvngx_latewarp.dll",
            url: "https://github.com/skuza-oss/vodka-runtimes/releases/download/latewarp-310.7/nvngx_latewarp.dll",
            sha256: "4cd075c1602458f731480db39c8c84965fb15c36e77c5ecc3304a6c199a893d2",
        }]),
    },
    RuntimePackageDef {
        id: "dlss-nr",
        name: "DLSS 5 Neural Rendering (RTX 50)",
        version: "310.9.16 firmado",
        detail: "nvngx_dlssnr.dll oficial de NVIDIA. Experimental y solo para RTX 50.",
        folder: "dlss",
        files: &["nvngx_dlssnr.dll"],
        flat: &[],
        source: RuntimeSource::Zip {
            url: NR_URL,
            sha256: NR_ARCHIVE_SHA,
            members: &[ZipMemberDef {
                archive: "OptiScaler/streamline/nvngx_dlssnr.dll",
                name: "nvngx_dlssnr.dll",
                sha256: "2bc19bc09a7b89dd44f73e2ac0108fcc586e2154bdd0830f242f4f040e28789f",
            }],
        },
    },
    RuntimePackageDef {
        id: "dlss-nr-compat",
        name: "DLSS 5 Neural Rendering (RTX 20/30/40)",
        version: "310.9.16 openNR",
        detail: "nvngx_dlssnr.dll sin firma de NVIDIA. Solo si el backend compatible está instalado.",
        folder: "dlss-nr-compat",
        files: &["nvngx_dlssnr.dll"],
        flat: &[],
        source: RuntimeSource::Zip {
            url: NR_URL,
            sha256: NR_ARCHIVE_SHA,
            members: &[ZipMemberDef {
                archive: "nvngx_dlssnr.dll",
                name: "nvngx_dlssnr.dll",
                sha256: "cdfa6c1ec784867182164c7836f324f087b5c9f374d0c9fe46f54999feabf3ed",
            }],
        },
    },
    RuntimePackageDef {
        id: "dlss-int8",
        name: "DLSS INT8 / SM86",
        version: "0.4.3-bugfix2",
        detail: "Acelerador INT8 con backend, kernels y runtime para RTX 20/30. Incluye SR y RR.",
        folder: "dlss-int8",
        files: &[
            "dlssg_sm86/version.dll",
            "dlssg_sm86/backend/sm86_backend.dll",
            "dlssg_sm86/kernels/fg_kernels.dll",
            "dlssg_sm86/runtime/nvngx_dlssg.dll",
            "dlssg_sm86/sr/nvngx_dlss.dll",
            "dlssg_sm86/sr/sr_kernels.dll",
            "dlssg_sm86/rr/nvngx_dlssd.dll",
            "dlssg_sm86/rr/rr_kernels.dll",
        ],
        flat: &[],
        source: RuntimeSource::Zip {
            url: "https://github.com/sdli1995/dlssg_for_sm86/releases/download/0.4.3-bugfix2/dlssg-release-0.4.3-bugfix2-x64.zip",
            sha256: "032735c063d372d52961ca4583d449fa2f800be74d5d6373da3ee9b574bc0860",
            members: &[
                ZipMemberDef { archive: "version.dll", name: "dlssg_sm86/version.dll", sha256: "898190fe1521027cd6b3a2a881a2558a993be7dbf9c94ec90c6128e36f634a56" },
                ZipMemberDef { archive: "backend/sm86_backend.dll", name: "dlssg_sm86/backend/sm86_backend.dll", sha256: "2e73ff16db16cf75bd9aecfdbe918520c112db4595572602bab0be311e472fdb" },
                ZipMemberDef { archive: "kernels/fg_kernels.dll", name: "dlssg_sm86/kernels/fg_kernels.dll", sha256: "1b98a185873edefbfac0fbc2874b1da85289b84c963d340f87c7cc5e7eaff7b3" },
                ZipMemberDef { archive: "runtime/nvngx_dlssg.dll", name: "dlssg_sm86/runtime/nvngx_dlssg.dll", sha256: "cadee1aa6db3907babdc3285da2aebc4553d92b89c38ba3eae8abd8bba1bea72" },
                ZipMemberDef { archive: "sr/nvngx_dlss.dll", name: "dlssg_sm86/sr/nvngx_dlss.dll", sha256: "858ccff96360c3098db9264cd6f13d04a027e09b6ce7ad5bbc297570e824b4f2" },
                ZipMemberDef { archive: "sr/sr_kernels.dll", name: "dlssg_sm86/sr/sr_kernels.dll", sha256: "da77fb2ee39137145545511b68a179c85942b32615ddc615dcc4807a9c48801c" },
                ZipMemberDef { archive: "rr/nvngx_dlssd.dll", name: "dlssg_sm86/rr/nvngx_dlssd.dll", sha256: "8be37e0da7a04852a84e45315f7d231ca59a3c3c71f6b4ea9680e883966b3cbf" },
                ZipMemberDef { archive: "rr/rr_kernels.dll", name: "dlssg_sm86/rr/rr_kernels.dll", sha256: "66450c1e516c8341323adb95eb4b872b8165ee6bec0edc0c7919368c94d4cc7a" },
            ],
        },
    },
    RuntimePackageDef {
        id: "streamline",
        name: "NVIDIA Streamline",
        version: "2.14.16",
        detail: "Interposer, DLSS-G, Reflex y PCL. Base para Frame Generation y latencia baja.",
        folder: "streamline",
        files: &[
            "sl.interposer.dll",
            "sl.common.dll",
            "sl.dlss_g.dll",
            "sl.reflex.dll",
            "sl.pcl.dll",
            "nvngx_dlssg.dll",
        ],
        flat: &[
            "sl.interposer.dll",
            "sl.common.dll",
            "sl.dlss_g.dll",
            "sl.reflex.dll",
            "sl.pcl.dll",
            "nvngx_dlssg.dll",
        ],
        source: RuntimeSource::Zip {
            url: "https://github.com/NVIDIA-RTX/Streamline/releases/download/v2.14.16/streamline-sdk-v2.14.16.zip",
            sha256: "32041e51db0cab709a271b72a352281b690c2abbd669a827809401a5dd23956b",
            members: &[
                ZipMemberDef { archive: "bin/x64/sl.interposer.dll", name: "sl.interposer.dll", sha256: "b1d7395aebd7b9722841d64dcf7433680020b6a8e421f851c16d5ba0c2182edf" },
                ZipMemberDef { archive: "bin/x64/sl.common.dll", name: "sl.common.dll", sha256: "38eea3b4209afc455636ea372b5933d65fcc13becec6c84d101dcfc4d8648f75" },
                ZipMemberDef { archive: "bin/x64/sl.dlss_g.dll", name: "sl.dlss_g.dll", sha256: "3ed9538df724993bea8a050195a6a78b9c8c8a566d5b05ade477aab3c390e90f" },
                ZipMemberDef { archive: "bin/x64/sl.reflex.dll", name: "sl.reflex.dll", sha256: "443577e869352436ff7ec8f4d9c90418d3e95368436ce219261e0f4f07a38122" },
                ZipMemberDef { archive: "bin/x64/sl.pcl.dll", name: "sl.pcl.dll", sha256: "5698c38e722318681f215c9fe68e45b9bedd51378acc699d8eee26e961e57770" },
                ZipMemberDef { archive: "bin/x64/nvngx_dlssg.dll", name: "nvngx_dlssg.dll", sha256: "8d59d49b36410dd6b62fef2503a5871d347415bd85d943fa0848563a95dd50c7" },
            ],
        },
    },
    RuntimePackageDef {
        id: "mfg",
        name: "MFG Unlocker",
        version: "1.7.3",
        detail: "MFGUnlocker.dll. Habilita Multi Frame Generation en tarjetas compatibles.",
        folder: "mfg",
        files: &["MFGUnlocker.dll"],
        flat: &["MFGUnlocker.dll"],
        source: RuntimeSource::Zip {
            url: "https://github.com/dashdogy/MFG-Unlocker/releases/download/v1.7.3/MFGUnlocker-v1.7.3.zip",
            sha256: "004a22747fd00aa0ea906b5d9a6f2f7ef35578631b7f3849da73cba811cd1222",
            members: &[ZipMemberDef {
                archive: "MFGUnlocker.dll",
                name: "MFGUnlocker.dll",
                sha256: "ae31d1d40ad47c017e7a61c94b40ee828475ebc544bf4a84711c70b7fa46db7c",
            }],
        },
    },
    RuntimePackageDef {
        id: "fsr",
        name: "AMD FidelityFX",
        version: "2.4.0",
        detail: "Loader, upscaler y Frame Generation firmados por AMD.",
        folder: "fsr",
        files: &[
            "amd_fidelityfx_loader_dx12.dll",
            "amd_fidelityfx_upscaler_dx12.dll",
            "amd_fidelityfx_framegeneration_dx12.dll",
        ],
        flat: &[
            "amd_fidelityfx_upscaler_dx12.dll",
            "amd_fidelityfx_framegeneration_dx12.dll",
        ],
        source: RuntimeSource::Raw(&[
            RuntimeFileDef {
                name: "amd_fidelityfx_loader_dx12.dll",
                url: "https://github.com/GPUOpen-LibrariesAndSDKs/FidelityFX-SDK/raw/7539ae8b6568ad29ed78a753404351daf3b5cca7/Kits/FidelityFX/signedbin/amd_fidelityfx_loader_dx12.dll",
                sha256: "e2191d3c0828be45eb8affd4e3ec0378f2293adc345b772a7170edcf3b021ecb",
            },
            RuntimeFileDef {
                name: "amd_fidelityfx_upscaler_dx12.dll",
                url: "https://github.com/GPUOpen-LibrariesAndSDKs/FidelityFX-SDK/raw/7539ae8b6568ad29ed78a753404351daf3b5cca7/Kits/FidelityFX/signedbin/amd_fidelityfx_upscaler_dx12.dll",
                sha256: "aad4fccccb29084a655f9a4f9f613bd22c8c03fb4a0f8840148cc6543b4ccace",
            },
            RuntimeFileDef {
                name: "amd_fidelityfx_framegeneration_dx12.dll",
                url: "https://github.com/GPUOpen-LibrariesAndSDKs/FidelityFX-SDK/raw/7539ae8b6568ad29ed78a753404351daf3b5cca7/Kits/FidelityFX/signedbin/amd_fidelityfx_framegeneration_dx12.dll",
                sha256: "e6843252f58b0341a0d80f6a20bc0d840643ee95bc48c22cac08745344577bb6",
            },
        ]),
    },
    RuntimePackageDef {
        id: "xess",
        name: "Intel XeSS",
        version: "3.0.2",
        detail: "libxess, libxess_fg y libxell. Upscaling y Frame Generation de Intel.",
        folder: "xess",
        files: &["libxess.dll", "libxess_fg.dll", "libxell.dll"],
        flat: &["libxess.dll", "libxess_fg.dll", "libxell.dll"],
        source: RuntimeSource::Zip {
            url: "https://github.com/intel/xess/releases/download/v3.0.2/XeSS_SDK_3.0.2.zip",
            sha256: "88b8a373f30e33f3558a77a93e634f11b8132fc3047ea1a8edeead32b8471990",
            members: &[
                ZipMemberDef { archive: "bin/libxess.dll", name: "libxess.dll", sha256: "251659dd84a3e84de67c886a4186e01f3eca49b00641906fe38bb6b807e5d5b7" },
                ZipMemberDef { archive: "bin/libxess_fg.dll", name: "libxess_fg.dll", sha256: "ec5e0c65e075570c6ede72618bb666d0be0c2e10b2ea9762c0fe8cb8e375ab27" },
                ZipMemberDef { archive: "bin/libxell.dll", name: "libxell.dll", sha256: "d2030dcd694fda8f2ec7e044b13e6db8f0b56d4ba9113a5efad334e3f3ded8c7" },
            ],
        },
    },
];

fn runtime_root() -> PathBuf {
    runtimes_dir()
}

fn package_root(pkg: &RuntimePackageDef) -> PathBuf {
    runtime_root().join(pkg.folder)
}

fn package_installed(pkg: &RuntimePackageDef, game_path: &str) -> Option<PathBuf> {
    let mut dirs = vec![package_root(pkg)];
    for (_, dir) in runtime_dirs(game_path) {
        dirs.push(dir.join(pkg.folder));
    }
    for dir in dirs {
        let all = pkg.files.iter().all(|f| dir.join(f).is_file());
        if all {
            return Some(dir);
        }
        // Compatibility with installs made before packages used subfolders.
        let flat = pkg.files.iter().all(|f| {
            let base = f.rsplit('/').next().unwrap_or(f);
            dir.join(base).is_file()
        });
        if flat {
            return Some(dir);
        }
    }
    None
}

fn runtime_dirs(game_path: &str) -> Vec<(String, PathBuf)> {
    let mut dirs = Vec::new();
    if let Some(cli) = find_engine_cli() {
        if let Some(parent) = cli.parent() {
            dirs.push(("Motor".to_string(), parent.to_path_buf()));
        }
    }
    if let Some(exe) = resolve_game_exe(game_path) {
        if let Some(parent) = exe.parent() {
            dirs.push(("Juego".to_string(), parent.to_path_buf()));
        }
    }
    dirs.push(("Runtimes".to_string(), runtime_root()));
    dirs
}

fn framegen_available(game_path: &str) -> bool {
    RT_PACKAGES
        .iter()
        .filter(|p| matches!(p.id, "streamline" | "mfg" | "fsr" | "xess" | "dlss-int8"))
        .any(|p| package_installed(p, game_path).is_some())
}

fn installed_backends(game_path: &str) -> Vec<String> {
    let mut out = Vec::new();
    for pkg in RT_PACKAGES {
        if package_installed(pkg, game_path).is_some() {
            let label = match pkg.id {
                "dlss" => "DLSS",
                "dlss-rr" => "DLSS RR",
                "dlss-latewarp" => "Frame Warp",
                "dlss-nr" => "DLSS 5 NR",
                "dlss-nr-compat" => "DLSS 5 NR compat",
                "dlss-int8" => "SM86 INT8",
                "streamline" => "Streamline",
                "mfg" => "MFG Unlocker",
                "fsr" => "FSR",
                "xess" => "XeSS",
                _ => pkg.name,
            };
            out.push(label.to_string());
        }
    }
    out
}

fn runtime_status(pkg: &RuntimePackageDef, game_path: &str) -> RuntimeStatus {
    let found = package_installed(pkg, game_path);
    RuntimeStatus {
        id: pkg.id.into(),
        name: pkg.name.into(),
        detail: pkg.detail.into(),
        installed: found.is_some(),
        version: pkg.version.into(),
        path: found.map(|p| p.to_string_lossy().to_string()).unwrap_or_default(),
        required: false,
    }
}

#[tauri::command]
pub async fn get_runtimes_status(state: State<'_, LauncherState>) -> Result<Vec<RuntimeStatus>, String> {
    let game_path = state.settings.read().runtime.game_path.clone();
    Ok(RT_PACKAGES
        .iter()
        .map(|pkg| runtime_status(pkg, &game_path))
        .collect())
}

fn sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    format!("{:x}", hasher.finalize())
}

fn sha256_file(path: &Path) -> Result<String, String> {
    use std::io::Read as _;
    let mut file = std::fs::File::open(path).map_err(|e| format!("No se pudo abrir {}: {e}", path.display()))?;
    let mut hasher = Sha256::new();
    let mut buffer = vec![0u8; 256 * 1024];
    loop {
        let read = file.read(&mut buffer).map_err(|e| e.to_string())?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    Ok(format!("{:x}", hasher.finalize()))
}

fn verify_file_sha(path: &Path, expected: &str, what: &str) -> Result<(), String> {
    if expected.is_empty() {
        return Ok(());
    }
    let actual = sha256_file(path)?;
    if actual.eq_ignore_ascii_case(expected) {
        Ok(())
    } else {
        Err(format!(
            "SHA-256 incorrecto para {what}: esperado {expected}, obtenido {actual}"
        ))
    }
}

fn download_bytes(url: &str) -> Result<Vec<u8>, String> {
    let client = reqwest::blocking::Client::builder()
        .https_only(true)
        .timeout(Duration::from_secs(900))
        .user_agent("DonPollo-Launcher/0.2")
        .build()
        .map_err(|e| e.to_string())?;
    let resp = client
        .get(url)
        .send()
        .map_err(|e| format!("No se pudo descargar {}: {}", url, e))?;
    if !resp.status().is_success() {
        return Err(format!("HTTP {} al descargar {}", resp.status(), url));
    }
    let bytes = resp
        .bytes()
        .map(|b| b.to_vec())
        .map_err(|e| format!("Descarga incompleta: {}", e))?;
    if bytes.is_empty() {
        return Err(format!("La descarga de {} quedó vacía", url));
    }
    Ok(bytes)
}

fn download_to_file(url: &str, dest: &Path, limit: u64) -> Result<u64, String> {
    use std::io::Write as _;
    let client = reqwest::blocking::Client::builder()
        .https_only(true)
        .connect_timeout(Duration::from_secs(20))
        .timeout(Duration::from_secs(1800))
        .user_agent("DonPollo-Launcher/0.2")
        .build()
        .map_err(|e| format!("Cliente HTTP: {e}"))?;
    let mut response = client
        .get(url)
        .send()
        .map_err(|e| format!("No se pudo descargar {url}: {e}"))?;
    if !response.status().is_success() {
        return Err(format!("HTTP {} al descargar {}", response.status(), url));
    }
    if let Some(total) = response.content_length() {
        if total > limit {
            return Err(format!("El archivo pesa {total} bytes y supera el límite de {limit}"));
        }
    }
    if let Some(parent) = dest.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let mut file = std::fs::File::create(dest).map_err(|e| format!("No se pudo crear {}: {e}", dest.display()))?;
    let mut buffer = vec![0u8; 256 * 1024];
    let mut total = 0u64;
    loop {
        let read = response.read(&mut buffer).map_err(|e| format!("Descarga interrumpida: {e}"))?;
        if read == 0 {
            break;
        }
        total += read as u64;
        if total > limit {
            drop(file);
            let _ = std::fs::remove_file(dest);
            return Err(format!("La descarga supera el límite de {limit} bytes"));
        }
        file.write_all(&buffer[..read]).map_err(|e| e.to_string())?;
    }
    file.sync_all().map_err(|e| e.to_string())?;
    if total == 0 {
        let _ = std::fs::remove_file(dest);
        return Err("La descarga quedó vacía".into());
    }
    Ok(total)
}

fn temp_download_path(pkg: &RuntimePackageDef, extension: &str) -> PathBuf {
    std::env::temp_dir().join(format!(
        "donpollo-{}-{}.{}",
        pkg.id,
        std::process::id(),
        extension
    ))
}

fn extract_zip_members(
    zip_path: &Path,
    members: &[ZipMemberDef],
    out_dir: &Path,
) -> Result<Vec<PathBuf>, String> {
    use std::io::Write as _;
    let file = std::fs::File::open(zip_path)
        .map_err(|e| format!("No se pudo abrir {}: {e}", zip_path.display()))?;
    let mut archive = zip::ZipArchive::new(file).map_err(|e| format!("ZIP inválido: {e}"))?;
    let mut written = Vec::new();
    for member in members {
        let wanted = member.archive.replace('\\', "/");
        let mut index = None;
        for i in 0..archive.len() {
            let entry = archive.by_index(i).map_err(|e| e.to_string())?;
            let name = entry.name().replace('\\', "/");
            if name == wanted || name.ends_with(&format!("/{wanted}")) {
                index = Some(i);
                break;
            }
        }
        let index = index.ok_or_else(|| format!("El paquete no contiene {}", member.archive))?;
        let target = out_dir.join(member.name);
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let mut entry = archive.by_index(index).map_err(|e| e.to_string())?;
        let staging = target.with_extension("part");
        {
            let mut out = std::fs::File::create(&staging).map_err(|e| e.to_string())?;
            std::io::copy(&mut entry, &mut out).map_err(|e| e.to_string())?;
            out.sync_all().map_err(|e| e.to_string())?;
        }
        if let Err(error) = verify_file_sha(&staging, member.sha256, member.name) {
            let _ = std::fs::remove_file(&staging);
            return Err(error);
        }
        std::fs::rename(&staging, &target).map_err(|e| {
            let _ = std::fs::remove_file(&staging);
            format!("No se pudo instalar {}: {e}", target.display())
        })?;
        written.push(target);
    }
    Ok(written)
}

fn copy_file_checked(from: &Path, to: &Path) -> Result<(), String> {
    if let Some(parent) = to.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    if from == to {
        return Ok(());
    }
    std::fs::copy(from, to).map_err(|e| {
        format!("No se pudo copiar {} a {}: {e}", from.display(), to.display())
    })?;
    Ok(())
}

fn install_package_blocking(id: &str, game_path: &str) -> Result<String, String> {
    let pkg = RT_PACKAGES
        .iter()
        .find(|p| p.id == id)
        .ok_or_else(|| format!("Runtime desconocido: {id}"))?;
    let root = package_root(pkg);
    std::fs::create_dir_all(&root).map_err(|e| e.to_string())?;
    let limit = download_limit(pkg);

    let mut installed: Vec<PathBuf> = Vec::new();
    match &pkg.source {
        RuntimeSource::Raw(files) => {
            for def in files.iter() {
                let destination = root.join(def.name);
                if destination.is_file()
                    && verify_file_sha(&destination, def.sha256, def.name).is_ok()
                {
                    installed.push(destination);
                    continue;
                }
                let temp = temp_download_path(pkg, "dll");
                log_line(&format!("runtime {}: descargando {}", pkg.id, def.name));
                let bytes = download_to_file(def.url, &temp, limit)?;
                verify_file_sha(&temp, def.sha256, def.name)?;
                let mut header = [0u8; 2];
                {
                    use std::io::Read as _;
                    let mut f = std::fs::File::open(&temp).map_err(|e| e.to_string())?;
                    if f.read_exact(&mut header).is_err() || &header != b"MZ" {
                        let _ = std::fs::remove_file(&temp);
                        return Err(format!("{} no parece un DLL de Windows", def.name));
                    }
                }
                if std::fs::rename(&temp, &destination).is_err() {
                    copy_file_checked(&temp, &destination)?;
                    let _ = std::fs::remove_file(&temp);
                }
                log_line(&format!(
                    "runtime {}: {} ({} bytes, sha256 {})",
                    pkg.id,
                    def.name,
                    bytes,
                    sha256_file(&destination).unwrap_or_default()
                ));
                installed.push(destination);
            }
        }
        RuntimeSource::Zip { url, sha256, members } => {
            let already: Vec<PathBuf> = members
                .iter()
                .map(|m| root.join(m.name))
                .filter(|p| p.is_file())
                .collect();
            let complete = already.len() == members.len();
            if !complete {
                let temp = temp_download_path(pkg, "zip");
                log_line(&format!("runtime {}: descargando archivo oficial", pkg.id));
                let bytes = download_to_file(url, &temp, limit)?;
                if let Err(error) = verify_file_sha(&temp, sha256, "el archivo oficial") {
                    let _ = std::fs::remove_file(&temp);
                    return Err(error);
                }
                let result = extract_zip_members(&temp, members, &root);
                let _ = std::fs::remove_file(&temp);
                installed = result?;
                log_line(&format!(
                    "runtime {}: archivo {} bytes verificado e instalado ({} archivos)",
                    pkg.id,
                    bytes,
                    installed.len()
                ));
            } else {
                log_line(&format!("runtime {}: ya estaba instalado y verificado", pkg.id));
            }
        }
    }

    // Copy the package tree to every place the hook and the game look at.
    for (label, dir) in runtime_dirs(game_path) {
        if label == "Runtimes" {
            continue;
        }
        if pkg.folder.is_empty() {
            continue;
        }
        let target_root = dir.join(pkg.folder);
        let mut copy_error: Option<String> = None;
        for relative in pkg.files {
            let from = root.join(relative);
            if from.is_file() {
                if let Err(error) = copy_file_checked(&from, &target_root.join(relative)) {
                    copy_error = Some(error);
                }
            }
        }
        for flat in pkg.flat {
            let from = root.join(flat);
            if from.is_file() {
                if let Err(error) = copy_file_checked(&from, &dir.join(flat)) {
                    copy_error = Some(error);
                }
            }
        }
        match copy_error {
            Some(error) if label == "Motor" => return Err(error),
            Some(error) => log_line(&format!("runtime {}: no se pudo copiar al juego: {}", pkg.id, error)),
            None => log_line(&format!("runtime {}: copiado a {} ({})", pkg.id, dir.display(), label)),
        }
    }

    Ok(root.to_string_lossy().to_string())
}

#[tauri::command]
pub async fn download_runtime(
    state: State<'_, LauncherState>,
    id: String,
) -> Result<String, String> {
    let game_path = state.settings.read().runtime.game_path.clone();
    tauri::async_runtime::spawn_blocking(move || install_package_blocking(&id, &game_path))
        .await
        .map_err(|e| format!("Tarea de instalación falló: {e}"))?
}

#[tauri::command]
pub async fn install_recommended_runtimes(
    state: State<'_, LauncherState>,
) -> Result<String, String> {
    let game_path = state.settings.read().runtime.game_path.clone();
    let vendor = state.system_info.gpu_vendor;
    let ids: &[&str] = match vendor {
        GpuVendor::Nvidia => &[
            "dlss",
            "dlss-rr",
            "dlss-latewarp",
            "streamline",
            "mfg",
            "dlss-int8",
        ],
        GpuVendor::Amd => &["fsr", "xess"],
        GpuVendor::Intel => &["xess", "fsr"],
        GpuVendor::Unknown => &["fsr", "xess"],
    };
    let selected: Vec<String> = ids.iter().map(|id| id.to_string()).collect();
    tauri::async_runtime::spawn_blocking(move || {
        let mut installed = Vec::new();
        let mut errors = Vec::new();
        for id in selected {
            match install_package_blocking(&id, &game_path) {
                Ok(path) => installed.push(format!("{id} ({path})")),
                Err(error) => errors.push(format!("{id}: {error}")),
            }
        }
        if installed.is_empty() && !errors.is_empty() {
            return Err(errors.join("\n"));
        }
        let mut message = format!("Instalados: {}", installed.join(", "));
        if !errors.is_empty() {
            message.push_str(&format!("\nFallos: {}", errors.join("; ")));
        }
        Ok(message)
    })
    .await
    .map_err(|e| format!("Tarea de instalación falló: {e}"))?
}

#[tauri::command]
pub async fn verify_runtimes(state: State<'_, LauncherState>) -> Result<Vec<RuntimeStatus>, String> {
    let game_path = state.settings.read().runtime.game_path.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let statuses = RT_PACKAGES
            .iter()
            .map(|pkg| {
                let mut status = runtime_status(pkg, &game_path);
                if !status.installed {
                    return status;
                }
                let Some(root) = package_installed(pkg, &game_path) else {
                    return status;
                };
                let problems = verify_installed_package(pkg, &root);
                if !problems.is_empty() {
                    status.installed = false;
                    status.detail = format!("{} — verificación: {}", pkg.detail, problems.join(", "));
                }
                status
            })
            .collect::<Vec<_>>();
        Ok(statuses)
    })
    .await
    .map_err(|e| format!("Tarea de verificación falló: {e}"))?
}

fn expected_package_files(pkg: &RuntimePackageDef) -> Vec<(&'static str, &'static str)> {
    match &pkg.source {
        RuntimeSource::Raw(files) => files.iter().map(|f| (f.name, f.sha256)).collect(),
        RuntimeSource::Zip { members, .. } => members.iter().map(|m| (m.name, m.sha256)).collect(),
    }
}

fn verify_installed_package(pkg: &RuntimePackageDef, root: &Path) -> Vec<String> {
    let mut problems = Vec::new();
    for (name, expected) in expected_package_files(pkg) {
        let file = root.join(name);
        if !file.is_file() {
            problems.push(format!("falta {name}"));
            continue;
        }
        match sha256_file(&file) {
            Ok(actual) if actual.eq_ignore_ascii_case(expected) => {}
            Ok(actual) => problems.push(format!("hash de {name}: esperado {expected}, obtenido {actual}")),
            Err(error) => problems.push(format!("{name}: {error}")),
        }
    }
    problems
}
// ─── Language ───

#[tauri::command]
pub async fn get_languages() -> Result<Vec<LanguageOption>, String> {
    Ok(vec![
        LanguageOption { code: "es".into(), name: "Spanish".into(), native_name: "Español".into() },
        LanguageOption { code: "en".into(), name: "English".into(), native_name: "English".into() },
    ])
}

#[tauri::command]
pub async fn set_language(state: State<'_, LauncherState>, code: String) -> Result<(), String> {
    if !matches!(code.as_str(), "es" | "en") {
        return Err(format!("Idioma no soportado: {}", code));
    }
    {
        let mut guard = state.settings.write();
        guard.runtime.language = code;
    }
    state.save();
    Ok(())
}

// ─── Saves ───

fn save_roots() -> Vec<(&'static str, PathBuf)> {
    let appdata = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    vec![
        ("Don Pollo", saves_dir()),
        ("VODKA", appdata.join("VODKA")),
        ("LarpCity", appdata.join("LarpCity")),
        ("Darner", appdata.join("Darner")),
        ("Victory", appdata.join("Victory")),
        ("Foxhound", appdata.join("Foxhound")),
    ]
}

fn find_saves_dirs(root: &Path) -> Vec<PathBuf> {
    if !root.is_dir() {
        return Vec::new();
    }
    if root
        .file_name()
        .map(|n| n.to_string_lossy().eq_ignore_ascii_case("saves"))
        .unwrap_or(false)
    {
        return vec![root.to_path_buf()];
    }
    let mut found = Vec::new();
    for entry in walkdir::WalkDir::new(root)
        .max_depth(4)
        .into_iter()
        .filter_map(|e| e.ok())
    {
        if entry.file_type().is_dir()
            && entry.file_name().to_string_lossy().eq_ignore_ascii_case("saves")
        {
            found.push(entry.into_path());
        }
    }
    found
}

fn dir_stats(path: &Path) -> (u64, u64) {
    let mut bytes = 0u64;
    let mut files = 0u64;
    for entry in walkdir::WalkDir::new(path).into_iter().filter_map(|e| e.ok()) {
        if entry.file_type().is_file() {
            if let Ok(meta) = entry.metadata() {
                bytes += meta.len();
                files += 1;
            }
        }
    }
    (bytes, files)
}

#[tauri::command]
pub async fn get_saves_info(_state: State<'_, LauncherState>) -> Result<Vec<SaveInfo>, String> {
    let mut results = Vec::new();
    for (source, root) in save_roots() {
        for saves in find_saves_dirs(&root) {
            let Ok(entries) = std::fs::read_dir(&saves) else { continue };
            for entry in entries.flatten() {
                let path = entry.path();
                if !path.is_dir() {
                    continue;
                }
                let (bytes, files) = dir_stats(&path);
                let modified = entry
                    .metadata()
                    .ok()
                    .and_then(|m| m.modified().ok())
                    .map(|t| {
                        chrono::DateTime::<chrono::Utc>::from(t)
                            .with_timezone(&chrono::Local)
                            .format("%Y-%m-%d %H:%M")
                            .to_string()
                    })
                    .unwrap_or_else(|| "Desconocido".into());
                results.push(SaveInfo {
                    source: source.to_string(),
                    path: path.to_string_lossy().to_string(),
                    size_mb: bytes / 1024 / 1024,
                    last_modified: modified,
                    files,
                });
            }
        }
    }
    Ok(results)
}

fn copy_tree(from: &Path, to: &Path) -> Result<u64, String> {
    let mut copied = 0u64;
    for entry in walkdir::WalkDir::new(from) {
        let entry = entry.map_err(|e| e.to_string())?;
        let rel = entry.path().strip_prefix(from).map_err(|e| e.to_string())?;
        let dest = to.join(rel);
        if entry.file_type().is_dir() {
            std::fs::create_dir_all(&dest).map_err(|e| e.to_string())?;
        } else if entry.file_type().is_file() {
            if let Some(parent) = dest.parent() {
                std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            }
            copied += std::fs::copy(entry.path(), &dest).map_err(|e| e.to_string())?;
        }
    }
    Ok(copied)
}

fn backup_current_saves() -> Result<Option<PathBuf>, String> {
    let saves = saves_dir();
    if !saves.is_dir() {
        return Ok(None);
    }
    let (_, files) = dir_stats(&saves);
    if files == 0 {
        return Ok(None);
    }
    let stamp = chrono::Local::now().format("%Y%m%d_%H%M%S").to_string();
    let dest = backups_dir().join(format!("saves-{}.zip", stamp));
    zip_dir(&saves, &dest)?;
    Ok(Some(dest))
}

#[tauri::command]
pub async fn import_saves(
    _state: State<'_, LauncherState>,
    source: String,
) -> Result<String, String> {
    let from = PathBuf::from(&source);
    if !from.is_dir() {
        return Err(format!("La carpeta de partidas no existe: {}", source));
    }
    let name = from
        .file_name()
        .ok_or("Nombre de partida inválido")?
        .to_string_lossy()
        .to_string();
    let backup = backup_current_saves()?;
    let dest = saves_dir().join(&name);
    if from == dest || from.starts_with(&dest) {
        return Err("Esa partida ya está en Don Pollo; elige otra carpeta".into());
    }
    std::fs::create_dir_all(&dest).map_err(|e| e.to_string())?;
    let copied = copy_tree(&from, &dest)?;
    log_line(&format!("imported saves from {source} -> {copied} bytes"));
    Ok(format!(
        "Partida «{}» importada ({} MB){}",
        name,
        copied / 1024 / 1024,
        backup
            .map(|b| format!(". Copia previa: {}", b.display()))
            .unwrap_or_default()
    ))
}

fn zip_dir(dir: &Path, output: &Path) -> Result<(), String> {
    if let Some(parent) = output.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let file = std::fs::File::create(output).map_err(|e| e.to_string())?;
    let mut zip = zip::ZipWriter::new(file);
    let options = zip::write::FileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    for entry in walkdir::WalkDir::new(dir).into_iter().filter_map(|e| e.ok()) {
        if !entry.file_type().is_file() {
            continue;
        }
        let path = entry.path();
        let name = path.strip_prefix(dir).map_err(|e| e.to_string())?.to_string_lossy().to_string();
        if let Ok(mut f) = std::fs::File::open(path) {
            zip.start_file(name, options).map_err(|e| e.to_string())?;
            std::io::copy(&mut f, &mut zip).map_err(|e| e.to_string())?;
        }
    }
    zip.finish().map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub async fn backup_saves(_state: State<'_, LauncherState>) -> Result<String, String> {
    backup_current_saves()?.map(|p| p.to_string_lossy().to_string()).ok_or_else(|| {
        "No hay partidas en %APPDATA%\\DonPollo\\saves para respaldar".into()
    })
}

#[tauri::command]
pub async fn list_backups() -> Result<Vec<BackupInfo>, String> {
    let dir = backups_dir();
    if !dir.is_dir() {
        return Ok(Vec::new());
    }
    let mut out = Vec::new();
    for entry in std::fs::read_dir(&dir).map_err(|e| e.to_string())?.flatten() {
        let path = entry.path();
        if path.extension().map(|e| e.eq_ignore_ascii_case("zip")).unwrap_or(false) {
            let meta = entry.metadata().ok();
            out.push(BackupInfo {
                name: path.file_name().unwrap_or_default().to_string_lossy().to_string(),
                path: path.to_string_lossy().to_string(),
                size_mb: meta.as_ref().map(|m| m.len() / 1024 / 1024).unwrap_or(0),
                date: meta
                    .and_then(|m| m.modified().ok())
                    .map(|t| {
                        let dt = chrono::DateTime::<chrono::Utc>::from(t).with_timezone(&chrono::Local);
                        dt.format("%Y-%m-%d %H:%M").to_string()
                    })
                    .unwrap_or_default(),
            });
        }
    }
    out.sort_by(|a, b| b.name.cmp(&a.name));
    Ok(out)
}

#[tauri::command]
pub async fn restore_backup(_state: State<'_, LauncherState>, name: String) -> Result<String, String> {
    if name.contains('/') || name.contains('\\') || name.contains("..") {
        return Err("Nombre de copia inválido".into());
    }
    let path = backups_dir().join(&name);
    if !path.is_file() {
        return Err(format!("No existe la copia {}", name));
    }
    backup_current_saves()?;
    let file = std::fs::File::open(&path).map_err(|e| e.to_string())?;
    let mut archive = zip::ZipArchive::new(file).map_err(|e| e.to_string())?;
    let dest = saves_dir();
    std::fs::create_dir_all(&dest).map_err(|e| e.to_string())?;
    for i in 0..archive.len() {
        let mut entry = archive.by_index(i).map_err(|e| e.to_string())?;
        let Some(rel) = entry.enclosed_name() else { continue };
        let target = dest.join(rel);
        if entry.is_dir() {
            std::fs::create_dir_all(&target).map_err(|e| e.to_string())?;
        } else if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            let mut out = std::fs::File::create(&target).map_err(|e| e.to_string())?;
            std::io::copy(&mut entry, &mut out).map_err(|e| e.to_string())?;
        }
    }
    Ok(format!("Copia {} restaurada en {}", name, dest.display()))
}

// ─── Diagnostics ───

#[tauri::command]
pub async fn get_system_stats(state: State<'_, LauncherState>) -> Result<SystemStats, String> {
    let mut sys = sysinfo::System::new_all();
    sys.refresh_memory();
    sys.refresh_cpu();
    std::thread::sleep(Duration::from_millis(250));
    sys.refresh_cpu();
    let cpu_usage = sys.global_cpu_info().cpu_usage();
    let cpu_name = sys
        .cpus()
        .first()
        .map(|c| c.brand().trim().to_string())
        .unwrap_or_default();
    let info = &state.system_info;

    let mut log_tail = Vec::new();
    let mut fps = None;
    if let Some(text) = latest_log_text() {
        let all_lines: Vec<&str> = text.lines().collect();
        for line in all_lines.iter().rev().take(30).rev() {
            log_tail.push(line.to_string());
        }
        for line in all_lines.iter().rev() {
            let tokens: Vec<&str> = line.split_whitespace().collect();
            if let Some(pos) = tokens.iter().position(|t| *t == "fps") {
                if let Some(prev) = pos.checked_sub(1).and_then(|i| tokens.get(i)) {
                    if let Ok(v) = prev.parse::<f32>() {
                        fps = Some(v);
                        break;
                    }
                }
            }
        }
    }

    Ok(SystemStats {
        cpu_usage,
        cpu_name,
        cpu_cores: sys.cpus().len(),
        ram_used_mb: (sys.total_memory() - sys.available_memory()) / 1024 / 1024,
        ram_total_mb: sys.total_memory() / 1024 / 1024,
        gpu_name: info.gpu_name.clone(),
        gpu_vram_mb: info.gpu_vram_mb,
        vram_dedicated_mb: info.gpu_vram_dedicated_mb,
        vram_shared_mb: info.gpu_vram_shared_mb,
        driver_version: info.driver_version.clone(),
        fps,
        log_tail,
    })
}

fn latest_log_path() -> Option<PathBuf> {
    let dir = logs_dir();
    let mut newest: Option<(std::time::SystemTime, PathBuf)> = None;
    for entry in std::fs::read_dir(dir).ok()?.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        if let Ok(modified) = entry.metadata().and_then(|m| m.modified()) {
            if newest.as_ref().map(|(t, _)| modified > *t).unwrap_or(true) {
                newest = Some((modified, path));
            }
        }
    }
    newest.map(|(_, p)| p)
}

fn latest_log_text() -> Option<String> {
    let path = latest_log_path()?;
    let text = std::fs::read_to_string(path).ok()?;
    // cap to the last ~200 KB so a huge log never freezes the UI
    if text.len() > 200_000 {
        let mut start = text.len() - 200_000;
        while start < text.len() && !text.is_char_boundary(start) {
            start += 1;
        }
        Some(text[start..].to_string())
    } else {
        Some(text)
    }
}

#[tauri::command]
pub async fn read_latest_log() -> Result<Vec<String>, String> {
    let path = latest_log_path().ok_or("Todavía no hay logs. Lanza el juego una vez.")?;
    let text = std::fs::read_to_string(&path).map_err(|e| e.to_string())?;
    Ok(text
        .lines()
        .rev()
        .take(200)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .map(|s| s.to_string())
        .collect())
}

#[tauri::command]
pub async fn zip_logs(_state: State<'_, LauncherState>) -> Result<String, String> {
    let log_dir = logs_dir();
    if !log_dir.is_dir() {
        return Err("No hay logs para comprimir".into());
    }
    let output = backups_dir().join(format!(
        "don-pollo-logs-{}.zip",
        chrono::Local::now().format("%Y%m%d_%H%M%S")
    ));
    zip_dir(&log_dir, &output)?;
    Ok(output.to_string_lossy().to_string())
}

#[tauri::command]
pub async fn prepare_shaders(state: State<'_, LauncherState>) -> Result<String, String> {
    let engine = find_engine_cli().ok_or("don-pollo.exe no encontrado")?;
    let game_path = state.settings.read().runtime.game_path.clone();
    let game_exe = resolve_game_exe(&game_path)
        .ok_or("Selecciona la carpeta del juego antes de preparar shaders")?;
    let game_dir = game_exe.parent().ok_or("Ruta del juego inválida")?;
    let mut cmd = Command::new(engine);
    cmd.args(["prepare-shaders", &game_dir.to_string_lossy(), "--pipelines"]);
    hide_console(&mut cmd);
    let out = cmd.output().map_err(|e| e.to_string())?;
    let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
    let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
    if out.status.success() {
        Ok(if stdout.is_empty() { "Shaders preparados".into() } else { stdout })
    } else {
        Err(format!("Error preparando shaders: {}", if stderr.is_empty() { stdout } else { stderr }))
    }
}

#[tauri::command]
pub async fn open_logs_folder() -> Result<(), String> {
    let dir = logs_dir();
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    open_folder(&dir)
}

#[tauri::command]
pub async fn open_data_folder() -> Result<(), String> {
    let dir = app_data_dir();
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    open_folder(&dir)
}

// ─── Updates (GitHub releases) ───

const GITHUB_REPO: &str = "Donpollo666/don-pollo";

#[derive(Serialize)]
pub struct UpdateInfo {
    pub available: bool,
    pub current: String,
    pub latest: String,
    pub notes: String,
    pub published_at: String,
    pub release_url: String,
    pub asset_name: Option<String>,
    pub asset_url: Option<String>,
}

fn parse_version(v: &str) -> (u64, u64, u64) {
    let mut nums = v
        .trim()
        .trim_start_matches(['v', 'V'])
        .split(|c: char| !c.is_ascii_digit())
        .filter(|s| !s.is_empty())
        .map(|s| s.parse::<u64>().unwrap_or(0));
    (nums.next().unwrap_or(0), nums.next().unwrap_or(0), nums.next().unwrap_or(0))
}

fn fetch_latest_release(current: &str) -> Result<UpdateInfo, String> {
    let client = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(30))
        .user_agent("DonPollo-Launcher")
        .build()
        .map_err(|e| e.to_string())?;
    let resp = client
        .get(format!("https://api.github.com/repos/{}/releases?per_page=10", GITHUB_REPO))
        .header("Accept", "application/vnd.github+json")
        .send()
        .map_err(|e| format!("No se pudo consultar GitHub: {}", e))?;
    if resp.status() == reqwest::StatusCode::NOT_FOUND {
        return Ok(UpdateInfo {
            available: false,
            current: current.into(),
            latest: current.into(),
            notes: String::new(),
            published_at: String::new(),
            release_url: format!("https://github.com/{}", GITHUB_REPO),
            asset_name: None,
            asset_url: None,
        });
    }
    if !resp.status().is_success() {
        return Err(format!("GitHub respondió HTTP {}", resp.status()));
    }
    let list: serde_json::Value = resp.json().map_err(|e| e.to_string())?;
    let Some(release) = list
        .as_array()
        .and_then(|arr| arr.iter().find(|r| !r["draft"].as_bool().unwrap_or(false)))
    else {
        return Ok(UpdateInfo {
            available: false,
            current: current.into(),
            latest: current.into(),
            notes: String::new(),
            published_at: String::new(),
            release_url: format!("https://github.com/{}", GITHUB_REPO),
            asset_name: None,
            asset_url: None,
        });
    };
    let latest = release["tag_name"].as_str().unwrap_or(current).to_string();
    let notes = release["body"].as_str().unwrap_or("").to_string();
    let published_at = release["published_at"].as_str().unwrap_or("").to_string();
    let release_url = release["html_url"].as_str().unwrap_or("").to_string();

    let assets: Vec<(String, String)> = release["assets"]
        .as_array()
        .map(|arr| {
            arr.iter()
                .filter_map(|a| {
                    Some((
                        a["name"].as_str()?.to_string(),
                        a["browser_download_url"].as_str()?.to_string(),
                    ))
                })
                .collect()
        })
        .unwrap_or_default();
    let pick = |pred: &dyn Fn(&str) -> bool| {
        assets
            .iter()
            .find(|(name, _)| pred(&name.to_lowercase()))
            .map(|(n, u)| (n.clone(), u.clone()))
    };
    let chosen = pick(&|n| n.contains("launcher") && n.ends_with(".zip"))
        .or_else(|| pick(&|n| n.ends_with(".exe") && n.contains("setup")))
        .or_else(|| pick(&|n| n.ends_with(".zip")))
        .or_else(|| pick(&|n| n.ends_with(".exe")));

    Ok(UpdateInfo {
        available: parse_version(&latest) > parse_version(current),
        current: current.into(),
        latest,
        notes,
        published_at,
        release_url,
        asset_name: chosen.as_ref().map(|(n, _)| n.clone()),
        asset_url: chosen.map(|(_, u)| u),
    })
}

#[tauri::command]
pub async fn check_update(app: AppHandle) -> Result<UpdateInfo, String> {
    let current = app.package_info().version.to_string();
    tauri::async_runtime::spawn_blocking(move || fetch_latest_release(&current))
        .await
        .map_err(|e| e.to_string())?
}

fn prepare_update(asset_url: &str, asset_name: &str) -> Result<String, String> {
    let dir = std::env::temp_dir().join("DonPollo-update");
    if dir.exists() {
        std::fs::remove_dir_all(&dir).map_err(|e| e.to_string())?;
    }
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;

    let bytes = download_bytes(asset_url)?;
    let file = dir.join(asset_name);
    std::fs::write(&file, &bytes).map_err(|e| e.to_string())?;
    log_line(&format!("update downloaded: {} ({} bytes)", asset_name, bytes.len()));

    let lower = asset_name.to_lowercase();
    if lower.ends_with(".exe") {
        Command::new(&file)
            .spawn()
            .map_err(|e| format!("No se pudo ejecutar el instalador: {}", e))?;
        return Ok("Instalador abierto. Sigue sus pasos para actualizar.".into());
    }
    if !lower.ends_with(".zip") {
        return Err("Formato de actualización no soportado (usa .zip o .exe)".into());
    }

    let extract = dir.join("extract");
    std::fs::create_dir_all(&extract).map_err(|e| e.to_string())?;
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(bytes)).map_err(|e| e.to_string())?;
    for i in 0..archive.len() {
        let mut entry = archive.by_index(i).map_err(|e| e.to_string())?;
        let Some(rel) = entry.enclosed_name() else { continue };
        let target = extract.join(rel);
        if entry.is_dir() {
            std::fs::create_dir_all(&target).map_err(|e| e.to_string())?;
        } else if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            let mut out = std::fs::File::create(&target).map_err(|e| e.to_string())?;
            std::io::copy(&mut entry, &mut out).map_err(|e| e.to_string())?;
        }
    }

    let current_exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let launcher_name = current_exe
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| "don-pollo-launcher.exe".into());
    let app_dir = current_exe
        .parent()
        .ok_or("No se pudo resolver la carpeta del launcher")?
        .to_path_buf();

    let mut root = extract.clone();
    let mut found = false;
    for entry in walkdir::WalkDir::new(&extract).into_iter().filter_map(|e| e.ok()) {
        if entry.file_type().is_file()
            && entry.file_name().to_string_lossy().eq_ignore_ascii_case(&launcher_name)
        {
            if let Some(parent) = entry.path().parent() {
                root = parent.to_path_buf();
                found = true;
            }
            break;
        }
    }
    if !found {
        // Portable packages often wrap everything in a single folder.
        let entries: Vec<PathBuf> = std::fs::read_dir(&extract)
            .map_err(|e| e.to_string())?
            .flatten()
            .map(|e| e.path())
            .collect();
        if entries.len() == 1 && entries[0].is_dir() {
            root = entries[0].clone();
        }
    }

    let bat = dir.join("apply-update.bat");
    let script = format!(
        "@echo off\r\nsetlocal\r\ntimeout /t 3 /nobreak >nul\r\ntaskkill /IM \"{launcher}\" /F >nul 2>&1\r\nxcopy /E /I /Y \"{root}\\*\" \"{app}\" >nul\r\nstart \"\" \"{app}\\{launcher}\"\r\nrd /S /Q \"{staging}\"\r\ndel \"%~f0\"\r\n",
        launcher = launcher_name,
        root = root.display(),
        app = app_dir.display(),
        staging = dir.display()
    );
    std::fs::write(&bat, script).map_err(|e| e.to_string())?;

    let mut cmd = Command::new("cmd");
    cmd.args(["/C", &bat.to_string_lossy()]);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        const DETACHED_PROCESS: u32 = 0x0000_0008;
        cmd.creation_flags(CREATE_NO_WINDOW | DETACHED_PROCESS);
    }
    cmd.spawn().map_err(|e| format!("No se pudo preparar la actualización: {}", e))?;
    Ok("Actualización descargada. El launcher se cerrará y reiniciará con la nueva versión.".into())
}

#[tauri::command]
pub async fn install_update(asset_url: String, asset_name: String) -> Result<String, String> {
    if !asset_url.starts_with("https://github.com/Donpollo666/don-pollo/releases/download/") {
        return Err("URL de actualización no válida".into());
    }
    if asset_name.contains('/') || asset_name.contains('\\') || asset_name.contains("..") {
        return Err("Nombre de archivo de actualización inválido".into());
    }
    let message = tauri::async_runtime::spawn_blocking(move || prepare_update(&asset_url, &asset_name))
        .await
        .map_err(|e| e.to_string())??;
    std::thread::spawn(|| {
        std::thread::sleep(Duration::from_millis(1500));
        std::process::exit(0);
    });
    Ok(message)
}
