//! Shader Prewarming (Offline Compilation)

use anyhow::Result;
use std::path::PathBuf;
use walkdir::WalkDir;

/// Shader Prewarmer
pub struct ShaderPrewarmer {
    cache_dir: PathBuf,
}

impl ShaderPrewarmer {
    pub fn new() -> Self {
        Self {
            cache_dir: dirs::cache_dir()
                .unwrap_or_default()
                .join("don-pollo/shaders"),
        }
    }

    pub async fn prewarm(&self, game_path: &PathBuf, pipelines: bool) -> Result<()> {
        tracing::info!("Starting shader prewarm for: {}", game_path.display());
        
        // Find all HLSL shaders in game directory
        let shader_dirs = vec![
            game_path.join("shaders"),
            game_path.join("Shaders"),
            game_path.join("bin/shaders"),
        ];
        
        for dir in shader_dirs {
            if dir.exists() {
                self.prewarm_directory(&dir).await?;
            }
        }
        
        if pipelines {
            self.prewarm_pipelines().await?;
        }
        
        tracing::info!("Shader prewarm complete");
        Ok(())
    }

    async fn prewarm_directory(&self, dir: &PathBuf) -> Result<()> {
        for entry in WalkDir::new(dir) {
            let entry = entry?;
            if entry.file_type().is_file() {
                if let Some(ext) = entry.path().extension() {
                    if ext == "hlsl" || ext == "fx" {
                        tracing::debug!("Prewarming: {}", entry.path().display());
                        // Would compile shader here
                    }
                }
            }
        }
        Ok(())
    }

    async fn prewarm_pipelines(&self) -> Result<()> {
        // Precompile common PSO combinations
        Ok(())
    }
}