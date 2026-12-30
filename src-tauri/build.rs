/// Listing the commands makes each one deny-by-default until a capability allows it.
const COMMANDS: &[&str] = &[
    "get_computer",
    "get_settings",
    "check_inference",
    "save_endpoint",
    "select_model",
];

fn main() {
    tauri_build::try_build(
        tauri_build::Attributes::new()
            .app_manifest(tauri_build::AppManifest::new().commands(COMMANDS)),
    )
    .expect("failed to prepare the application build");
}
