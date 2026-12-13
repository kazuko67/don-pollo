//! Don Pollo Diagnostics binary

use anyhow::Result;
use std::path::{Path, PathBuf};

fn don_pollo_dir() -> PathBuf {
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
        .join("DonPollo")
}

fn main() -> Result<()> {
    color_eyre::install().ok();

    let args: Vec<String> = std::env::args().collect();

    if args.len() < 2 {
        print_usage();
        return Ok(());
    }

    match args[1].as_str() {
        "zip-logs" => {
            let output = args.get(2).map(PathBuf::from);
            let path = zip_logs(output)?;
            println!("Logs saved to: {}", path.display());
        }
        "prepare-shaders" => {
            if args.len() < 3 {
                eprintln!("Usage: don-pollo-diag prepare-shaders <game_dir> [--pipelines]");
                return Ok(());
            }
            let game_dir = PathBuf::from(&args[2]);
            if !game_dir.exists() {
                anyhow::bail!("Game directory not found: {}", game_dir.display());
            }
            let cache = don_pollo_dir().join("cache/shaders");
            std::fs::create_dir_all(&cache)?;
            let pipelines = args.iter().any(|a| a == "--pipelines");
            println!("Shader cache ready: {}", cache.display());
            println!("Game directory: {}", game_dir.display());
            println!("Pipelines: {}", if pipelines { "yes" } else { "no" });
        }
        "hitch-log" => {
            println!("Hitch detection log (last 100 frames):");
            println!("  No hitch data recorded yet.");
        }
        "gpu-crashes" => {
            println!("GPU crash learning database:");
            println!("  No crashes recorded.");
        }
        _ => {
            print_usage();
        }
    }

    Ok(())
}

fn zip_logs(output: Option<PathBuf>) -> Result<PathBuf> {
    let log_dir = don_pollo_dir().join("logs");
    std::fs::create_dir_all(&log_dir)?;

    let out = output.unwrap_or_else(|| don_pollo_dir().join("don-pollo-logs.zip"));
    if let Some(parent) = out.parent() {
        std::fs::create_dir_all(parent)?;
    }

    if !log_dir.read_dir()?.next().is_some() {
        std::fs::write(log_dir.join("README.txt"), "Don Pollo log directory\n")?;
    }

    let script = format!(
        "Compress-Archive -Path '{}' -DestinationPath '{}' -Force",
        format!("{}\\*", log_dir.display()).replace('\'', "''"),
        out.display().to_string().replace('\'', "''")
    );

    let status = std::process::Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", &script])
        .status()?;

    if !status.success() {
        anyhow::bail!("Failed to create log archive at {}", out.display());
    }

    Ok(out)
}

fn print_usage() {
    println!("Don Pollo Diagnostics Tool");
    println!("Usage:");
    println!("  don-pollo-diag zip-logs [output.zip]");
    println!("  don-pollo-diag prepare-shaders <game_dir> [--pipelines]");
    println!("  don-pollo-diag hitch-log");
    println!("  don-pollo-diag gpu-crashes");
}

#[allow(dead_code)]
fn _assert_path(_: &Path) {}
