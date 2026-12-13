//! Steam/SteamOS Integration

use std::path::PathBuf;

/// Steam integration
pub struct SteamIntegration {
    app_id: u32,
    install_dir: Option<PathBuf>,
}

impl SteamIntegration {
    pub fn new(app_id: u32) -> Self {
        Self {
            app_id,
            install_dir: Self::find_install_dir(app_id),
        }
    }

    fn find_install_dir(app_id: u32) -> Option<PathBuf> {
        // Check Steam library folders
        let steam_paths = vec![
            dirs::home_dir()?.join(".steam/steam"),
            PathBuf::from("/mnt/steam"),
            PathBuf::from("C:/Program Files (x86)/Steam"),
        ];
        
        for steam_path in steam_paths {
            let app_path = steam_path.join("steamapps/common").join(&app_id.to_string());
            if app_path.exists() {
                return Some(app_path);
            }
            
            // Check libraryfolders.vdf
            // Simplified
        }
        
        None
    }

    pub fn get_game_path(&self) -> Option<PathBuf> {
        self.install_dir.clone()
    }

    pub fn is_running_under_steam(&self) -> bool {
        std::env::var("SteamAppId").is_ok() || std::env::var("SteamGameId").is_ok()
    }
}