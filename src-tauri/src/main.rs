#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;

use std::path::PathBuf;

use commands::AppState;
use strix_desktop_core::settings::SettingsStore;
use tauri::{AppHandle, Manager, WindowEvent};

/// The relay is installed next to the application.
fn relay_program() -> std::io::Result<PathBuf> {
    Ok(std::env::current_exe()?.with_file_name("strix-desktop-relay.exe"))
}

fn bring_forward(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}

fn main() {
    tauri::Builder::default()
        // A second copy would compete for the same evaluation, so it only
        // brings the first one forward. This plugin must come first.
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            bring_forward(app);
        }))
        .plugin(tauri_plugin_dialog::init())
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
            commands::choose_folder,
            commands::start_evaluation,
            commands::resume_evaluation,
            commands::stop_evaluation,
            commands::current_evaluation,
            commands::list_evaluations,
            commands::show_evaluation,
            commands::answer_close,
            commands::load_report,
            commands::export_report,
            commands::start_download,
            commands::cancel_download,
            commands::current_download,
            commands::try_model,
            commands::remove_model,
        ])
        // Closing would stop a running evaluation, so the interface asks first.
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event
                && window.state::<AppState>().ask_before_closing()
            {
                api.prevent_close();
                bring_forward(window.app_handle());
            }
        })
        .run(tauri::generate_context!())
        .expect("failed to start Strix Desktop");
}
