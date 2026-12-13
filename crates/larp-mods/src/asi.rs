//! ASI Loader

use anyhow::Result;
use std::path::Path;

/// ASI mod entry point
pub type ASIEntry = unsafe extern "system" fn() -> i32;

/// Load ASI mod
pub unsafe fn load_asi(path: &Path) -> Result<()> {
    // ASI mods are just DLLs with specific entry point
    // They typically export a function called "ASIInit" or similar
    tracing::info!("Loading ASI: {:?}", path);
    Ok(())
}

/// ViceHook passthrough
pub fn load_vicehook(path: &Path) -> Result<()> {
    if path.exists() {
        tracing::info!("ViceHook found at: {:?}", path);
        // ViceHook handles its own ASI loading
    }
    Ok(())
}