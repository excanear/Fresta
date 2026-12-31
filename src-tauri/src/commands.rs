//! The complete surface the interface can reach. Every input is validated here.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use fresta_core::check::CheckState;
use fresta_core::check::{Action, Check};
use fresta_core::endpoint::Endpoint;
use fresta_core::error::{AppError, ErrorCode, Result};
use fresta_core::evaluation::Request;
use fresta_core::external::{Provider, check_budget, check_key};
use fresta_core::model::check_library_name;
use fresta_core::settings::{Settings, SettingsStore};
use fresta_platform::computer::{Computer, inspect_computer};
use fresta_platform::installed::{self, Distribution};
use fresta_platform::{credential, process};
use fresta_services::download::{Download, Downloader};
use fresta_services::evaluations::{self, Ai, Evaluation, Live, Runner, Setup, Work};
use fresta_services::launcher;
use fresta_services::ollama::{self, Inventory, Ollama, Trial};
use fresta_services::openrouter::{self, Hosted, OpenRouter};
use fresta_services::report::{self, Format, Report};
use fresta_services::setup::{self, Installer, Overview, Place, Progress, Step};
use fresta_services::strix::VersionCache;
use fresta_services::{bridge, components, docker, wsl};
use serde::Serialize;
use tauri::{AppHandle, Manager, State};
use tauri_plugin_dialog::DialogExt;
use tokio::sync::Mutex;

/// Programs installed next to the application.
pub struct Programs {
    pub relay: PathBuf,
    /// The only one that runs as administrator.
    pub helper: PathBuf,
}

pub struct SetupFolders {
    pub notes: PathBuf,
    pub downloads: PathBuf,
}

pub struct AppState {
    /// Held across read-change-write so two saves cannot overwrite each other,
    /// and never while waiting for the network.
    store: Mutex<SettingsStore>,
    programs: Programs,
    setup_folders: SetupFolders,
    installer: Installer,
    strix: VersionCache,
    /// One start at a time per service; a second caller waits and finds it running.
    starting_docker: Mutex<()>,
    starting_ollama: Mutex<()>,
    evaluations: Runner,
    downloads: Downloader,
    /// A trial loads a whole model, so only one runs at a time.
    trying: Mutex<()>,
    /// The person tried to close the window during an evaluation or installation.
    closing: Arc<AtomicBool>,
}

impl AppState {
    pub fn new(store: SettingsStore, programs: Programs, setup_folders: SetupFolders) -> Self {
        Self {
            store: Mutex::new(store),
            programs,
            setup_folders,
            installer: Installer::default(),
            strix: VersionCache::default(),
            starting_docker: Mutex::default(),
            starting_ollama: Mutex::default(),
            evaluations: Runner::default(),
            downloads: Downloader::default(),
            trying: Mutex::default(),
            closing: Arc::default(),
        }
    }

    pub fn ask_before_closing(&self) -> bool {
        let running = self.evaluations.current().is_some() || self.installer.is_running();
        self.closing.store(running, Ordering::Relaxed);
        running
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
    if state.evaluations.current().is_some() {
        return Err(AppError::new(
            ErrorCode::Busy,
            "Não é possível trocar durante uma avaliação.",
        ));
    }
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

/// Whether Strix, inside Ubuntu, can reach the configured AI.
#[tauri::command]
pub async fn check_ai_path(state: State<'_, AppState>) -> Result<Check> {
    let settings = state.settings().await?;
    if settings.provider == Provider::OpenRouter {
        let Some(name) = state.distribution().await? else {
            return Ok(needs_ubuntu());
        };
        return Ok(if openrouter::reaches(&name).await {
            Check::ready("O Ubuntu alcança o OpenRouter.")
        } else {
            Check::attention("O Ubuntu não alcança o OpenRouter.").hint(
                "Confira a internet. Uma VPN ou um firewall pode estar bloqueando a rede do WSL.",
            )
        });
    }
    let endpoint = settings.endpoint;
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
    let check = bridge::check_this_computer(&name, &state.programs.relay, port).await;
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

/// Opens the Windows folder picker. The interface has no file access.
#[tauri::command]
pub async fn choose_folder(app: AppHandle) -> Option<String> {
    let (answer, chosen) = tokio::sync::oneshot::channel();
    app.dialog().file().pick_folder(|folder| {
        let _ = answer.send(folder);
    });
    let folder = chosen.await.ok()??.into_path().ok()?;
    Some(folder.display().to_string())
}

/// Checks everything an evaluation needs at the moment it starts.
async fn prepare(
    settings: Settings,
    distribution: Option<String>,
    relay: PathBuf,
) -> Result<Setup> {
    let not_ready = |message: &str| {
        AppError::new(ErrorCode::NotReady, message).hint("Abra Sistema e verifique os componentes.")
    };
    let distribution = distribution.ok_or_else(|| not_ready("O Ubuntu não está pronto."))?;
    let hosted = settings.provider == Provider::OpenRouter;
    let chosen = if hosted {
        settings.external_model
    } else {
        settings.model
    };
    let model = chosen.ok_or_else(|| {
        AppError::new(ErrorCode::NotReady, "Nenhum modelo de IA foi escolhido.")
            .hint("Escolha um em Modelos de IA.")
    })?;
    let contents = wsl::inspect(&distribution)
        .await
        .map_err(|_| not_ready("O Ubuntu não iniciou."))?;
    let strix = contents
        .strix
        .ok_or_else(|| not_ready("O Strix não está instalado."))?
        .path;
    let docker = docker::check(Some(&distribution)).await;
    if docker.state != CheckState::Ready {
        return Err(not_ready(&docker.detail));
    }
    if hosted {
        if !settings.accepts_external {
            return Err(needs_consent());
        }
        let client = external()?;
        let model = client.require_ready(&model).await?;
        if model.free && !settings.accepts_free {
            return Err(needs_free_consent());
        }
        return Ok(Setup {
            distribution,
            strix,
            ai: Ai::OpenRouter {
                model,
                key: client.key().into(),
                budget_usd: check_budget(settings.budget_usd)?,
            },
        });
    }
    let local_port = settings
        .endpoint
        .is_this_computer()
        .then(|| settings.endpoint.port());
    let ollama = Ollama::connect(settings.endpoint).await?;
    let model = ollama.require_usable(&model).await?;
    Ok(Setup {
        distribution,
        strix,
        ai: Ai::Own {
            relay,
            ollama,
            local_port,
            model: Box::new(model),
        },
    })
}

impl AppState {
    async fn begin(&self, work: Work) -> Result<String> {
        self.require_no_setup()?;
        let settings = self.settings().await?;
        let ready = prepare(
            settings,
            self.distribution().await?,
            self.programs.relay.clone(),
        );
        self.evaluations.start(work, ready).await
    }

    async fn storage(&self) -> Result<String> {
        self.distribution().await?.ok_or_else(|| {
            AppError::new(
                ErrorCode::NotReady,
                "As avaliações ficam no Ubuntu, que não está pronto.",
            )
            .hint("Abra Sistema e verifique os componentes.")
        })
    }
}

#[tauri::command]
pub async fn start_evaluation(request: Request, state: State<'_, AppState>) -> Result<String> {
    state.begin(Work::New(request.check()?)).await
}

/// Prepares everything and opens Strix in its own terminal window. The Fresta
/// application does not run the analysis: from here the person uses Strix's CLI.
#[tauri::command]
pub async fn launch_strix(target: launcher::Target, state: State<'_, AppState>) -> Result<()> {
    let not_ready = |message: &str| {
        AppError::new(ErrorCode::NotReady, message).hint("Abra Sistema e verifique os componentes.")
    };
    let settings = state.settings().await?;
    if settings.provider != Provider::OpenRouter {
        return Err(AppError::new(ErrorCode::NotReady, "A IA externa não está configurada.")
            .hint("Abra Modelos de IA, escolha o OpenRouter e salve a chave."));
    }
    if let Some(dollars) = target.budget_usd {
        check_budget(dollars)?;
    }
    let distribution = state
        .distribution()
        .await?
        .ok_or_else(|| not_ready("O Ubuntu não está pronto."))?;
    let contents = wsl::inspect(&distribution)
        .await
        .map_err(|_| not_ready("O Ubuntu não iniciou."))?;
    let strix = contents
        .strix
        .ok_or_else(|| not_ready("O Strix não está instalado."))?
        .path;
    let docker = docker::check(Some(&distribution)).await;
    if docker.state != CheckState::Ready {
        return Err(not_ready(&docker.detail));
    }
    let model_id = settings.external_model.ok_or_else(|| {
        AppError::new(ErrorCode::NotReady, "Nenhum modelo de IA foi escolhido.")
            .hint("Escolha um em Modelos de IA.")
    })?;
    let client = external()?;
    let model = client.require_usable(&model_id).await?;
    launcher::open(&distribution, &strix, &target, &model, client.key()).map_err(|_| {
        AppError::new(ErrorCode::StartFailed, "Não foi possível abrir o Strix.")
            .hint("Tente de novo. Se persistir, reinicie o computador.")
    })
}

/// Continues with the target and authorization recorded when it was created.
#[tauri::command]
pub async fn resume_evaluation(id: String, state: State<'_, AppState>) -> Result<String> {
    if !evaluations::show(&state.storage().await?, &id)
        .await?
        .can_resume
    {
        return Err(AppError::new(
            ErrorCode::EvaluationFailed,
            "Esta avaliação não pode ser retomada.",
        )
        .hint("Crie outra com o mesmo alvo."));
    }
    state.begin(Work::Resume(id)).await
}

#[tauri::command]
pub fn stop_evaluation(state: State<'_, AppState>) {
    state.evaluations.stop();
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Current {
    live: Option<Live>,
    wants_to_close: bool,
}

/// Cheap: answers from memory.
#[tauri::command]
pub fn current_evaluation(state: State<'_, AppState>) -> Current {
    Current {
        live: state.evaluations.current(),
        wants_to_close: state.closing.load(Ordering::Relaxed),
    }
}

/// Whether the person tried to close the window during an installation.
#[tauri::command]
pub fn closing_requested(state: State<'_, AppState>) -> bool {
    state.closing.load(Ordering::Relaxed)
}

#[tauri::command]
pub async fn list_evaluations(state: State<'_, AppState>) -> Result<Vec<Evaluation>> {
    evaluations::list(&state.storage().await?).await
}

#[tauri::command]
pub async fn show_evaluation(id: String, state: State<'_, AppState>) -> Result<Evaluation> {
    evaluations::show(&state.storage().await?, &id).await
}

/// `true` stops the evaluation, waits for it to be saved and closes. An
/// installation stops at its next download, never in the middle of an installer.
#[tauri::command]
pub async fn answer_close(close: bool, app: AppHandle, state: State<'_, AppState>) -> Result<()> {
    if !close {
        state.closing.store(false, Ordering::Relaxed);
        return Ok(());
    }
    state.evaluations.stop();
    while state.evaluations.current().is_some() || state.installer.is_running() {
        state.installer.cancel();
        tokio::time::sleep(std::time::Duration::from_millis(200)).await;
    }
    app.exit(0);
    Ok(())
}

#[tauri::command]
pub async fn load_report(id: String, state: State<'_, AppState>) -> Result<Report> {
    report::load(&state.storage().await?, &id).await
}

/// Only writes where the person chose in the Windows save dialog.
/// Resolves to the path, or `None` when they gave up.
#[tauri::command]
pub async fn export_report(
    id: String,
    format: Format,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<Option<String>> {
    let storage = state.storage().await?;
    let content = report::export(&storage, &id, format).await?;
    let target = evaluations::show(&storage, &id).await?.about.target;
    let (kind, extension) = format.file_type();
    let (answer, chosen) = tokio::sync::oneshot::channel();
    let mut dialog = app.dialog().file();
    // Windows ransomware protection blocks new programs in Documents and
    // Desktop, with a misleading "file not found". Downloads is left open.
    if let Ok(downloads) = app.path().download_dir() {
        dialog = dialog.set_directory(downloads);
    }
    dialog
        .set_file_name(report::file_name(&target, extension))
        .add_filter(kind, &[extension])
        .save_file(|path| {
            let _ = answer.send(path);
        });
    let Some(path) = chosen
        .await
        .ok()
        .flatten()
        .and_then(|path| path.into_path().ok())
    else {
        return Ok(None);
    };
    std::fs::write(&path, content).map_err(|_| {
        AppError::new(
            ErrorCode::ExportFailed,
            "O Windows não deixou salvar neste local.",
        )
        .hint("Escolha outra pasta e confira se o arquivo não está aberto.")
    })?;
    Ok(Some(path.display().to_string()))
}

#[tauri::command]
pub async fn start_download(name: String, state: State<'_, AppState>) -> Result<()> {
    let name = check_library_name(&name)?;
    let ollama = Ollama::connect(state.settings().await?.endpoint).await?;
    state.downloads.start(ollama, name)
}

#[tauri::command]
pub fn cancel_download(state: State<'_, AppState>) {
    state.downloads.cancel();
}

/// Cheap: answers from memory.
#[tauri::command]
pub fn current_download(state: State<'_, AppState>) -> Option<Download> {
    state.downloads.current()
}

impl AppState {
    /// Models cannot be loaded or removed under a running evaluation.
    fn require_idle(&self) -> Result<()> {
        if self.evaluations.current().is_some() {
            return Err(AppError::new(
                ErrorCode::Busy,
                "Não é possível fazer isso durante uma avaliação.",
            )
            .hint("Espere ela terminar ou pare-a antes."));
        }
        Ok(())
    }
}

/// Opens the model exactly as an evaluation would and asks for one tool call.
#[tauri::command]
pub async fn try_model(name: String, state: State<'_, AppState>) -> Result<Trial> {
    state.require_idle()?;
    let _turn = state
        .trying
        .try_lock()
        .map_err(|_| AppError::new(ErrorCode::Busy, "Já existe um teste em andamento."))?;
    let ollama = Ollama::connect(state.settings().await?.endpoint).await?;
    let model = ollama.require_usable(&name).await?;
    let context = ollama.load(&model).await?;
    ollama.try_out(&model.model.name, context).await
}

#[tauri::command]
pub async fn remove_model(name: String, state: State<'_, AppState>) -> Result<SettingsView> {
    state.require_idle()?;
    let endpoint = state.settings().await?.endpoint;
    Ollama::connect(endpoint.clone())
        .await?
        .remove(&name)
        .await?;
    state
        .change(|settings| {
            if settings.endpoint == endpoint && settings.model.as_ref() == Some(&name) {
                settings.model = None;
            }
            Ok(())
        })
        .await
}

impl AppState {
    fn require_no_setup(&self) -> Result<()> {
        if self.installer.is_running() {
            return Err(AppError::new(
                ErrorCode::Busy,
                "Espere a instalação dos componentes terminar.",
            ));
        }
        Ok(())
    }

    async fn place(&self) -> Result<Place> {
        let settings = self.settings().await?;
        Ok(Place {
            notes: self.setup_folders.notes.clone(),
            downloads: self.setup_folders.downloads.clone(),
            helper: self.programs.helper.clone(),
            distribution: settings.distribution,
            local_ollama: settings.provider == Provider::Ollama
                && settings.endpoint.is_this_computer(),
        })
    }
}

/// Looks at the computer. Changes nothing.
#[tauri::command]
pub async fn setup_overview(state: State<'_, AppState>) -> Result<Overview> {
    Ok(state.place().await?.overview().await)
}

#[tauri::command]
pub async fn start_setup(accepts_license: bool, state: State<'_, AppState>) -> Result<()> {
    state.require_idle()?;
    state
        .installer
        .start(state.place().await?, accepts_license, None)
}

/// Replaces the Strix program. Evaluations and settings stay.
#[tauri::command]
pub async fn reinstall_strix(state: State<'_, AppState>) -> Result<()> {
    state.require_idle()?;
    state
        .installer
        .start(state.place().await?, false, Some(Step::Strix))
}

#[tauri::command]
pub fn cancel_setup(state: State<'_, AppState>) {
    state.installer.cancel();
}

/// Cheap: answers from memory.
#[tauri::command]
pub fn current_setup(state: State<'_, AppState>) -> Option<Progress> {
    state.installer.current()
}

#[tauri::command]
pub fn restart_windows(state: State<'_, AppState>) -> Result<()> {
    state.require_idle()?;
    state.require_no_setup()?;
    setup::restart_windows()
}

/// Opens one fixed address in the person's browser.
#[tauri::command]
pub fn open_docker_license() -> Result<()> {
    let browser = process::system_program("rundll32.exe");
    std::process::Command::new(browser)
        .args(["url.dll,FileProtocolHandler", components::DOCKER_LICENSE])
        .spawn()
        .map(drop)
        .map_err(|_| {
            AppError::new(ErrorCode::StartFailed, "O navegador não abriu.")
                .hint(format!("Abra {} no navegador.", components::DOCKER_LICENSE))
        })
}

/// Name of the Ubuntu this application created, if there is one.
#[tauri::command]
pub async fn created_environment(state: State<'_, AppState>) -> Result<Option<String>> {
    Ok(state.place().await?.created())
}

/// Deletes that Ubuntu with every evaluation in it. The interface asks first.
#[tauri::command]
pub async fn remove_environment(state: State<'_, AppState>) -> Result<()> {
    state.require_idle()?;
    state.require_no_setup()?;
    setup::remove_environment(&state.place().await?).await
}

/// Name of the key in the Windows Credential Manager.
const EXTERNAL_KEY: &str = "openrouter";

fn vault(_: impl std::error::Error) -> AppError {
    AppError::new(
        ErrorCode::Storage,
        "O Windows não deixou usar o Gerenciador de Credenciais.",
    )
}

fn needs_consent() -> AppError {
    AppError::new(
        ErrorCode::NotAuthorized,
        "Falta aceitar o envio de dados para a IA externa.",
    )
    .hint("Abra Modelos de IA e confirme.")
}

fn needs_free_consent() -> AppError {
    AppError::new(
        ErrorCode::NotAuthorized,
        "Falta aceitar que o modelo gratuito pode usar os dados para treino.",
    )
    .hint("Escolha o modelo de novo em Modelos de IA e confirme.")
}

fn external() -> Result<OpenRouter> {
    let key = credential::read(EXTERNAL_KEY)
        .map_err(vault)?
        .ok_or_else(|| {
            AppError::new(
                ErrorCode::InvalidKey,
                "Nenhuma chave do OpenRouter foi salva.",
            )
            .hint("Cole a sua em Modelos de IA.")
        })?;
    OpenRouter::new(key)
}

/// Whether a key is saved. The key itself never goes back to the interface.
#[tauri::command]
pub fn external_status() -> Result<bool> {
    Ok(credential::read(EXTERNAL_KEY).map_err(vault)?.is_some())
}

#[tauri::command]
pub async fn check_external() -> Result<Hosted> {
    external()?.inventory().await
}

/// Saves the key only after OpenRouter accepts it.
#[tauri::command]
pub async fn save_external_key(key: String) -> Result<Hosted> {
    let client = OpenRouter::new(check_key(&key)?)?;
    let hosted = client.inventory().await?;
    credential::save(EXTERNAL_KEY, client.key()).map_err(vault)?;
    Ok(hosted)
}

#[tauri::command]
pub fn remove_external_key(state: State<'_, AppState>) -> Result<()> {
    state.require_idle()?;
    credential::remove(EXTERNAL_KEY).map_err(vault)
}

/// `accepts` records that the person agreed to send data to external AI.
#[tauri::command]
pub async fn choose_provider(
    provider: Provider,
    accepts: bool,
    state: State<'_, AppState>,
) -> Result<SettingsView> {
    state
        .change(|settings| {
            settings.accepts_external |= accepts && provider == Provider::OpenRouter;
            if provider == Provider::OpenRouter && !settings.accepts_external {
                return Err(needs_consent());
            }
            settings.provider = provider;
            Ok(())
        })
        .await
}

/// `accepts` records that the person agreed that free models may train on the data.
#[tauri::command]
pub async fn select_external_model(
    id: String,
    accepts: bool,
    state: State<'_, AppState>,
) -> Result<SettingsView> {
    let model = external()?.require_usable(&id).await?;
    state
        .change(|settings| {
            settings.accepts_free |= accepts && model.free;
            if model.free && !settings.accepts_free {
                return Err(needs_free_consent());
            }
            settings.external_model = Some(model.id);
            Ok(())
        })
        .await
}

#[tauri::command]
pub async fn set_budget(dollars: u32, state: State<'_, AppState>) -> Result<SettingsView> {
    let dollars = check_budget(dollars)?;
    state
        .change(|settings| {
            settings.budget_usd = dollars;
            Ok(())
        })
        .await
}
