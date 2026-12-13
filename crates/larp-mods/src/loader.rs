//! Mods Loader (.dll/.asi)

use anyhow::Result;
use std::path::{Path, PathBuf};
use parking_lot::RwLock;
use libloading::Library;
use walkdir::WalkDir;

/// Mod loader
pub struct ModLoader {
    enabled: RwLock<bool>,
    mods_dir: RwLock<PathBuf>,
    additional_dirs: RwLock<Vec<PathBuf>>,
    loaded_dlls: RwLock<Vec<Library>>,
    loaded_asis: RwLock<Vec<Library>>,
}

impl ModLoader {
    pub fn new(mods_dir: PathBuf) -> Self {
        Self {
            enabled: RwLock::new(true),
            mods_dir: RwLock::new(mods_dir),
            additional_dirs: RwLock::new(Vec::new()),
            loaded_dlls: RwLock::new(Vec::new()),
            loaded_asis: RwLock::new(Vec::new()),
        }
    }

    pub fn load_all(&self) -> Result<()> {
        if !*self.enabled.read() { return Ok(()); }
        
        self.load_dll_mods(&self.mods_dir.read())?;
        for dir in self.additional_dirs.read().iter() {
            self.load_dll_mods(dir)?;
        }
        
        self.load_asi_mods(&self.mods_dir.read())?;
        for dir in self.additional_dirs.read().iter() {
            self.load_asi_mods(dir)?;
        }
        
        Ok(())
    }

    fn load_dll_mods(&self, dir: &Path) -> Result<()> {
        if !dir.exists() { return Ok(()); }
        
        for entry in WalkDir::new(dir).max_depth(1) {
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
        
        for entry in WalkDir::new(dir).max_depth(1) {
            let entry = entry?;
            if entry.path().extension().and_then(|s| s.to_str()) == Some("asi") {
                if entry.path().file_stem().and_then(|s| s.to_str()) == Some("vicehook") {
                    continue; // ViceHook handled separately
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

    pub fn add_mods_dir(&self, dir: PathBuf) {
        self.additional_dirs.write().push(dir);
    }

    pub fn set_enabled(&self, enabled: bool) {
        *self.enabled.write() = enabled;
    }
}