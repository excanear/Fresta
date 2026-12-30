//! The complete surface the interface can reach. Every input is validated here.

use std::path::PathBuf;

use serde::Serialize;
use strix_desktop_core::check::{Action, Check};
use strix_desktop_core::endpoint::Endpoint;
use strix_desktop_core::error::{AppError, ErrorCode, Result};
use strix_desktop_core::settings::{Settings, SettingsStore};
use strix_desktop_platform::computer::{Computer, inspect_computer};
use strix_desktop_platform::installed::{self, Distribution};
use strix_desktop_services::ollama::{self, Inventory, Ollama};
use strix_desktop_services::strix::VersionCache;
use strix_desktop_services::{bridge, docker, wsl};
use tauri::State;
use tokio::sync::Mutex;

pub struct AppState {
    /// Held across read-change-write so two saves cannot overwrite each other,
    /// and never while waiting for the network.
    store: Mutex<SettingsStore>,
    relay: PathBuf,
    strix: VersionCache,
    /// One start at a time per service; a second caller waits and finds it running.
    starting_docker: Mutex<()>,
    starting_ollama: Mutex<()>,
}

impl AppState {
    pub fn new(store: SettingsStore, relay: PathBuf) -> Self {
        Self {
            store: Mutex::new(store),
            relay,
            strix: VersionCache::default(),
            starting_docker: Mutex::default(),
            starting_ollama: Mutex::default(),
        }
    }

    async fn settings(&self) -> Result<Settings> {
        self.store.lock().await.load()
    }

    /// Applies a change to the latest saved settings.
    async fn change(
        &self,
        apply: impl FnOnce(&mut Settings) -> Result<()>,
    ) -> Result<SettingsView> {
        let store = self.store.lock().await;
        let mut settings = store.load()?;
        let before = settings.clone();
        apply(&mut settings)?;
        if settings != before {
            store.save(&settings)?;
        }
        Ok(view(settings, &store))
    }

    /// A WSL 2 distribution that can be inspected, if there is one.
    async fn distribution(&self) -> Result<Option<String>> {
        let saved = self.settings().await?.distribution;
        let all = distributions()?;
        Ok(wsl::choose(&all, saved.as_deref())
            .filter(|chosen| chosen.wsl_version == 2)
            .map(|chosen| chosen.name.clone()))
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

fn distributions() -> Result<Vec<Distribution>> {
    installed::distributions().map_err(|_| {
        AppError::new(
            ErrorCode::ComputerUnreadable,
            "Não foi possível ler as distribuições do WSL.",
        )
    })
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
    state.change(|_| Ok(())).await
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
    state
        .change(|settings| {
            if settings.endpoint != endpoint {
                settings.endpoint = endpoint;
                settings.model = None;
            }
            Ok(())
        })
        .await
}

/// The model is checked again here; the interface's opinion is not trusted.
#[tauri::command]
pub async fn select_model(name: String, state: State<'_, AppState>) -> Result<SettingsView> {
    let endpoint = state.settings().await?.endpoint;
    let ollama = Ollama::connect(endpoint.clone()).await?;
    let model = ollama.require_usable(&name).await?.model.name;
    state
        .change(|settings| {
            if settings.endpoint != endpoint {
                return Err(AppError::new(
                    ErrorCode::ModelNotFound,
                    "A máquina mudou durante a verificação.",
                )
                .hint("Escolha o modelo de novo."));
            }
            settings.model = Some(model);
            Ok(())
        })
        .await
}

#[tauri::command]
pub async fn list_distributions() -> Result<Vec<Distribution>> {
    distributions()
}

#[tauri::command]
pub async fn choose_distribution(name: String, state: State<'_, AppState>) -> Result<SettingsView> {
    if !distributions()?.iter().any(|item| item.name == name) {
        return Err(AppError::new(
            ErrorCode::UnknownDistribution,
            "Esta distribuição não existe mais.",
        ));
    }
    state
        .change(|settings| {
            settings.distribution = Some(name);
            Ok(())
        })
        .await
}

#[tauri::command]
pub async fn set_auto_start(enabled: bool, state: State<'_, AppState>) -> Result<SettingsView> {
    state
        .change(|settings| {
            settings.auto_start = enabled;
            Ok(())
        })
        .await
}

#[tauri::command]
pub async fn check_ubuntu(state: State<'_, AppState>) -> Result<Check> {
    let saved = state.settings().await?.distribution;
    let all = distributions()?;
    let contents = match state.distribution().await? {
        Some(name) => Some(wsl::inspect(&name).await),
        None => None,
    };
    Ok(wsl::check(&all, saved.as_deref(), contents.as_ref()))
}

#[tauri::command]
pub async fn check_docker(state: State<'_, AppState>) -> Result<Check> {
    Ok(docker::check(state.distribution().await?.as_deref()).await)
}

#[tauri::command]
pub async fn check_strix(state: State<'_, AppState>) -> Result<Check> {
    let Some(name) = state.distribution().await? else {
        return Ok(needs_ubuntu());
    };
    match wsl::inspect(&name).await {
        Ok(contents) => Ok(state.strix.check(&name, contents.strix.as_ref()).await),
        Err(_) => Ok(needs_ubuntu()),
    }
}

/// Whether Strix, inside Ubuntu, can reach the configured Ollama.
#[tauri::command]
pub async fn check_ai_path(state: State<'_, AppState>) -> Result<Check> {
    let endpoint = state.settings().await?.endpoint;
    let local = endpoint.is_this_computer();
    let port = endpoint.port();
    let ollama = Ollama::connect(endpoint).await?;
    if !ollama.responds().await {
        let check = Check::blocked("O Ollama não está respondendo.");
        return Ok(if local && installed::ollama_app().is_some() {
            check.action(Action::StartOllama)
        } else {
            check
        });
    }
    let Some(name) = state.distribution().await? else {
        return Ok(needs_ubuntu());
    };
    if !local {
        return Ok(bridge::check_other_machine(&name, &ollama.portable_url()).await);
    }
    let check = bridge::check_this_computer(&name, &state.relay, port).await;
    Ok(if check.is_ready() && ollama::is_exposed(port).await {
        check.hint(
            "Este Ollama também aceita conexões de outras máquinas, se o firewall permitir. Para fechar, saia do Ollama e inicie-o por este aplicativo.",
        )
    } else {
        check
    })
}

fn needs_ubuntu() -> Check {
    Check::blocked("Depende do Ubuntu.")
}

/// Does nothing when Docker already answers.
#[tauri::command]
pub async fn start_docker(state: State<'_, AppState>) -> Result<()> {
    let _turn = state.starting_docker.lock().await;
    docker::start().await
}

/// Does nothing when the local Ollama already answers.
#[tauri::command]
pub async fn start_ollama(state: State<'_, AppState>) -> Result<()> {
    let _turn = state.starting_ollama.lock().await;
    ollama::start(&state.settings().await?.endpoint).await
}
