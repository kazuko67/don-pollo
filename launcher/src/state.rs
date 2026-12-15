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
    pub frame_gen: bool,
    pub frame_gen_mode: String,
    pub reflex: bool,
    pub hdr: bool,
    pub ultrawide: bool,
    pub frame_warp: bool,
    pub frame_warp_reach: f32,
    pub frame_warp_with_fg: bool,
    pub neural_rendering: bool,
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
            frame_gen: true,
            frame_gen_mode: "2x".into(),
            reflex: true,
            hdr: false,
            ultrawide: false,
            frame_warp: false,
            frame_warp_reach: 1.9,
            frame_warp_with_fg: true,
            neural_rendering: false,
            language: "es".into(),
            applied_fixes: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct InputConfig {
    pub mouse_invert_y: bool,
    pub controller_deadzone: f32,
}

impl Default for InputConfig {
    fn default() -> Self {
        Self {
            mouse_invert_y: false,
            controller_deadzone: 0.15,
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct AppSettings {
    pub runtime: RuntimeConfig,
    pub input: InputConfig,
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
    pub gpu_vram_dedicated_mb: u64,
    pub gpu_vram_shared_mb: u64,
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

    /// Persist settings atomically to `%APPDATA%\DonPollo\config.json`.
    /// Antivirus / indexing locks on Windows are common: retry the rename a few
    /// times instead of silently losing the user's settings (VODKA 0.7.4 fix).
    pub fn save(&self) {
        let settings = self.settings.read().clone();
        if let Some(parent) = self.config_path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let Ok(json) = serde_json::to_string_pretty(&settings) else {
            return;
        };
        let tmp = self.config_path.with_extension("json.tmp");
        if std::fs::write(&tmp, &json).is_err() {
            let _ = std::fs::write(&self.config_path, &json);
            return;
        }
        for attempt in 0..6 {
            match std::fs::rename(&tmp, &self.config_path) {
                Ok(()) => return,
                Err(error) if attempt < 5 => {
                    let _ = error;
                    std::thread::sleep(std::time::Duration::from_millis(40));
                }
                Err(_) => break,
            }
        }
        // Last resort: direct write (non-atomic but keeps the settings).
        let _ = std::fs::write(&self.config_path, &json);
        let _ = std::fs::remove_file(&tmp);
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
        rt.reflex = true;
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
    app_data_dir().join("config.json")
}

// ─── App directories ───

/// `%APPDATA%\DonPollo`: configuration, logs, saves, backups and runtimes.
pub fn app_data_dir() -> PathBuf {
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    base.join("DonPollo")
}

pub fn logs_dir() -> PathBuf {
    app_data_dir().join("logs")
}

pub fn backups_dir() -> PathBuf {
    app_data_dir().join("backups")
}

pub fn saves_dir() -> PathBuf {
    app_data_dir().join("saves")
}

pub fn runtimes_dir() -> PathBuf {
    app_data_dir().join("runtimes")
}

/// Append a line to `%APPDATA%\DonPollo\logs\launcher.log`.
pub fn log_line(message: &str) {
    use std::io::Write;
    let dir = logs_dir();
    let _ = std::fs::create_dir_all(&dir);
    if let Ok(mut file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(dir.join("launcher.log"))
    {
        let _ = writeln!(
            file,
            "[{}] {}",
            chrono::Local::now().format("%Y-%m-%d %H:%M:%S"),
            message
        );
    }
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
        gpu_vram_dedicated_mb: gpu.vram_dedicated_mb,
        gpu_vram_shared_mb: gpu.vram_shared_mb,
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
    vram_dedicated_mb: u64,
    vram_shared_mb: u64,
    vendor: GpuVendor,
    driver_version: String,
}

/// Real adapter memory through DXGI. `AdapterRAM` from WMI is a 32-bit field
/// that overflows on cards with more than 4 GB and is meaningless for
/// integrated GPUs, so DXGI is the source of truth here.
#[cfg(windows)]
fn dxgi_gpu() -> Option<GpuInfo> {
    use windows::Win32::Graphics::Dxgi::{
        CreateDXGIFactory1, IDXGIFactory1, DXGI_ADAPTER_FLAG_SOFTWARE,
    };

    unsafe {
        let factory: IDXGIFactory1 = CreateDXGIFactory1().ok()?;
        let mut best: Option<GpuInfo> = None;
        let mut best_score = 0u64;
        let mut index = 0u32;
        loop {
            let adapter = match factory.EnumAdapters1(index) {
                Ok(adapter) => adapter,
                Err(_) => break,
            };
            index += 1;
            let desc = match adapter.GetDesc1() {
                Ok(desc) => desc,
                Err(_) => continue,
            };
            if desc.Flags & DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32 != 0 {
                continue;
            }
            let name = String::from_utf16_lossy(&desc.Description)
                .trim_end_matches('\0')
                .trim()
                .to_string();
            if name.is_empty() || name.contains("Basic Render") {
                continue;
            }
            let dedicated = desc.DedicatedVideoMemory as u64 / 1024 / 1024;
            let shared = desc.SharedSystemMemory as u64 / 1024 / 1024;
            // For integrated GPUs the dedicated pool is tiny and the shared
            // one is the real budget; for discrete cards dedicated wins.
            let effective = if dedicated >= 1024 {
                dedicated
            } else {
                dedicated + shared
            };
            if effective > best_score {
                best_score = effective;
                best = Some(GpuInfo {
                    name,
                    vram_mb: effective,
                    vram_dedicated_mb: dedicated,
                    vram_shared_mb: shared,
                    vendor: match desc.VendorId {
                        0x10DE => GpuVendor::Nvidia,
                        0x1002 => GpuVendor::Amd,
                        0x8086 => GpuVendor::Intel,
                        _ => GpuVendor::Unknown,
                    },
                    driver_version: String::new(),
                });
            }
        }
        best
    }
}

#[cfg(not(windows))]
fn dxgi_gpu() -> Option<GpuInfo> {
    None
}

fn query_gpu() -> GpuInfo {
    // Driver version (and a name fallback) still come from WMI; memory comes
    // from DXGI when available.
    let script = "[Console]::OutputEncoding=[Text.Encoding]::UTF8; \
        Get-CimInstance Win32_VideoController | \
        Where-Object { $_.Name -and $_.Name -notmatch 'Basic Display|Basic Render' } | \
        Select-Object -First 1 Name,DriverVersion | ConvertTo-Json -Compress";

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

    let mut wmi_name = None;
    let mut driver_version = "Desconocido".to_string();
    if let Ok(out) = cmd.output() {
        if out.status.success() {
            let raw = String::from_utf8_lossy(&out.stdout);
            if let Ok(value) = serde_json::from_str::<serde_json::Value>(raw.trim()) {
                wmi_name = value
                    .get("Name")
                    .and_then(|v| v.as_str())
                    .map(|s| s.to_string());
                if let Some(v) = value.get("DriverVersion").and_then(|v| v.as_str()) {
                    driver_version = v.to_string();
                }
            }
        }
    }

    if let Some(mut gpu) = dxgi_gpu() {
        gpu.driver_version = driver_version;
        return gpu;
    }

    let name = wmi_name.unwrap_or_else(|| "GPU desconocida".into());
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

    GpuInfo {
        name,
        vram_mb: 0,
        vram_dedicated_mb: 0,
        vram_shared_mb: 0,
        vendor,
        driver_version,
    }
}

/// Supported display modes of the primary monitor, highest first.
#[cfg(windows)]
pub fn display_modes() -> Vec<(u32, u32)> {
    use windows::Win32::Graphics::Gdi::{EnumDisplaySettingsW, DEVMODEW, ENUM_DISPLAY_SETTINGS_MODE};

    let mut modes = Vec::new();
    let mut index = 0u32;
    loop {
        let mut devmode = DEVMODEW {
            dmSize: std::mem::size_of::<DEVMODEW>() as u16,
            ..Default::default()
        };
        let ok = unsafe { EnumDisplaySettingsW(None, ENUM_DISPLAY_SETTINGS_MODE(index), &mut devmode) };
        if !ok.as_bool() {
            break;
        }
        index += 1;
        if devmode.dmBitsPerPel >= 32 && devmode.dmPelsWidth > 0 && devmode.dmPelsHeight > 0 {
            let mode = (devmode.dmPelsWidth, devmode.dmPelsHeight);
            if !modes.contains(&mode) {
                modes.push(mode);
            }
        }
    }
    modes.sort_by(|a, b| (b.0 * b.1).cmp(&(a.0 * a.1)));
    modes
}

#[cfg(not(windows))]
pub fn display_modes() -> Vec<(u32, u32)> {
    Vec::new()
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
