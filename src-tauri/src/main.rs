#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;

use std::path::PathBuf;

use commands::AppState;
use strix_desktop_core::settings::SettingsStore;
use tauri::Manager;

/// The relay is installed next to the application.
fn relay_program() -> std::io::Result<PathBuf> {
    Ok(std::env::current_exe()?.with_file_name("strix-desktop-relay.exe"))
}

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            let store = SettingsStore::new(&app.path().app_config_dir()?);
            app.manage(AppState::new(store, relay_program()?));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_computer,
            commands::get_settings,
            commands::check_inference,
            commands::save_endpoint,
            commands::select_model,
            commands::list_distributions,
            commands::choose_distribution,
            commands::set_auto_start,
            commands::check_ubuntu,
            commands::check_docker,
            commands::check_strix,
            commands::check_ai_path,
            commands::start_docker,
            commands::start_ollama,
        ])
        .run(tauri::generate_context!())
        .expect("failed to start Strix Desktop");
}
