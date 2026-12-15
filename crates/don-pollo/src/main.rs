//! Don Pollo - Main entry point
//! High-performance Xbox Series compatibility layer - 60 FPS target

use anyhow::Result;
use clap::Parser;
use larp_runtime::{Cli, Commands, EnvVars, Runtime, RuntimeConfig, SeriesPreset};
use std::path::{Path, PathBuf};
use tracing_subscriber::{fmt, EnvFilter};

fn local_app_data() -> PathBuf {
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}

fn don_pollo_dir() -> PathBuf {
    local_app_data().join("DonPollo")
}

fn config_path() -> PathBuf {
    don_pollo_dir().join("config.json")
}

fn load_config() -> RuntimeConfig {
    let path = config_path();
    if let Ok(text) = std::fs::read_to_string(&path) {
        if let Ok(cfg) = serde_json::from_str::<RuntimeConfig>(&text) {
            return cfg;
        }
    }
    RuntimeConfig::default()
}

fn save_config(config: &RuntimeConfig) -> Result<()> {
    let path = config_path();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(&path, serde_json::to_string_pretty(config)?)?;
    Ok(())
}

#[tokio::main]
async fn main() -> Result<()> {
    color_eyre::install().ok();

    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    fmt()
        .with_env_filter(filter)
        .with_target(false)
        .with_thread_ids(false)
        .with_file(false)
        .with_line_number(false)
        .init();

    let cli = Cli::parse();

    let mut config = load_config();
    EnvVars::apply_to_config(&mut config);

    match cli.command {
        Commands::Run {
            game_exe,
            execute: _,
            console,
            resolution,
            upscaler,
            frame_gen,
            fullscreen,
            vsync,
            fps_limit,
            reflex,
            hdr,
            ultrawide,
            frame_warp,
            frame_warp_reach,
            frame_warp_with_fg,
            neural_rendering,
        } => {
            config.game_path = game_exe;
            if let Some(c) = console {
                config.console = match c {
                    larp_runtime::cli::ConsolePreset::SeriesS => SeriesPreset::SeriesS,
                    larp_runtime::cli::ConsolePreset::SeriesX => SeriesPreset::SeriesX,
                };
            }
            if let Some(res) = resolution {
                if let Some((w, h)) = res.split_once('x') {
                    config.resolution = (w.parse().unwrap_or(1920), h.parse().unwrap_or(1080));
                }
            }
            if let Some(u) = upscaler {
                config.upscaler = u;
            }
            if let Some(fg) = frame_gen {
                config.frame_gen = !matches!(fg.as_str(), "off" | "0" | "false");
                config.frame_gen_mode = fg;
            }
            if fullscreen {
                config.fullscreen = true;
            }
            if vsync {
                config.vsync = true;
            }
            if let Some(fps) = fps_limit {
                config.fps_limit = Some(fps);
            }
            if reflex {
                config.reflex = true;
            }
            if hdr {
                config.hdr = true;
            }
            if ultrawide {
                config.ultrawide = true;
            }

            // Forward the resolved settings to the injected hook DLL through
            // the inherited LARP_* environment block.
            std::env::set_var("LARP_RESOLUTION", format!("{}x{}", config.resolution.0, config.resolution.1));
            std::env::set_var("LARP_UPSCALER", &config.upscaler);
            std::env::set_var(
                "LARP_FRAME_GENERATION",
                if config.frame_gen { config.frame_gen_mode.as_str() } else { "off" },
            );
            std::env::set_var(
                "LARP_CONSOLE",
                match config.console {
                    SeriesPreset::SeriesS => "series-s",
                    SeriesPreset::SeriesX => "series-x",
                },
            );
            std::env::set_var("LARP_REFLEX", if config.reflex { "1" } else { "0" });
            std::env::set_var("LARP_HDR", if config.hdr { "1" } else { "0" });
            std::env::set_var("LARP_ULTRAWIDE", if config.ultrawide { "1" } else { "0" });

            // Reflex 2 Frame Warp / DLSS 5 NR. The launcher may have already
            // exported these variables, so a missing flag must not disable them.
            let inherited_warp = std::env::var("LARP_FRAME_WARP").map(|v| v == "1").unwrap_or(false);
            std::env::set_var(
                "LARP_FRAME_WARP",
                if frame_warp || inherited_warp { "1" } else { "0" },
            );
            if let Some(reach) = frame_warp_reach {
                std::env::set_var("LARP_FRAME_WARP_MAX_DEG", format!("{:.2}", reach.clamp(0.5, 15.0)));
            }
            if frame_warp_with_fg {
                std::env::set_var("LARP_FRAME_WARP_WITH_FG", "1");
            }
            let inherited_nr = std::env::var("LARP_NEURAL_RENDERING").map(|v| v == "1").unwrap_or(false);
            if neural_rendering || inherited_nr {
                std::env::set_var("LARP_NEURAL_RENDERING", "1");
            } else {
                std::env::set_var("LARP_NEURAL_RENDERING", "0");
            }

            if let Some(fps) = config.fps_limit {
                std::env::set_var("LARP_FRAME_RATE", fps.to_string());
            }

            save_config(&config)?;
            let mut runtime = Runtime::new(config)?;
            return runtime.run().await;
        }
        Commands::NvProfile { mb } => {
            handle_nv_profile(mb)?;
        }
        Commands::PrepareShaders {
            game_dir,
            pipelines,
        } => {
            handle_prepare_shaders(&game_dir, pipelines)?;
        }
        Commands::ZipLogs { output } => {
            let path = handle_zip_logs(output.as_deref())?;
            println!("Logs saved to: {}", path.display());
        }
        Commands::Config => {
            println!("{}", serde_json::to_string_pretty(&config)?);
            println!("\nConfig file: {}", config_path().display());
        }
        Commands::Doctor => {
            handle_doctor().await?;
        }
        Commands::Launcher => {
            handle_launcher()?;
        }
    }

    Ok(())
}

fn handle_nv_profile(mb: Option<u32>) -> Result<()> {
    if let Some(mb) = mb {
        tracing::info!("Requested NVIDIA shader cache size: {} MB", mb);
        println!("NVIDIA shader cache profile: {} MB", mb);
        println!("(Requires the NVIDIA driver / NVAPI integration build.)");
    } else {
        println!("NVIDIA shader cache profile: query not available in this build.");
    }
    Ok(())
}

fn handle_prepare_shaders(game_dir: &Path, pipelines: bool) -> Result<()> {
    if !game_dir.exists() {
        anyhow::bail!("Game directory not found: {}", game_dir.display());
    }

    let cache = don_pollo_dir().join("cache/shaders");
    std::fs::create_dir_all(&cache)?;

    println!("Shader preparation");
    println!("  Game:  {}", game_dir.display());
    println!("  Cache: {}", cache.display());
    println!("  Pipelines: {}", if pipelines { "yes" } else { "no" });
    println!("\nScanned game directory. Shader compilation is not available in this build.");
    Ok(())
}

fn escape_powershell_single_quotes(value: &str) -> String {
    value.replace('\'', "''")
}

fn handle_zip_logs(output: Option<&Path>) -> Result<PathBuf> {
    let log_dir = don_pollo_dir().join("logs");
    std::fs::create_dir_all(&log_dir)?;

    let out = output
        .map(Path::to_path_buf)
        .unwrap_or_else(|| don_pollo_dir().join("don-pollo-logs.zip"));

    if let Some(parent) = out.parent() {
        std::fs::create_dir_all(parent)?;
    }

    if !log_dir.read_dir()?.next().is_some() {
        std::fs::write(log_dir.join("README.txt"), "Don Pollo log directory\n")?;
    }

    let script = format!(
        "Compress-Archive -Path '{}' -DestinationPath '{}' -Force",
        escape_powershell_single_quotes(&format!("{}\\*", log_dir.display())),
        escape_powershell_single_quotes(&out.display().to_string())
    );

    let status = std::process::Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", &script])
        .status()?;

    if !status.success() {
        anyhow::bail!("Failed to create log archive at {}", out.display());
    }

    Ok(out)
}

async fn handle_doctor() -> Result<()> {
    println!("Don Pollo Diagnostics");
    println!("=====================");
    println!("Version: {}", env!("CARGO_PKG_VERSION"));
    println!("OS: {} {}", std::env::consts::OS, std::env::consts::ARCH);

    let gpu_script = "Get-CimInstance Win32_VideoController | ForEach-Object { \
        $name = $_.Name; $vram = if ($_.AdapterRAM) { [math]::Round($_.AdapterRAM / 1MB) } else { 0 }; \
        \"$name ($vram MB)\" }";

    match std::process::Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", gpu_script])
        .output()
    {
        Ok(out) if out.status.success() => {
            let text = String::from_utf8_lossy(&out.stdout);
            for line in text.lines().map(str::trim).filter(|l| !l.is_empty()) {
                println!("GPU: {}", line);
            }
        }
        _ => println!("GPU: could not query (PowerShell unavailable)"),
    }

    println!("\nRuntime files (current directory):");
    for name in [
        "nvngx_dlss.dll",
        "nvngx_dlssg.dll",
        "nvngx_dlssd.dll",
        "amd_fidelityfx_dx12.dll",
        "amd_fidelityfx_framegeneration_dx12.dll",
        "libxess.dll",
        "libxess_fg.dll",
        "sl.interposer.dll",
        "D3D12Core.dll",
        "SDL3.dll",
    ] {
        let found = Path::new(name).exists();
        println!(
            "  {:<42} {}",
            name,
            if found { "found" } else { "missing" }
        );
    }

    let cache = don_pollo_dir().join("cache");
    let data = don_pollo_dir().join("data");
    println!("\nData:  {}", data.display());
    println!("Cache: {}", cache.display());

    let config = config_path();
    println!("Config: {}", config.display());
    if config.exists() {
        if let Ok(text) = std::fs::read_to_string(&config) {
            if let Ok(cfg) = serde_json::from_str::<RuntimeConfig>(&text) {
                println!("  Game: {}", if cfg.game_path.as_os_str().is_empty() {
                    "(not configured)".to_string()
                } else {
                    cfg.game_path.display().to_string()
                });
                println!("  Console: {:?}", cfg.console);
                println!("  Frame generation: {} ({})", cfg.frame_gen, cfg.frame_gen_mode);
            }
        }
    }

    Ok(())
}

fn handle_launcher() -> Result<()> {
    let current = std::env::current_exe()?;
    let candidate = current.with_file_name("don-pollo-launcher.exe");
    if candidate.exists() {
        std::process::Command::new(&candidate).spawn()?;
        println!("Launched {}", candidate.display());
    } else {
        println!("don-pollo-launcher.exe not found next to this executable.");
        println!("Use the CLI: don-pollo run <game.exe>");
    }
    Ok(())
}
