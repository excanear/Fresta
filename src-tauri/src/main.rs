#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;

use commands::AppState;
use strix_desktop_core::settings::SettingsStore;
use tauri::Manager;

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            let store = SettingsStore::new(&app.path().app_config_dir()?);
            app.manage(AppState::new(store));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_computer,
            commands::get_settings,
            commands::check_inference,
            commands::save_endpoint,
            commands::select_model,
        ])
        .run(tauri::generate_context!())
        .expect("failed to start Strix Desktop");
}
