//! Zip Logs for Bug Reports

use anyhow::Result;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;
use zip::write::FileOptions;
use std::fs::File;
use std::io::Write;
use chrono::Local;

/// Create sanitized log zip
pub fn create_zip_logs(log_dir: &Path, output: Option<PathBuf>) -> Result<PathBuf> {
    let timestamp = Local::now().format("%Y%m%d-%H%M%S").to_string();
    let zip_name = output.unwrap_or_else(|| 
        log_dir.join(format!("don-pollo-logs-{}.zip", timestamp))
    );
    
    let zip_file = File::create(&zip_name)?;
    let mut zip = zip::ZipWriter::new(zip_file);
    let options = FileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated)
        .unix_permissions(0o644);
    
    // Add log files
    for entry in WalkDir::new(log_dir) {
        let entry = entry?;
        let path = entry.path();
        
        if path.is_file() && path.extension().map_or(false, |e| e == "log" || e == "txt") {
            let rel_path = path.strip_prefix(log_dir).unwrap();
            let mut sanitized = String::new();
            
            // Read and sanitize
            let content = std::fs::read_to_string(path)?;
            for line in content.lines() {
                sanitized.push_str(&sanitize_line(line));
                sanitized.push('\n');
            }
            
            zip.start_file(rel_path.to_string_lossy().to_string(), options)?;
            zip.write_all(sanitized.as_bytes())?;
        }
    }
    
    // Add system info
    zip.start_file("system_info.txt", options)?;
    let sys_info = collect_system_info();
    zip.write_all(sys_info.as_bytes())?;
    
    zip.finish()?;
    Ok(zip_name)
}

fn sanitize_line(line: &str) -> String {
    // Remove user paths
    line.replace(&std::env::var("USERPROFILE").unwrap_or_default(), "%USERPROFILE%")
        .replace(&std::env::var("HOME").unwrap_or_default(), "%HOME%")
        .replace(&std::env::var("USERNAME").unwrap_or_default(), "%USERNAME%")
}

fn collect_system_info() -> String {
    let mut info = String::new();
    info.push_str(&format!("Don Pollo Logs - {}\n", Local::now()));
    info.push_str(&format!("OS: {}\n", std::env::consts::OS));
    info.push_str(&format!("Arch: {}\n", std::env::consts::ARCH));
    
    // GPU info would be added here
    
    info
}