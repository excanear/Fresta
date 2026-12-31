#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;

use std::path::PathBuf;

use commands::{AppState, Programs, SetupFolders};
use fresta_core::settings::SettingsStore;
use tauri::{AppHandle, Manager, WindowEvent};

/// The other programs are installed next to the application.
fn beside(name: &str) -> std::io::Result<PathBuf> {
    Ok(std::env::current_exe()?.with_file_name(name))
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
            let settings = app.path().app_config_dir()?;
            let programs = Programs {
                relay: beside("fresta-relay.exe")?,
                helper: beside("fresta-admin.exe")?,
            };
            app.manage(AppState::new(
                SettingsStore::new(&settings),
                programs,
                SetupFolders {
                    notes: settings.join("setup.json"),
                    downloads: app.path().app_local_data_dir()?.join("downloads"),
                },
            ));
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
            commands::launch_strix,
            commands::resume_evaluation,
            commands::stop_evaluation,
            commands::current_evaluation,
            commands::closing_requested,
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
            commands::setup_overview,
            commands::start_setup,
            commands::reinstall_strix,
            commands::cancel_setup,
            commands::current_setup,
            commands::restart_windows,
            commands::open_docker_license,
            commands::created_environment,
            commands::remove_environment,
            commands::external_status,
            commands::check_external,
            commands::save_external_key,
            commands::remove_external_key,
            commands::choose_provider,
            commands::select_external_model,
            commands::set_budget,
        ])
        // Closing would stop an evaluation or installation, so the interface asks first.
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event
                && window.state::<AppState>().ask_before_closing()
            {
                api.prevent_close();
                bring_forward(window.app_handle());
            }
        })
        .run(tauri::generate_context!())
        .expect("failed to start Fresta Intelligence");
}

#[cfg(test)]
mod tests {
    /// A command left out of either list compiles, and then fails only when used.
    #[test]
    fn every_command_is_allowed() {
        let commands = include_str!("main.rs")
            .lines()
            .filter_map(|line| line.trim().strip_prefix("commands::")?.strip_suffix(','));
        let mut found = 0;
        for name in commands {
            found += 1;
            let permission = format!("\"allow-{}\"", name.replace('_', "-"));
            assert!(
                include_str!("../build.rs").contains(&format!("\"{name}\"")),
                "{name} is missing from build.rs"
            );
            assert!(
                include_str!("../capabilities/main.json").contains(&permission),
                "{name} is missing from capabilities/main.json"
            );
        }
        assert!(found > 40);
    }
}
