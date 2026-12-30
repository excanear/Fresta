//! The complete surface the interface can reach. Every input is validated here.

use serde::Serialize;
use strix_desktop_core::endpoint::Endpoint;
use strix_desktop_core::error::{AppError, ErrorCode, Result};
use strix_desktop_core::settings::{Settings, SettingsStore};
use strix_desktop_platform::{Computer, inspect_computer};
use strix_desktop_services::ollama::{Inventory, Ollama};
use tauri::State;
use tokio::sync::Mutex;

pub struct AppState {
    /// Held across read-change-write so two saves cannot overwrite each other.
    store: Mutex<SettingsStore>,
}

impl AppState {
    pub fn new(store: SettingsStore) -> Self {
        Self {
            store: Mutex::new(store),
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingsView {
    #[serde(flatten)]
    settings: Settings,
    is_this_computer: bool,
    file: String,
}

fn view(settings: Settings, store: &SettingsStore) -> SettingsView {
    SettingsView {
        is_this_computer: settings.endpoint.is_this_computer(),
        file: store.path().display().to_string(),
        settings,
    }
}

#[tauri::command]
pub async fn get_computer() -> Result<Computer> {
    tauri::async_runtime::spawn_blocking(inspect_computer)
        .await
        .ok()
        .and_then(|computer| computer.ok())
        .ok_or_else(|| {
            AppError::new(
                ErrorCode::ComputerUnreadable,
                "Não foi possível ler os dados deste computador.",
            )
        })
}

#[tauri::command]
pub async fn get_settings(state: State<'_, AppState>) -> Result<SettingsView> {
    let store = state.store.lock().await;
    Ok(view(store.load()?, &store))
}

/// Checks an address without saving it.
#[tauri::command]
pub async fn check_inference(address: String) -> Result<Inventory> {
    Ollama::connect(Endpoint::parse(&address)?)
        .await?
        .inventory()
        .await
}

/// Changing the machine clears the model, which belonged to the old one.
#[tauri::command]
pub async fn save_endpoint(address: String, state: State<'_, AppState>) -> Result<SettingsView> {
    let endpoint = Endpoint::parse(&address)?;
    let store = state.store.lock().await;
    let mut settings = store.load()?;
    if settings.endpoint != endpoint {
        settings = Settings {
            endpoint,
            model: None,
        };
        store.save(&settings)?;
    }
    Ok(view(settings, &store))
}

/// The model is checked again here; the interface's opinion is not trusted.
#[tauri::command]
pub async fn select_model(name: String, state: State<'_, AppState>) -> Result<SettingsView> {
    let store = state.store.lock().await;
    let mut settings = store.load()?;
    let ollama = Ollama::connect(settings.endpoint.clone()).await?;
    settings.model = Some(ollama.require_usable(&name).await?.model.name);
    store.save(&settings)?;
    Ok(view(settings, &store))
}
