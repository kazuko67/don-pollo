//! Tauri commands for Don Pollo Launcher frontend.

use std::path::PathBuf;
use std::process::Command;
use tauri::{AppHandle, Manager, State};
use serde::{Deserialize, Serialize};
use tracing;
use crate::state::{LauncherState, config_path, resolve_game_exe, find_engine_cli};

// ─── Response types ───

#[derive(Serialize)]
pub struct GpuInfoResponse {
    pub name: String,
    pub vram_mb: u64,
    pub vendor: String,
    pub driver_version: String,
    pub recommended_console: String,
    pub recommended_upscaler: String,
    pub recommended_framegen: bool,
}

#[derive(Serialize)]
pub struct GraphicsSettingsResponse {
    pub resolution: (u32, u32),
    pub fullscreen: bool,
    pub vsync: bool,
    pub fps_limit: Option<u32>,
    pub upscaler: String,
    pub upscaler_mode: String,
    pub frame_gen: bool,
    pub frame_gen_mode: String,
    pub reflex: bool,
    pub hdr: bool,
    pub ultrawide: bool,
    pub ray_tracing: bool,
    pub post_fx: PostFxResponse,
}

#[derive(Serialize)]
pub struct PostFxResponse {
    pub motion_blur: bool,
    pub depth_of_field: bool,
    pub vignette: bool,
    pub aim_vignette: bool,
    pub dark_edges: bool,
    pub heat_haze: bool,
}

#[derive(Deserialize)]
pub struct UpdateGraphicsRequest {
    pub resolution: Option<(u32, u32)>,
    pub fullscreen: Option<bool>,
    pub vsync: Option<bool>,
    pub fps_limit: Option<u32>,
    pub upscaler: Option<String>,
    pub upscaler_mode: Option<String>,
    pub frame_gen_mode: Option<String>,
    pub reflex: Option<bool>,
    pub hdr: Option<bool>,
    pub ultrawide: Option<bool>,
    pub ray_tracing: Option<bool>,
    pub post_fx: Option<PostFxRequest>,
}

#[derive(Deserialize)]
pub struct PostFxRequest {
    pub motion_blur: Option<bool>,
    pub depth_of_field: Option<bool>,
    pub vignette: Option<bool>,
    pub aim_vignette: Option<bool>,
    pub dark_edges: Option<bool>,
    pub heat_haze: Option<bool>,
}

#[derive(Serialize)]
pub struct ControlsSettingsResponse {
    pub mode: String,
    pub prompts: String,
    pub mouse_sensitivity: f32,
    pub mouse_invert_y: bool,
    pub controller_deadzone: f32,
    pub dualsense_enabled: bool,
    pub dualsense_lightbar: bool,
    pub dualsense_triggers: bool,
    pub key_bindings: serde_json::Value,
}

#[derive(Deserialize)]
pub struct UpdateControlsRequest {
    pub mode: Option<String>,
    pub prompts: Option<String>,
    pub mouse_sensitivity: Option<f32>,
    pub mouse_invert_y: Option<bool>,
    pub controller_deadzone: Option<f32>,
    pub dualsense_enabled: Option<bool>,
    pub dualsense_lightbar: Option<bool>,
    pub dualsense_triggers: Option<bool>,
    pub key_bindings: Option<serde_json::Value>,
}

#[derive(Serialize)]
pub struct ProblemItem {
    pub id: String,
    pub title: String,
    pub description: String,
    pub fix_action: String,
    pub is_expert: bool,
    pub auto_applied: bool,
}

#[derive(Serialize)]
pub struct RuntimeStatus {
    pub name: String,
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
    pub compatible: bool,
}

// ─── Commands ───

#[tauri::command]
pub async fn get_gpu_info(state: State<'_, LauncherState>) -> Result<GpuInfoResponse, String> {
    let sys = &state.system_info;
    Ok(GpuInfoResponse {
        name: sys.gpu_name.clone(),
        vram_mb: sys.gpu_vram_mb,
        vendor: format!("{:?}", sys.gpu_vendor),
        driver_version: sys.driver_version.clone(),
        recommended_console: if sys.gpu_vram_mb >= 12_000 { "Series X" } else { "Series S" }.into(),
        recommended_upscaler: match sys.gpu_vendor {
            crate::state::GpuVendor::Nvidia => "DLSS",
            crate::state::GpuVendor::Amd => "FSR",
            crate::state::GpuVendor::Intel => "XeSS",
            _ => "Auto",
        }.into(),
        recommended_framegen: true,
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
pub async fn apply_recommended_settings(state: State<'_, LauncherState>) -> Result<(), String> {
    state.apply_recommended();
    Ok(())
}

#[tauri::command]
pub async fn launch_game(state: State<'_, LauncherState>) -> Result<(), String> {
    let game_path = {
        let guard = state.settings.read();
        guard.runtime.game_path.clone()
    };
    if game_path.trim().is_empty() {
        return Err("Carpeta del juego no seleccionada".into());
    }

    let game_exe = resolve_game_exe(&game_path)
        .ok_or("No se encontró game_scarlett_master.exe en la carpeta seleccionada")?;

    // Find engine CLI
    let engine_cli = find_engine_cli()
        .ok_or("don-pollo.exe no encontrado (debe estar junto al launcher)")?;

    let config = {
        let guard = state.settings.read();
        guard.runtime.clone()
    };

    let console_arg = match config.console.as_str() {
        "series-x" => "series-x",
        _ => "series-s",
    };

    let upscaler_arg = config.upscaler.as_str();
    let frame_gen_arg = if config.frame_gen { config.frame_gen_mode.as_str() } else { "off" };

    let mut cmd = Command::new(&engine_cli);
    cmd.args([
        "run",
        game_exe.to_str().unwrap(),
        "--execute",
        "--console", console_arg,
        "--resolution", &format!("{}x{}", config.resolution.0, config.resolution.1),
        "--upscaler", upscaler_arg,
        "--frame-gen", frame_gen_arg,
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

    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }

    cmd.spawn()
        .map_err(|e| format!("No se pudo lanzar el juego: {}", e))?;

    Ok(())
}

#[tauri::command]
pub async fn get_graphics_settings(state: State<'_, LauncherState>) -> Result<GraphicsSettingsResponse, String> {
    let guard = state.settings.read();
    let rt = &guard.runtime;
    let pf = &guard.postfx;
    Ok(GraphicsSettingsResponse {
        resolution: rt.resolution,
        fullscreen: rt.fullscreen,
        vsync: rt.vsync,
        fps_limit: rt.fps_limit,
        upscaler: rt.upscaler.clone(),
        upscaler_mode: rt.upscaler_mode.clone(),
        frame_gen: rt.frame_gen,
        frame_gen_mode: rt.frame_gen_mode.clone(),
        reflex: rt.reflex,
        hdr: rt.hdr,
        ultrawide: rt.ultrawide,
        ray_tracing: true,
        post_fx: PostFxResponse {
            motion_blur: pf.motion_blur,
            depth_of_field: pf.depth_of_field,
            vignette: pf.vignette,
            aim_vignette: pf.aim_vignette,
            dark_edges: pf.dark_edges,
            heat_haze: pf.heat_haze,
        },
    })
}

#[tauri::command]
pub async fn update_graphics_settings(state: State<'_, LauncherState>, req: UpdateGraphicsRequest) -> Result<(), String> {
    {
        let mut guard = state.settings.write();
        let rt = &mut guard.runtime;
        if let Some(v) = req.resolution { rt.resolution = v; }
        if let Some(v) = req.fullscreen { rt.fullscreen = v; }
        if let Some(v) = req.vsync { rt.vsync = v; }
        if let Some(v) = req.fps_limit { rt.fps_limit = Some(v); }
        if let Some(v) = req.upscaler { rt.upscaler = v; }
        if let Some(v) = req.upscaler_mode { rt.upscaler_mode = v; }
        if let Some(v) = req.frame_gen_mode { rt.frame_gen_mode = v; }
        if let Some(v) = req.reflex { rt.reflex = v; }
        if let Some(v) = req.hdr { rt.hdr = v; }
        if let Some(v) = req.ultrawide { rt.ultrawide = v; }
    }
    if let Some(pfx) = req.post_fx {
        let mut guard = state.settings.write();
        let pf = &mut guard.postfx;
        if let Some(v) = pfx.motion_blur { pf.motion_blur = v; }
        if let Some(v) = pfx.depth_of_field { pf.depth_of_field = v; }
        if let Some(v) = pfx.vignette { pf.vignette = v; }
        if let Some(v) = pfx.aim_vignette { pf.aim_vignette = v; }
        if let Some(v) = pfx.dark_edges { pf.dark_edges = v; }
        if let Some(v) = pfx.heat_haze { pf.heat_haze = v; }
    }
    state.save();
    Ok(())
}

#[tauri::command]
pub async fn get_available_resolutions() -> Result<Vec<(u32, u32)>, String> {
    Ok(vec![
        (3840, 2160), (3440, 1440), (3200, 1800),
        (2560, 1440), (2560, 1600), (2560, 1080),
        (1920, 1080), (1920, 1200), (1680, 1050),
        (1600, 900), (1366, 768), (1280, 720),
    ])
}

#[tauri::command]
pub async fn get_upscaler_options() -> Result<Vec<String>, String> {
    Ok(vec!["auto".into(), "dlss".into(), "fsr".into(), "xess".into(), "dittosr".into(), "none".into()])
}

#[tauri::command]
pub async fn get_framegen_options() -> Result<Vec<String>, String> {
    Ok(vec!["off".into(), "2x".into(), "3x".into(), "4x".into()])
}

#[tauri::command]
pub async fn get_controls_settings(state: State<'_, LauncherState>) -> Result<ControlsSettingsResponse, String> {
    let guard = state.settings.read();
    let ic = &guard.input;
    Ok(ControlsSettingsResponse {
        mode: ic.mode.clone(),
        prompts: ic.prompts.clone(),
        mouse_sensitivity: ic.mouse_sensitivity,
        mouse_invert_y: ic.mouse_invert_y,
        controller_deadzone: ic.controller_deadzone,
        dualsense_enabled: ic.dualsense_enabled,
        dualsense_lightbar: ic.dualsense_lightbar,
        dualsense_triggers: ic.dualsense_triggers,
        key_bindings: ic.key_bindings.clone(),
    })
}

#[tauri::command]
pub async fn update_controls_settings(state: State<'_, LauncherState>, req: UpdateControlsRequest) -> Result<(), String> {
    let mut guard = state.settings.write();
    let ic = &mut guard.input;
    if let Some(v) = req.mode { ic.mode = v; }
    if let Some(v) = req.prompts { ic.prompts = v; }
    if let Some(v) = req.mouse_sensitivity { ic.mouse_sensitivity = v; }
    if let Some(v) = req.mouse_invert_y { ic.mouse_invert_y = v; }
    if let Some(v) = req.controller_deadzone { ic.controller_deadzone = v; }
    if let Some(v) = req.dualsense_enabled { ic.dualsense_enabled = v; }
    if let Some(v) = req.dualsense_lightbar { ic.dualsense_lightbar = v; }
    if let Some(v) = req.dualsense_triggers { ic.dualsense_triggers = v; }
    if let Some(v) = req.key_bindings { ic.key_bindings = v; }
    drop(guard);
    state.save();
    Ok(())
}

#[tauri::command]
pub async fn get_key_bindings(state: State<'_, LauncherState>) -> Result<serde_json::Value, String> {
    let guard = state.settings.read();
    Ok(guard.input.key_bindings.clone())
}

#[tauri::command]
pub async fn update_key_binding(state: State<'_, LauncherState>, action: String, keys: Vec<String>) -> Result<(), String> {
    let mut guard = state.settings.write();
    let kb = &mut guard.input.key_bindings;
    if let Some(obj) = kb.as_object_mut() {
        obj.insert(action, serde_json::Value::Array(keys.into_iter().map(serde_json::Value::String).collect()));
    }
    drop(guard);
    state.save();
    Ok(())
}

#[tauri::command]
pub async fn reset_key_bindings(state: State<'_, LauncherState>) -> Result<(), String> {
    let mut guard = state.settings.write();
    guard.input.key_bindings = serde_json::json!({
        "move_forward": ["W"], "move_back": ["S"], "move_left": ["A"], "move_right": ["D"],
        "jump": ["Space"], "sprint": ["ShiftLeft"], "crouch": ["ControlLeft"], "interact": ["E"],
        "reload": ["R"], "melee": ["V"], "grenade": ["G"], "flashlight": ["F"],
        "map": ["M"], "pause": ["Escape"], "editor": ["F10"],
    });
    drop(guard);
    state.save();
    Ok(())
}

#[tauri::command]
pub async fn get_problems_list(state: State<'_, LauncherState>) -> Result<Vec<ProblemItem>, String> {
    let applied = {
        let guard = state.settings.read();
        guard.runtime.applied_fixes.clone()
    };
    let has = |id: &str| applied.iter().any(|s| s == id);
    Ok(vec![
        ProblemItem { id: "shader_wave32".into(), title: "Shader Wave Width".into(), description: "Establecer a 32 para estabilidad en AMD RX 9000 series".into(), fix_action: "Aplicar wave32".into(), is_expert: false, auto_applied: has("shader_wave32") },
        ProblemItem { id: "gpu_crash_data".into(), title: "Aprender de caídas GPU".into(), description: "Aprender de caídas para evitarlas en futuros lanzamientos".into(), fix_action: "Activar".into(), is_expert: false, auto_applied: has("gpu_crash_data") },
        ProblemItem { id: "pipeline_wait".into(), title: "Pipeline Wait".into(), description: "Establecer a 8ms para reducir tirones en conducción".into(), fix_action: "Aplicar 8ms".into(), is_expert: true, auto_applied: has("pipeline_wait") },
        ProblemItem { id: "stream_budget".into(), title: "Presupuesto de Streaming".into(), description: "Detectar automáticamente presupuesto VRAM de streaming".into(), fix_action: "Auto".into(), is_expert: false, auto_applied: has("stream_budget") },
        ProblemItem { id: "pagefile".into(), title: "Archivo de paginación".into(), description: "Establecer a Administrado por el sistema (necesita ~11GB)".into(), fix_action: "Corregir".into(), is_expert: true, auto_applied: has("pagefile") },
        ProblemItem { id: "fsr_fg_pacing".into(), title: "Pacing FSR FG".into(), description: "Usar pacing LARP para corregir parpadeo/tirones".into(), fix_action: "Activar".into(), is_expert: false, auto_applied: has("fsr_fg_pacing") },
        ProblemItem { id: "anti_lag".into(), title: "AMD Anti-Lag".into(), description: "Desactivar Anti-Lag global para LARP".into(), fix_action: "Desactivar".into(), is_expert: true, auto_applied: has("anti_lag") },
    ])
}

#[tauri::command]
pub async fn apply_fix(state: State<'_, LauncherState>, problem_id: String) -> Result<(), String> {
    let mut guard = state.settings.write();
    if !guard.runtime.applied_fixes.contains(&problem_id) {
        guard.runtime.applied_fixes.push(problem_id);
    }
    drop(guard);
    state.save();
    Ok(())
}

#[tauri::command]
pub async fn reset_to_defaults(state: State<'_, LauncherState>) -> Result<(), String> {
    state.reset_defaults();
    Ok(())
}

#[tauri::command]
pub async fn get_runtimes_status() -> Result<Vec<RuntimeStatus>, String> {
    Ok(vec![
        RuntimeStatus { name: "D3D12 Agility SDK 1.620.2".into(), installed: false, version: "1.620.2".into(), path: "bin/D3D12".into(), required: true },
        RuntimeStatus { name: "DLSS 3.7+".into(), installed: false, version: "3.7.0".into(), path: "bin/dlss".into(), required: false },
        RuntimeStatus { name: "FSR 3.1".into(), installed: false, version: "3.1.0".into(), path: "bin/fsr".into(), required: false },
        RuntimeStatus { name: "XeSS 1.3".into(), installed: false, version: "1.3.0".into(), path: "bin/xess".into(), required: false },
        RuntimeStatus { name: "Streamline 2.1".into(), installed: false, version: "2.1.0".into(), path: "bin/streamline".into(), required: false },
        RuntimeStatus { name: "MFG-Unlocker 1.7.3".into(), installed: false, version: "1.7.3".into(), path: "bin/mfg".into(), required: false },
        RuntimeStatus { name: "SDL3 3.2.4".into(), installed: false, version: "3.2.4".into(), path: "bin/SDL3".into(), required: false },
    ])
}

#[tauri::command]
pub async fn download_runtime(name: String) -> Result<(), String> {
    // Placeholder: would call get-runtimes.ps1 or download from vendor
    tracing::info!("Download requested for: {}", name);
    Ok(())
}

#[tauri::command]
pub async fn verify_runtimes() -> Result<Vec<RuntimeStatus>, String> {
    get_runtimes_status().await
}

#[tauri::command]
pub async fn get_languages() -> Result<Vec<LanguageOption>, String> {
    Ok(vec![
        LanguageOption { code: "en".into(), name: "English".into(), native_name: "English".into() },
        LanguageOption { code: "de".into(), name: "German".into(), native_name: "Deutsch".into() },
        LanguageOption { code: "fr".into(), name: "French".into(), native_name: "Français".into() },
        LanguageOption { code: "es".into(), name: "Spanish".into(), native_name: "Español".into() },
        LanguageOption { code: "it".into(), name: "Italian".into(), native_name: "Italiano".into() },
        LanguageOption { code: "pl".into(), name: "Polish".into(), native_name: "Polski".into() },
        LanguageOption { code: "pt-BR".into(), name: "Portuguese (Brazil)".into(), native_name: "Português (Brasil)".into() },
        LanguageOption { code: "ru".into(), name: "Russian".into(), native_name: "Русский".into() },
        LanguageOption { code: "tr".into(), name: "Turkish".into(), native_name: "Türkçe".into() },
        LanguageOption { code: "zh-CN".into(), name: "Chinese (Simplified)".into(), native_name: "简体中文".into() },
        LanguageOption { code: "zh-TW".into(), name: "Chinese (Traditional)".into(), native_name: "繁體中文".into() },
    ])
}

#[tauri::command]
pub async fn set_language(state: State<'_, LauncherState>, code: String) -> Result<(), String> {
    {
        let mut guard = state.settings.write();
        guard.runtime.language = code;
    }
    state.save();
    Ok(())
}

#[tauri::command]
pub async fn get_saves_info(_state: State<'_, LauncherState>) -> Result<Vec<SaveInfo>, String> {
    let sources = ["Darner", "Victory", "Foxhound", "LarpCity"];
    let mut results = Vec::new();
    for src in sources {
        let path = if let Ok(appdata) = std::env::var("APPDATA") {
            PathBuf::from(appdata).join(src).join("saves")
        } else {
            continue
        };
        if path.exists() {
            if let Ok(entries) = std::fs::read_dir(&path) {
                for entry in entries.flatten() {
                    if let Ok(meta) = entry.metadata() {
                        let size = meta.len();
                        let modified = meta.modified().ok().and_then(|t| t.elapsed().ok()).map_or("Desconocido".into(), |d| format!("{}s atrás", d.as_secs()));
                        results.push(SaveInfo {
                            source: src.into(),
                            path: entry.path().to_string_lossy().to_string(),
                            size_mb: size / 1024 / 1024,
                            last_modified: modified,
                            compatible: true,
                        });
                    }
                }
            }
        }
    }
    Ok(results)
}

#[tauri::command]
pub async fn migrate_saves(state: State<'_, LauncherState>, source: String) -> Result<(), String> {
    let saves = get_saves_info(state).await?;
    let src = saves.iter().find(|s| s.source == source);
    if let Some(s) = src {
        tracing::info!("Migrating saves from {} at {}", source, s.path);
    }
    Ok(())
}

#[tauri::command]
pub async fn backup_saves(_state: State<'_, LauncherState>) -> Result<(), String> {
    let timestamp = chrono::Local::now().format("%Y%m%d_%H%M%S").to_string();
    let backup_dir = config_path().parent().unwrap().join("backups").join(timestamp);
    std::fs::create_dir_all(&backup_dir).map_err(|e| e.to_string())?;
    // Would copy current game saves here
    Ok(())
}

#[tauri::command]
pub async fn zip_logs(_state: State<'_, LauncherState>) -> Result<String, String> {
    let log_dir = config_path().parent().unwrap().join("logs");
    let output = config_path().parent().unwrap().join(format!("don-pollo-logs-{}.zip", chrono::Local::now().format("%Y%m%d_%H%M%S")));
    if !log_dir.exists() {
        return Err("No hay logs para comprimir".into());
    }
    let file = std::fs::File::create(&output).map_err(|e| e.to_string())?;
    let mut zip = zip::ZipWriter::new(file);
    let options = zip::write::FileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    walkdir::WalkDir::new(&log_dir).into_iter().filter_map(|e| e.ok()).for_each(|e| {
        if e.file_type().is_file() {
            let path = e.path();
            let name = path.strip_prefix(&log_dir).unwrap().to_string_lossy().to_string();
            if let Ok(mut f) = std::fs::File::open(path) {
                let _ = zip.start_file(name, options);
                let _ = std::io::copy(&mut f, &mut zip);
            }
        }
    });
    zip.finish().map_err(|e| e.to_string())?;
    Ok(output.to_string_lossy().to_string())
}

#[tauri::command]
pub async fn get_performance_stats(_state: State<'_, LauncherState>) -> Result<serde_json::Value, String> {
    Ok(serde_json::json!({
        "fps": 60,
        "frame_time_ms": 16.67,
        "cpu_frame_prep_ms": 3.9,
        "gpu_time_ms": 12.0,
        "vram_used_mb": 6122,
        "vram_peak_mb": 6415,
        "draw_calls": 7800,
    }))
}

#[tauri::command]
pub async fn prepare_shaders(_state: State<'_, LauncherState>, game_path: String) -> Result<(), String> {
    let engine_cli = find_engine_cli().ok_or("don-pollo.exe no encontrado")?;
    let mut cmd = Command::new(&engine_cli);
    cmd.args(["prepare-shaders", &game_path, "--pipelines"]);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd.spawn().map_err(|e| e.to_string())?;
    Ok(())
}
