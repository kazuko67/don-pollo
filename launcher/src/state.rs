//! Launcher state, persisted settings and hardware detection.

use parking_lot::RwLock;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::process::Command;

// ─── Persisted settings ───

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct RuntimeConfig {
    pub game_path: String,
    pub console: String,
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
    pub language: String,
    pub applied_fixes: Vec<String>,
}

impl Default for RuntimeConfig {
    fn default() -> Self {
        Self {
            game_path: String::new(),
            console: "series-s".into(),
            resolution: (1920, 1080),
            fullscreen: true,
            vsync: false,
            fps_limit: None,
            upscaler: "auto".into(),
            upscaler_mode: "quality".into(),
            frame_gen: true,
            frame_gen_mode: "2x".into(),
            reflex: true,
            hdr: false,
            ultrawide: false,
            language: "es".into(),
            applied_fixes: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct InputConfig {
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

impl Default for InputConfig {
    fn default() -> Self {
        Self {
            mode: "auto".into(),
            prompts: "auto".into(),
            mouse_sensitivity: 1.0,
            mouse_invert_y: false,
            controller_deadzone: 0.15,
            dualsense_enabled: true,
            dualsense_lightbar: true,
            dualsense_triggers: true,
            key_bindings: serde_json::json!({
                "move_forward": ["W"],
                "move_back": ["S"],
                "move_left": ["A"],
                "move_right": ["D"],
                "jump": ["Space"],
                "sprint": ["ShiftLeft"],
                "crouch": ["ControlLeft"],
                "interact": ["E"],
                "reload": ["R"],
                "melee": ["V"],
                "grenade": ["G"],
                "flashlight": ["F"],
                "map": ["M"],
                "pause": ["Escape"],
                "editor": ["F10"],
            }),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct PostFxConfig {
    pub motion_blur: bool,
    pub depth_of_field: bool,
    pub vignette: bool,
    pub aim_vignette: bool,
    pub dark_edges: bool,
    pub heat_haze: bool,
}

impl Default for PostFxConfig {
    fn default() -> Self {
        Self {
            motion_blur: true,
            depth_of_field: true,
            vignette: true,
            aim_vignette: true,
            dark_edges: true,
            heat_haze: true,
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct AppSettings {
    pub runtime: RuntimeConfig,
    pub input: InputConfig,
    pub postfx: PostFxConfig,
}

// ─── System info ───

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum GpuVendor {
    Nvidia,
    Amd,
    Intel,
    Unknown,
}

#[derive(Debug, Clone, Serialize)]
pub struct SystemInfo {
    pub gpu_name: String,
    pub gpu_vram_mb: u64,
    pub gpu_vendor: GpuVendor,
    pub cpu_name: String,
    pub cpu_cores: usize,
    pub ram_mb: u64,
    pub os: String,
    pub driver_version: String,
}

pub struct LauncherState {
    pub settings: RwLock<AppSettings>,
    pub system_info: SystemInfo,
    pub config_path: PathBuf,
}

impl LauncherState {
    pub fn new() -> Self {
        let system_info = detect_system();
        let config_path = config_path();

        let settings = std::fs::read_to_string(&config_path)
            .ok()
            .and_then(|raw| serde_json::from_str::<AppSettings>(&raw).ok())
            .unwrap_or_default();

        Self {
            settings: RwLock::new(settings),
            system_info,
            config_path,
        }
    }

    /// Persist settings to %APPDATA%\DonPollo\config.json (best effort).
    pub fn save(&self) {
        let settings = self.settings.read().clone();
        if let Some(parent) = self.config_path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string_pretty(&settings) {
            let _ = std::fs::write(&self.config_path, json);
        }
    }

    pub fn apply_recommended(&self) {
        let sys = &self.system_info;
        let mut guard = self.settings.write();
        let rt = &mut guard.runtime;

        rt.console = if sys.gpu_vram_mb >= 12_000 {
            "series-x".into()
        } else {
            "series-s".into()
        };
        rt.upscaler = match sys.gpu_vendor {
            GpuVendor::Nvidia => "dlss",
            GpuVendor::Amd => "fsr",
            GpuVendor::Intel => "xess",
            GpuVendor::Unknown => "auto",
        }
        .into();
        rt.upscaler_mode = "quality".into();
        rt.frame_gen = true;
        rt.frame_gen_mode = "2x".into();
        rt.reflex = true;
        rt.resolution = (1920, 1080);
        drop(guard);
        self.save();
    }

    pub fn reset_defaults(&self) {
        {
            let mut guard = self.settings.write();
            let game_path = guard.runtime.game_path.clone();
            *guard = AppSettings::default();
            guard.runtime.game_path = game_path;
        }
        self.apply_recommended();
    }
}

pub fn config_path() -> PathBuf {
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    base.join("DonPollo").join("config.json")
}

// ─── Hardware detection ───

#[cfg(windows)]
fn hide_console(cmd: &mut Command) {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    cmd.creation_flags(CREATE_NO_WINDOW);
}

fn detect_system() -> SystemInfo {
    let mut sys = sysinfo::System::new_all();
    sys.refresh_all();

    let cpu_name = sys
        .cpus()
        .first()
        .map(|c| c.brand().trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "CPU desconocida".into());

    let gpu = query_gpu();

    SystemInfo {
        gpu_name: gpu.name,
        gpu_vram_mb: gpu.vram_mb,
        gpu_vendor: gpu.vendor,
        cpu_name,
        cpu_cores: sys.cpus().len(),
        ram_mb: sys.total_memory() / 1024 / 1024,
        os: format!("{} {}", std::env::consts::OS, std::env::consts::ARCH),
        driver_version: gpu.driver_version,
    }
}

struct GpuInfo {
    name: String,
    vram_mb: u64,
    vendor: GpuVendor,
    driver_version: String,
}

fn query_gpu() -> GpuInfo {
    let script = "[Console]::OutputEncoding=[Text.Encoding]::UTF8; \
        Get-CimInstance Win32_VideoController | \
        Where-Object { $_.Name -and $_.Name -notmatch 'Basic Display|Basic Render' } | \
        Select-Object -First 1 Name,AdapterRAM,DriverVersion | ConvertTo-Json -Compress";

    let mut cmd = Command::new("powershell");
    cmd.args([
        "-NoProfile",
        "-NonInteractive",
        "-ExecutionPolicy",
        "Bypass",
        "-Command",
        script,
    ]);
    #[cfg(windows)]
    hide_console(&mut cmd);

    if let Ok(out) = cmd.output() {
        if out.status.success() {
            let raw = String::from_utf8_lossy(&out.stdout);
            if let Ok(value) = serde_json::from_str::<serde_json::Value>(raw.trim()) {
                let name = value
                    .get("Name")
                    .and_then(|v| v.as_str())
                    .unwrap_or("GPU desconocida")
                    .to_string();

                let bytes = value
                    .get("AdapterRAM")
                    .and_then(|v| {
                        v.as_u64()
                            .or_else(|| v.as_i64().map(|n| n.max(0) as u64))
                            .or_else(|| v.as_f64().map(|n| n.max(0.0) as u64))
                    })
                    .unwrap_or(0);

                let driver_version = value
                    .get("DriverVersion")
                    .and_then(|v| v.as_str())
                    .unwrap_or("Desconocido")
                    .to_string();

                let lower = name.to_lowercase();
                let vendor = if lower.contains("nvidia") || lower.contains("geforce") {
                    GpuVendor::Nvidia
                } else if lower.contains("amd") || lower.contains("radeon") || lower.contains("ati ") {
                    GpuVendor::Amd
                } else if lower.contains("intel") || lower.contains("arc") || lower.contains("iris") || lower.contains("uhd") {
                    GpuVendor::Intel
                } else {
                    GpuVendor::Unknown
                };

                return GpuInfo {
                    name,
                    vram_mb: bytes / 1024 / 1024,
                    vendor,
                    driver_version,
                };
            }
        }
    }

    GpuInfo {
        name: "GPU desconocida".into(),
        vram_mb: 0,
        vendor: GpuVendor::Unknown,
        driver_version: "Desconocido".into(),
    }
}

// ─── Game / engine discovery ───

/// Find the game executable from a folder (or accept a direct .exe path).
pub fn resolve_game_exe(path: &str) -> Option<PathBuf> {
    if path.trim().is_empty() {
        return None;
    }
    let given = PathBuf::from(path);
    if given.is_file() && given.extension().is_some_and(|e| e.eq_ignore_ascii_case("exe")) {
        return Some(given);
    }
    if !given.is_dir() {
        return None;
    }

    let preferred = [
        "game_scarlett_master.exe",
        "ForzaHorizon5.exe",
        "ForzaHorizon4.exe",
        "Gears5.exe",
        "HaloInfinite.exe",
        "SeaOfThieves.exe",
        "Minecraft.Windows.exe",
    ];
    for name in preferred {
        let candidate = given.join(name);
        if candidate.is_file() {
            return Some(candidate);
        }
    }

    let mut candidates: Vec<PathBuf> = std::fs::read_dir(&given)
        .ok()?
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.is_file()
                && p.extension().is_some_and(|e| e.eq_ignore_ascii_case("exe"))
                && !p
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .map(|s| {
                        let s = s.to_lowercase();
                        s.contains("unins") || s.contains("setup") || s.contains("crash")
                    })
                    .unwrap_or(false)
        })
        .collect();
    candidates.sort();
    candidates.into_iter().next()
}

/// Find don-pollo.exe (CLI) next to the launcher, its parent folder, or cwd.
pub fn find_engine_cli() -> Option<PathBuf> {
    let mut dirs: Vec<PathBuf> = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(parent) = exe.parent() {
            dirs.push(parent.to_path_buf());
            if let Some(grand) = parent.parent() {
                dirs.push(grand.to_path_buf());
            }
        }
    }
    if let Ok(cwd) = std::env::current_dir() {
        dirs.push(cwd);
    }

    for dir in dirs {
        for name in ["don-pollo.exe", "larp.exe"] {
            let candidate = dir.join(name);
            if candidate.is_file() {
                return Some(candidate);
            }
        }
        // Also look inside a bundled "bin" or "Don Pollo" subfolder.
        for sub in ["bin", "Don Pollo", "don-pollo"] {
            for name in ["don-pollo.exe"] {
                let candidate = dir.join(sub).join(name);
                if candidate.is_file() {
                    return Some(candidate);
                }
            }
        }
    }
    None
}
