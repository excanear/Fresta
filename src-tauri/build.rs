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
];

fn main() {
    tauri_build::try_build(
        tauri_build::Attributes::new()
            .app_manifest(tauri_build::AppManifest::new().commands(COMMANDS)),
    )
    .expect("failed to prepare the application build");
}
