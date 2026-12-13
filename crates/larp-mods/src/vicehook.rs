//! ViceHook Integration

use anyhow::Result;
use std::path::Path;

/// ViceHook manager
pub struct ViceHookManager {
    loaded: bool,
    path: Option<std::path::PathBuf>,
}

impl ViceHookManager {
    pub fn new() -> Self {
        Self {
            loaded: false,
            path: None,
        }
    }

    pub fn load(&mut self, path: &Path) -> Result<()> {
        if path.exists() {
            self.path = Some(path.to_path_buf());
            self.loaded = true;
            tracing::info!("ViceHook loaded: {:?}", path);
        }
        Ok(())
    }

    pub fn is_loaded(&self) -> bool {
        self.loaded
    }
}