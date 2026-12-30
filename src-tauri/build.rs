/// Listing the commands makes each one deny-by-default until a capability allows it.
const COMMANDS: &[&str] = &[
    "get_computer",
    "get_settings",
    "check_inference",
    "save_endpoint",
    "select_model",
    "list_distributions",
    "choose_distribution",
    "set_auto_start",
    "check_ubuntu",
    "check_docker",
    "check_strix",
    "check_ai_path",
    "start_docker",
    "start_ollama",
    "choose_folder",
    "start_evaluation",
    "resume_evaluation",
    "stop_evaluation",
    "current_evaluation",
    "list_evaluations",
    "show_evaluation",
    "answer_close",
    "load_report",
    "export_report",
    "start_download",
    "cancel_download",
    "current_download",
    "try_model",
    "remove_model",
    "setup_overview",
    "start_setup",
    "reinstall_strix",
    "cancel_setup",
    "current_setup",
    "restart_windows",
    "open_docker_license",
    "created_environment",
    "remove_environment",
];

fn main() {
    tauri_build::try_build(
        tauri_build::Attributes::new()
            .app_manifest(tauri_build::AppManifest::new().commands(COMMANDS)),
    )
    .expect("failed to prepare the application build");
}
