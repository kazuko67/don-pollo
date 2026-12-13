//! Don Pollo Launcher - Entry point.

use tauri::{Manager, State};

mod commands;
mod state;

use crate::state::LauncherState;

/// Remove the WebView2 HTTP/GPU caches on every start so a new UI build
/// can never be masked by a stale cached page from a previous version.
fn clear_webview_cache() {
    let Some(local) = std::env::var_os("LOCALAPPDATA") else { return; };
    let base = std::path::PathBuf::from(local)
        .join("com.donpollo.launcher")
        .join("EBWebView");

    let cache_dirs: [[&str; 2]; 5] = [
        ["Default", "Cache"],
        ["Default", "Code Cache"],
        ["Default", "GPUCache"],
        ["Default", "DawnCache"],
        ["Default", "Service Worker"],
    ];

    for parts in cache_dirs {
        let mut path = base.clone();
        for part in parts {
            path.push(part);
        }
        let _ = std::fs::remove_dir_all(path);
    }
}

fn main() {
    clear_webview_cache();

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let state = LauncherState::new();
            app.manage(state);

            // Auto-apply recommended on startup
            let handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                if let Some(state) = handle.try_state::<LauncherState>() {
                    state.apply_recommended();
                }
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            // Start tab
            commands::get_gpu_info,
            commands::select_game_folder,
            commands::apply_recommended_settings,
            commands::launch_game,

            // Graphics tab
            commands::get_graphics_settings,
            commands::update_graphics_settings,
            commands::get_available_resolutions,
            commands::get_upscaler_options,
            commands::get_framegen_options,

            // Controls tab
            commands::get_controls_settings,
            commands::update_controls_settings,
            commands::get_key_bindings,
            commands::update_key_binding,
            commands::reset_key_bindings,

            // Problems tab
            commands::get_problems_list,
            commands::apply_fix,
            commands::reset_to_defaults,

            // Runtimes tab
            commands::get_runtimes_status,
            commands::download_runtime,
            commands::verify_runtimes,

            // Language tab
            commands::get_languages,
            commands::set_language,

            // Saves tab
            commands::get_saves_info,
            commands::migrate_saves,
            commands::backup_saves,

            // Diagnostics tab
            commands::zip_logs,
            commands::get_performance_stats,
            commands::prepare_shaders,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
