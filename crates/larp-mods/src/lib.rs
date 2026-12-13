//! larp-mods: Mods loader
//! .dll/.asi in mods/ folder, LARP_MODS_DIR, LARP_NO_MODS, ViceHook passthrough

#![warn(missing_docs)]

pub mod loader;
pub mod asi;
pub mod vicehook;

use anyhow::Result;
use std::path::{Path, PathBuf};
use parking_lot::RwLock;
use std::sync::Arc;
use libloading::Library;

/// Mods configuration
#[derive(Debug, Clone)]
pub struct ModsConfig {
    pub enabled: bool,
    pub mods_dir: PathBuf,
    pub additional_dirs: Vec<PathBuf>,
    pub vicehook_path: Option<PathBuf>,
}

impl Default for ModsConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            mods_dir: PathBuf::from("mods"),
            additional_dirs: vec![],
            vicehook_path: None,
        }
    }
}

/// Mods manager
pub struct ModsManager {
    config: RwLock<ModsConfig>,
    loaded_dlls: RwLock<Vec<Library>>,
    loaded_asis: RwLock<Vec<Library>>,
}

impl ModsManager {
    pub fn new(config: &ModsConfig) -> Result<Self> {
        Ok(Self {
            config: RwLock::new(config.clone()),
            loaded_dlls: RwLock::new(Vec::new()),
            loaded_asis: RwLock::new(Vec::new()),
        })
    }

    pub fn load_all(&self) -> Result<()> {
        let config = self.config.read();
        if !config.enabled { return Ok(()); }
        
        // Load .dll mods
        self.load_dll_mods(&config.mods_dir)?;
        for dir in &config.additional_dirs {
            self.load_dll_mods(dir)?;
        }
        
        // Load .asi mods (except ViceHook)
        self.load_asi_mods(&config.mods_dir)?;
        for dir in &config.additional_dirs {
            self.load_asi_mods(dir)?;
        }
        
        // Load ViceHook if present
        if let Some(vh) = &config.vicehook_path {
            self.load_vicehook(vh)?;
        }
        
        Ok(())
    }

    fn load_dll_mods(&self, dir: &Path) -> Result<()> {
        if !dir.exists() { return Ok(()); }
        
        for entry in walkdir::WalkDir::new(dir).max_depth(1) {
            let entry = entry?;
            if entry.path().extension().and_then(|s| s.to_str()) == Some("dll") {
                unsafe {
                    let lib = Library::new(entry.path())?;
                    tracing::info!("Loaded DLL mod: {:?}", entry.path());
                    self.loaded_dlls.write().push(lib);
                }
            }
        }
        Ok(())
    }

    fn load_asi_mods(&self, dir: &Path) -> Result<()> {
        if !dir.exists() { return Ok(()); }
        
        for entry in walkdir::WalkDir::new(dir).max_depth(1) {
            let entry = entry?;
            if entry.path().extension().and_then(|s| s.to_str()) == Some("asi") {
                // Skip ViceHook ASI (loaded separately)
                if entry.path().file_stem().and_then(|s| s.to_str()) == Some("vicehook") {
                    continue;
                }
                unsafe {
                    let lib = Library::new(entry.path())?;
                    tracing::info!("Loaded ASI mod: {:?}", entry.path());
                    self.loaded_asis.write().push(lib);
                }
            }
        }
        Ok(())
    }

    fn load_vicehook(&self, path: &Path) -> Result<()> {
        if path.exists() {
            unsafe {
                let lib = Library::new(path)?;
                tracing::info!("Loaded ViceHook: {:?}", path);
                // ViceHook handles its own ASI loading
            }
        }
        Ok(())
    }
}