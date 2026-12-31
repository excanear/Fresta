//! The assistant that installs what is missing.
//!
//! Progress is never trusted from a file: every step looks at the computer
//! first, so running it again after a failure or restart simply continues.

use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use fresta_core::error::{AppError, ErrorCode, Result};
use fresta_platform::installed::{self, Distribution};
use fresta_platform::virtualization::{self, Elevated, Readiness};
use fresta_platform::{computer, process, trust};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use tokio::process::Command;
use tokio::sync::oneshot;

use crate::components::{self, Component};
use crate::fetch::{self, Source};
use crate::{docker, wsl};

const INSTALL_LIMIT: Duration = Duration::from_secs(45 * 60);
const LINUX_LIMIT: Duration = Duration::from_secs(15 * 60);
const GIB: u64 = 1 << 30;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Step {
    Windows,
    Ubuntu,
    Docker,
    Ollama,
    Strix,
    Sandbox,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum StepState {
    Done,
    Needed,
    /// Docker is stopped, so there is no way to know yet.
    Unchecked,
    /// The assistant cannot solve it; `problem` says what to do.
    Blocked,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StepView {
    pub step: Step,
    pub state: StepState,
    pub download_bytes: u64,
    pub problem: Option<AppError>,
}

impl StepView {
    fn new(step: Step, done: bool) -> Self {
        let state = if done {
            StepState::Done
        } else {
            StepState::Needed
        };
        Self {
            step,
            state,
            download_bytes: if done { 0 } else { step.download_bytes() },
            problem: None,
        }
    }

    fn blocked(step: Step, problem: AppError) -> Self {
        Self {
            state: StepState::Blocked,
            problem: Some(problem),
            ..Self::new(step, false)
        }
    }

    /// Room still to be taken. Nothing when only the connection is missing.
    fn disk_bytes(&self) -> u64 {
        if self.state == StepState::Needed && self.download_bytes == 0 {
            0
        } else {
            self.step.disk_bytes()
        }
    }
}

impl Step {
    fn download_bytes(self) -> u64 {
        match self {
            Self::Windows => components::WSL.bytes,
            // Close enough to announce; the real size is read before downloading.
            Self::Ubuntu => 390_000_000,
            Self::Docker => components::DOCKER.bytes,
            Self::Ollama => components::OLLAMA.bytes,
            Self::Strix => components::STRIX.bytes,
            Self::Sandbox => 1_600_000_000,
        }
    }

    /// Generous estimate of the room taken, download included.
    fn disk_bytes(self) -> u64 {
        GIB * match self {
            Self::Windows | Self::Strix => 1,
            Self::Ubuntu => 3,
            Self::Docker => 4,
            Self::Ollama => 7,
            Self::Sandbox => 8,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Overview {
    pub steps: Vec<StepView>,
    pub restart_needed: bool,
    pub license: &'static str,
}

/// Facts that only the assistant knows. Losing the file loses nothing vital.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct Notes {
    /// Seconds since 1970. A restart is due while Windows is older than this.
    windows_changed_at: Option<u64>,
    created: Option<Created>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Created {
    name: String,
    id: String,
}

/// Where things live and what the person chose, read when work begins.
#[derive(Clone)]
pub struct Place {
    pub notes: PathBuf,
    pub downloads: PathBuf,
    pub helper: PathBuf,
    /// The distribution chosen in the settings, if any.
    pub distribution: Option<String>,
    /// False with Ollama on another machine or with external AI.
    pub local_ollama: bool,
}

impl Place {
    fn read(&self) -> Notes {
        fs::read(&self.notes)
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default()
    }

    fn change(&self, apply: impl FnOnce(&mut Notes)) -> Result<()> {
        let mut notes = self.read();
        apply(&mut notes);
        let write = || -> std::io::Result<()> {
            if let Some(folder) = self.notes.parent() {
                fs::create_dir_all(folder)?;
            }
            fs::write(&self.notes, serde_json::to_vec_pretty(&notes)?)
        };
        write()
            .map_err(|_| AppError::new(ErrorCode::Storage, "Não foi possível salvar o andamento."))
    }

    fn restart_needed(&self) -> bool {
        self.read()
            .windows_changed_at
            .is_some_and(|changed| changed > virtualization::boot_time())
    }

    fn chosen(&self) -> Option<Distribution> {
        let all = installed::distributions().ok()?;
        wsl::choose(&all, self.distribution.as_deref()).cloned()
    }

    /// The distribution this assistant made, if it is still the same one.
    pub fn created(&self) -> Option<String> {
        let created = self.read().created?;
        (installed::distribution_id(&created.name)? == created.id).then_some(created.name)
    }

    pub async fn overview(&self) -> Overview {
        let mut steps = Vec::new();
        for step in self.steps() {
            steps.push(self.look(step).await);
        }
        Overview {
            steps,
            restart_needed: self.restart_needed(),
            license: components::DOCKER_LICENSE,
        }
    }

    fn steps(&self) -> Vec<Step> {
        let mut steps = vec![Step::Windows, Step::Ubuntu, Step::Docker];
        if self.local_ollama {
            steps.push(Step::Ollama);
        }
        steps.extend([Step::Strix, Step::Sandbox]);
        steps
    }

    async fn look(&self, step: Step) -> StepView {
        match step {
            Step::Windows => match virtualization::readiness().await {
                Readiness::Ready => StepView::new(step, true),
                Readiness::NeedsInstall => StepView::new(step, false),
                Readiness::VirtualizationOff => StepView::blocked(
                    step,
                    AppError::new(
                        ErrorCode::NotReady,
                        "A virtualização está desligada neste computador.",
                    )
                    .hint("Ela é ligada na BIOS ou UEFI, com o nome Intel VT-x, Intel Virtualization Technology, AMD-V ou SVM. O manual do computador mostra como entrar lá."),
                ),
                Readiness::Unknown => StepView::blocked(
                    step,
                    AppError::new(
                        ErrorCode::ComputerUnreadable,
                        "O Windows não informou se consegue rodar o Ubuntu.",
                    )
                    .hint("Reinicie o computador e tente de novo."),
                ),
            },
            Step::Ubuntu => match self.chosen() {
                Some(found) if found.wsl_version == 2 => StepView::new(step, true),
                Some(found) => StepView::blocked(
                    step,
                    AppError::new(
                        ErrorCode::NotReady,
                        format!("{} usa o WSL 1, e o Strix precisa do WSL 2.", found.name),
                    )
                    .hint("Escolha outra distribuição em Sistema."),
                ),
                None if self.distribution.is_some() => StepView::blocked(
                    step,
                    AppError::new(
                        ErrorCode::UnknownDistribution,
                        "A distribuição escolhida não existe mais.",
                    )
                    .hint("Escolha outra em Sistema."),
                ),
                None => StepView::new(step, false),
            },
            Step::Docker => StepView::new(step, installed::docker_cli().is_some()),
            Step::Ollama => StepView::new(step, installed::ollama_app().is_some()),
            Step::Strix => {
                let done = match self.chosen() {
                    Some(found) if found.wsl_version == 2 => wsl::inspect(&found.name)
                        .await
                        .is_ok_and(|contents| contents.strix.is_some()),
                    _ => false,
                };
                StepView::new(step, done)
            }
            Step::Sandbox => {
                if installed::docker_cli().is_some() && docker::engine_version().await.is_none() {
                    return StepView {
                        state: StepState::Unchecked,
                        download_bytes: 0,
                        ..StepView::new(step, false)
                    };
                }
                let (repository, tag) = (components::SANDBOX_REPOSITORY, components::SANDBOX_TAG);
                if !docker::has_image(repository, tag).await {
                    return StepView::new(step, false);
                }
                // The image is useless while Ubuntu cannot reach Docker.
                let distribution = self.chosen().map(|found| found.name);
                let reachable = docker::check(distribution.as_deref()).await.is_ready();
                StepView {
                    download_bytes: 0,
                    ..StepView::new(step, reachable)
                }
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Activity {
    Checking,
    Downloading,
    /// Cannot be interrupted safely.
    Installing,
    WaitingPermission,
    Starting,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    Running,
    Finished,
    Restart,
    Cancelled,
    Failed,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Progress {
    pub outcome: Outcome,
    pub step: Option<Step>,
    pub activity: Activity,
    pub done_bytes: u64,
    pub total_bytes: u64,
    pub error: Option<AppError>,
}

#[derive(Default)]
struct Slot {
    progress: Option<Progress>,
    cancel: Option<oneshot::Sender<()>>,
}

#[derive(Clone, Default)]
pub struct Installer(Arc<Mutex<Slot>>);

impl Installer {
    fn slot(&self) -> MutexGuard<'_, Slot> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn current(&self) -> Option<Progress> {
        self.slot().progress.clone()
    }

    pub fn is_running(&self) -> bool {
        self.current()
            .is_some_and(|progress| progress.outcome == Outcome::Running)
    }

    /// Only downloads can be interrupted. Cutting an installer in the middle
    /// could leave a component broken.
    pub fn cancel(&self) {
        let mut slot = self.slot();
        let downloading = slot.progress.as_ref().is_some_and(|progress| {
            progress.outcome == Outcome::Running && progress.activity == Activity::Downloading
        });
        if downloading && let Some(cancel) = slot.cancel.take() {
            let _ = cancel.send(());
        }
    }

    fn change(&self, apply: impl FnOnce(&mut Progress)) {
        if let Some(progress) = self.slot().progress.as_mut() {
            apply(progress);
        }
    }

    fn enter(&self, step: Step, activity: Activity) {
        self.change(|progress| {
            progress.step = Some(step);
            progress.activity = activity;
            progress.done_bytes = 0;
            progress.total_bytes = 0;
        });
    }

    fn bytes(&self, done: u64, total: u64) {
        self.change(|progress| {
            progress.done_bytes = done;
            progress.total_bytes = total;
        });
    }

    /// `again` installs one step even though it looks ready.
    pub fn start(&self, place: Place, accepts_license: bool, again: Option<Step>) -> Result<()> {
        let mut slot = self.slot();
        if slot
            .progress
            .as_ref()
            .is_some_and(|progress| progress.outcome == Outcome::Running)
        {
            return Err(AppError::new(
                ErrorCode::Busy,
                "A instalação já está em andamento.",
            ));
        }
        let (cancel, cancelled) = oneshot::channel();
        *slot = Slot {
            progress: Some(Progress {
                outcome: Outcome::Running,
                step: None,
                activity: Activity::Checking,
                done_bytes: 0,
                total_bytes: 0,
                error: None,
            }),
            cancel: Some(cancel),
        };
        drop(slot);
        let this = self.clone();
        tokio::spawn(async move {
            let work = this.run(&place, accepts_license, again);
            let (outcome, error) = tokio::select! {
                // First, so a cancelled download never moves on to installing.
                biased;
                Ok(()) = cancelled => (Outcome::Cancelled, None),
                result = work => match result {
                    Ok(outcome) => (outcome, None),
                    Err(error) => (Outcome::Failed, Some(error)),
                },
            };
            this.change(|progress| {
                progress.outcome = outcome;
                progress.error = error;
            });
        });
        Ok(())
    }

    async fn run(
        &self,
        place: &Place,
        accepts_license: bool,
        again: Option<Step>,
    ) -> Result<Outcome> {
        if std::env::consts::ARCH != "x86_64" {
            return Err(AppError::new(
                ErrorCode::NotReady,
                "Este assistente só funciona em computadores x64.",
            ));
        }
        if place.restart_needed() {
            return Ok(Outcome::Restart);
        }
        let steps = match again {
            Some(step) => vec![step],
            None => place.steps(),
        };
        let mut needed = Vec::new();
        let mut room = 0;
        for step in steps {
            let view = place.look(step).await;
            if let Some(problem) = view.problem {
                return Err(problem);
            }
            if view.state != StepState::Done || again.is_some() {
                room += view.disk_bytes();
                needed.push(step);
            }
        }
        if needed.contains(&Step::Docker) && !accepts_license {
            return Err(AppError::new(
                ErrorCode::NotAuthorized,
                "Para instalar o Docker Desktop é preciso aceitar a licença dele.",
            ));
        }
        require_space(&place.downloads, room)?;
        let client = fetch::client()?;
        for step in needed {
            self.enter(step, Activity::Checking);
            match step {
                Step::Windows => {
                    self.windows(place, &client).await?;
                    return Ok(Outcome::Restart);
                }
                Step::Ubuntu => self.ubuntu(place, &client).await?,
                Step::Docker => self.docker(place, &client).await?,
                Step::Ollama => self.ollama(place, &client).await?,
                Step::Strix => self.strix(place, &client).await?,
                Step::Sandbox => self.sandbox(place).await?,
            }
        }
        // Only disappears when empty; other files are never touched.
        let _ = fs::remove_dir(&place.downloads);
        Ok(Outcome::Finished)
    }

    async fn fetch(
        &self,
        step: Step,
        client: &Client,
        source: Source<'_>,
        place: &Place,
    ) -> Result<(PathBuf, trust::Checked)> {
        self.enter(step, Activity::Downloading);
        let total = source.bytes;
        fetch::fetch(client, &source, &place.downloads, |done| {
            self.bytes(done, total);
        })
        .await
    }

    async fn windows(&self, place: &Place, client: &Client) -> Result<()> {
        let source = source(&components::WSL);
        let (package, checked) = self.fetch(Step::Windows, client, source, place).await?;
        self.enter(Step::Windows, Activity::WaitingPermission);
        match virtualization::install_wsl(&place.helper, &package).await {
            Elevated::Done => {}
            Elevated::Refused => {
                return Err(AppError::new(
                    ErrorCode::NotAuthorized,
                    "O Windows não recebeu a autorização de administrador.",
                )
                .hint("Sem ela não dá para ativar o WSL. Tente de novo e escolha Sim na pergunta do Windows."));
            }
            Elevated::Failed => {
                return Err(
                    install_failed("O Windows não conseguiu ativar o WSL.").hint(
                        "Instale as atualizações pendentes do Windows, reinicie e tente de novo.",
                    ),
                );
            }
        }
        discard(&package, checked);
        place.change(|notes| notes.windows_changed_at = Some(virtualization::now()))?;
        let _ = installed::open_after_restart();
        Ok(())
    }

    async fn ubuntu(&self, place: &Place, client: &Client) -> Result<()> {
        let release = ubuntu_release(client).await?;
        let source = Source {
            url: &release.url,
            file: "ubuntu-24.04.wsl",
            bytes: release.bytes,
            sha256: &release.sha256,
        };
        let (file, checked) = self.fetch(Step::Ubuntu, client, source, place).await?;
        self.enter(Step::Ubuntu, Activity::Installing);
        create_distribution(components::UBUNTU, &file, None).await?;
        discard(&file, checked);
        let id = installed::distribution_id(components::UBUNTU).ok_or_else(ubuntu_failed)?;
        place.change(|notes| {
            notes.created = Some(Created {
                name: components::UBUNTU.into(),
                id,
            });
        })
    }

    async fn docker(&self, place: &Place, client: &Client) -> Result<()> {
        let source = source(&components::DOCKER);
        let (installer, checked) = self.fetch(Step::Docker, client, source, place).await?;
        self.enter(Step::Docker, Activity::Installing);
        require_signature(&installer, components::DOCKER_SIGNER).await?;
        // For this user only, which Docker recommends and needs no administrator.
        let mut command = process::hidden(&installer);
        command.args([
            "install",
            "--user",
            "--quiet",
            "--accept-license",
            "--backend=wsl-2",
        ]);
        finish(command, "O Docker Desktop não foi instalado.").await?;
        discard(&installer, checked);
        if installed::docker_cli().is_none() {
            return Err(install_failed("O Docker Desktop não foi instalado."));
        }
        Ok(())
    }

    async fn ollama(&self, place: &Place, client: &Client) -> Result<()> {
        let source = source(&components::OLLAMA);
        let (installer, checked) = self.fetch(Step::Ollama, client, source, place).await?;
        self.enter(Step::Ollama, Activity::Installing);
        require_signature(&installer, components::OLLAMA_SIGNER).await?;
        let mut command = process::hidden(&installer);
        // The same options Ollama's own script uses.
        command.args(["/VERYSILENT", "/NORESTART", "/SUPPRESSMSGBOXES"]);
        finish(command, "O Ollama não foi instalado.").await?;
        discard(&installer, checked);
        if installed::ollama_app().is_none() {
            return Err(install_failed("O Ollama não foi instalado."));
        }
        Ok(())
    }

    async fn strix(&self, place: &Place, client: &Client) -> Result<()> {
        let distribution = place.chosen().ok_or_else(ubuntu_failed)?.name;
        let source = source(&components::STRIX);
        let (archive, checked) = self.fetch(Step::Strix, client, source, place).await?;
        self.enter(Step::Strix, Activity::Installing);
        install_strix(&distribution, &archive).await?;
        discard(&archive, checked);
        Ok(())
    }

    async fn sandbox(&self, place: &Place) -> Result<()> {
        self.enter(Step::Sandbox, Activity::Starting);
        let distribution = place.chosen().map(|found| found.name);
        if let Some(name) = &distribution {
            docker::connect_before_start(name).await?;
        }
        docker::start().await?;
        if !docker::has_image(components::SANDBOX_REPOSITORY, components::SANDBOX_TAG).await {
            self.enter(Step::Sandbox, Activity::Downloading);
            docker::pull_image(
                components::SANDBOX_REPOSITORY,
                components::SANDBOX_TAG,
                |done, total| self.bytes(done, total),
            )
            .await?;
        }
        self.enter(Step::Sandbox, Activity::Checking);
        let check = docker::wait_for_access(distribution.as_deref()).await;
        if check.is_ready() {
            return Ok(());
        }
        let error = AppError::new(ErrorCode::NotReady, check.detail);
        Err(match check.hint {
            Some(hint) => error.hint(hint),
            None => error,
        })
    }
}

fn source(component: &'static Component) -> Source<'static> {
    Source {
        url: component.url,
        file: component.file,
        bytes: component.bytes,
        sha256: component.sha256,
    }
}

/// The lock must go before the file can.
fn discard(path: &Path, checked: trust::Checked) {
    drop(checked);
    let _ = fs::remove_file(path);
}

fn require_space(folder: &Path, bytes: u64) -> Result<()> {
    let free = computer::inspect_computer().ok().and_then(|computer| {
        computer
            .disks
            .iter()
            .find(|disk| folder.starts_with(&disk.mount))
            .map(|disk| disk.free_bytes)
    });
    match free {
        Some(free) if free < bytes => Err(AppError::new(
            ErrorCode::Storage,
            format!(
                "A instalação precisa de cerca de {} GB livres no disco do Windows, e há {} GB.",
                bytes / GIB,
                free / GIB
            ),
        )
        .hint("Libere espaço e tente de novo.")),
        _ => Ok(()),
    }
}

async fn require_signature(path: &Path, signer: &str) -> Result<()> {
    if trust::is_signed_by(path, signer).await {
        return Ok(());
    }
    Err(AppError::new(
        ErrorCode::UntrustedFile,
        format!("O instalador não tem a assinatura de {signer}."),
    )
    .hint("Por segurança, ele não foi executado."))
}

async fn finish(command: Command, message: &str) -> Result<()> {
    match process::run(command, INSTALL_LIMIT).await {
        Ok(finished) if finished.success => Ok(()),
        _ => Err(install_failed(message)),
    }
}

fn install_failed(message: &str) -> AppError {
    AppError::new(ErrorCode::InstallFailed, message)
        .hint("Reinicie o computador e tente de novo. O que já foi instalado é aproveitado.")
}

fn ubuntu_failed() -> AppError {
    install_failed("O Ubuntu não foi instalado.")
}

struct Release {
    url: String,
    sha256: String,
    bytes: u64,
}

async fn ubuntu_release(client: &Client) -> Result<Release> {
    let failed = || {
        AppError::new(
            ErrorCode::DownloadFailed,
            "Não foi possível consultar a versão atual do Ubuntu.",
        )
        .hint("Confira a internet e tente de novo.")
    };
    let limit = Duration::from_secs(60);
    let list = async {
        let response = client.get(components::DISTRIBUTIONS).timeout(limit);
        response.send().await.ok()?.text().await.ok()
    };
    let (url, sha256) = list
        .await
        .and_then(|text| parse_release(&text))
        .ok_or_else(failed)?;
    let head = client.head(&url).timeout(limit).send().await;
    let bytes = head
        .ok()
        .filter(|response| response.status().is_success())
        .and_then(|response| {
            let length = response.headers().get("content-length")?;
            length.to_str().ok()?.parse().ok()
        })
        .ok_or_else(failed)?;
    Ok(Release { url, sha256, bytes })
}

/// Accepts only an Ubuntu address with a checksum.
fn parse_release(text: &str) -> Option<(String, String)> {
    let list: serde_json::Value = serde_json::from_str(text).ok()?;
    let entry = list["ModernDistributions"]["Ubuntu"]
        .as_array()?
        .iter()
        .find(|entry| entry["Name"] == components::UBUNTU)?;
    let url = entry["Amd64Url"]["Url"].as_str()?;
    let sha256 = entry["Amd64Url"]["Sha256"].as_str()?;
    let sha256 = sha256.strip_prefix("0x").unwrap_or(sha256);
    let valid = url.starts_with("https://releases.ubuntu.com/")
        && sha256.len() == 64
        && sha256.bytes().all(|byte| byte.is_ascii_hexdigit());
    valid.then(|| (url.into(), sha256.into()))
}

/// Creates the ordinary user Strix runs as. It has no password, so it cannot
/// become administrator of the distribution.
const PREPARE_USER: &str = r#"
set -eu
id strix >/dev/null 2>&1 || useradd --create-home --shell /bin/bash --uid 1000 strix
groupadd --force docker
usermod --append --groups docker strix
if ! grep -qs '^\[user\]' /etc/wsl.conf; then printf '\n[user]\ndefault=strix\n' >> /etc/wsl.conf; fi
command -v python3 >/dev/null
"#;

async fn create_distribution(name: &str, file: &Path, location: Option<&Path>) -> Result<()> {
    let wsl_exe = || {
        let mut command = process::hidden(&process::system_program("wsl.exe"));
        command.env("WSL_UTF8", "1");
        command
    };
    let mut install = wsl_exe();
    install
        .args(["--install", "--no-launch", "--name", name, "--from-file"])
        .arg(file);
    if let Some(location) = location {
        install.arg("--location").arg(location);
    }
    let installed = process::run(install, LINUX_LIMIT).await;
    if !installed.is_ok_and(|finished| finished.success) {
        return Err(ubuntu_failed());
    }
    let mut prepare = wsl_exe();
    prepare.args([
        "--distribution",
        name,
        "--user",
        "root",
        "--exec",
        "/bin/sh",
        "-c",
        PREPARE_USER,
    ]);
    let mut default_user = wsl_exe();
    default_user.args(["--manage", name, "--set-default-user", "strix"]);
    for command in [prepare, default_user] {
        let done = process::run(command, LINUX_LIMIT).await;
        if !done.is_ok_and(|finished| finished.success) {
            return Err(install_failed(
                "O Ubuntu foi instalado, mas não ficou pronto.",
            ));
        }
    }
    Ok(())
}

/// The final rename is atomic, so a working Strix is never left half replaced.
const UNPACK_STRIX: &str = r#"
set -eu
cd "$HOME"
mkdir -p .strix/bin
new=$(mktemp -d .strix/bin/.new.XXXXXX)
trap 'rm -rf "$new"' EXIT
tar -xzf - --no-same-owner -C "$new" "$1"
chmod 755 "$new/$1"
mv -f "$new/$1" .strix/bin/strix
"#;

async fn install_strix(distribution: &str, archive: &Path) -> Result<()> {
    let failed = || install_failed("O Strix não foi instalado.");
    let input = File::open(archive).map_err(|_| failed())?;
    let mut command = wsl::command(
        distribution,
        "/bin/sh",
        &["-c", UNPACK_STRIX, "sh", components::STRIX_MEMBER],
    );
    command.stdin(input);
    match process::run(command, LINUX_LIMIT).await {
        Ok(finished) if finished.success => Ok(()),
        _ => Err(failed()),
    }
}

/// Deletes the distribution this assistant made, with everything inside.
pub async fn remove_environment(place: &Place) -> Result<()> {
    let name = place.created().ok_or_else(|| {
        AppError::new(
            ErrorCode::UnknownDistribution,
            "Não há um Ubuntu criado por este aplicativo.",
        )
    })?;
    unregister(&name).await?;
    place.change(|notes| notes.created = None)
}

async fn unregister(name: &str) -> Result<()> {
    let mut command = process::hidden(&process::system_program("wsl.exe"));
    command.args(["--unregister", name]);
    finish(command, "O Ubuntu não foi removido.").await?;
    // WSL leaves an empty folder in the Start Menu. A folder with anything
    // inside is not empty, so Windows refuses to remove it.
    if let Some(data) = std::env::var_os("APPDATA") {
        let menu = Path::new(&data).join(r"Microsoft\Windows\Start Menu\Programs");
        let _ = fs::remove_dir(menu.join(name));
    }
    Ok(())
}

/// Restarts Windows after giving open programs time to ask about unsaved work.
pub fn restart_windows() -> Result<()> {
    let program = process::system_program("shutdown.exe");
    let _ = installed::open_after_restart();
    std::process::Command::new(program)
        .args(["/r", "/t", "10"])
        .spawn()
        .map(drop)
        .map_err(|_| {
            AppError::new(ErrorCode::StartFailed, "O Windows não aceitou reiniciar.")
                .hint("Reinicie pelo Menu Iniciar.")
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn place(folder: &Path) -> Place {
        Place {
            notes: folder.join("setup.json"),
            downloads: folder.join("downloads"),
            helper: folder.join("nada.exe"),
            distribution: None,
            local_ollama: false,
        }
    }

    #[test]
    fn a_restart_is_due_until_windows_starts_again() {
        let folder = std::env::temp_dir().join(format!("strix-setup-{}", std::process::id()));
        let place = place(&folder);
        assert!(!place.restart_needed());
        let set = |time| place.change(|notes| notes.windows_changed_at = Some(time));
        set(virtualization::now()).unwrap();
        assert!(place.restart_needed());
        set(virtualization::boot_time() - 60).unwrap();
        assert!(!place.restart_needed());
        fs::write(&place.notes, b"{estragado").unwrap();
        assert!(!place.restart_needed());
        assert_eq!(place.created(), None);
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_distribution_made_by_someone_else_is_never_ours() {
        let folder = std::env::temp_dir().join(format!("strix-setup-own-{}", std::process::id()));
        let place = place(&folder);
        for found in installed::distributions().unwrap() {
            let name = found.name;
            place
                .change(|notes| {
                    notes.created = Some(Created {
                        name,
                        id: "{outra}".into(),
                    });
                })
                .unwrap();
            assert_eq!(place.created(), None);
        }
        let _ = fs::remove_dir_all(folder);
    }

    #[test]
    fn only_ubuntu_addresses_with_a_checksum_are_accepted() {
        let list = |url: &str, sha: &str| {
            serde_json::json!({"ModernDistributions": {"Ubuntu": [
                {"Name": "Ubuntu"},
                {"Name": "Ubuntu-24.04", "Amd64Url": {"Url": url, "Sha256": sha}}
            ]}})
            .to_string()
        };
        let sha = "a".repeat(64);
        assert!(parse_release(&list("https://releases.ubuntu.com/x.wsl", &sha)).is_some());
        assert!(parse_release(&list("https://releases.ubuntu.com/x.wsl", "abc")).is_none());
        assert!(parse_release(&list("https://releases.ubuntu.com.x.test/x", &sha)).is_none());
        assert!(parse_release("<html>").is_none());
    }

    #[test]
    fn little_space_stops_before_downloading() {
        let folder = std::env::temp_dir();
        assert!(require_space(&folder, 0).is_ok());
        let error = require_space(&folder, 100_000 * GIB).unwrap_err();
        assert_eq!(error.code, ErrorCode::Storage);
    }

    #[test]
    fn a_missing_connection_takes_no_room() {
        let connection = StepView {
            download_bytes: 0,
            ..StepView::new(Step::Sandbox, false)
        };
        assert_eq!(connection.disk_bytes(), 0);
        assert!(StepView::new(Step::Sandbox, false).disk_bytes() > 0);
        // Installing again looks ready, but still downloads.
        assert!(StepView::new(Step::Strix, true).disk_bytes() > 0);
    }

    #[tokio::test]
    async fn the_docker_license_is_never_accepted_for_the_person() {
        let folder = std::env::temp_dir().join(format!("strix-setup-lic-{}", std::process::id()));
        let installer = Installer::default();
        installer
            .start(place(&folder), false, Some(Step::Docker))
            .unwrap();
        while installer.is_running() {
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        let error = installer.current().unwrap().error.unwrap();
        assert_eq!(error.code, ErrorCode::NotAuthorized);
        assert!(!folder.exists());
    }

    /// Creates, uses and deletes its own distribution. Run with
    /// `cargo test -p fresta-services real_ubuntu -- --ignored --nocapture`.
    #[tokio::test]
    #[ignore = "downloads 550 MB and creates a WSL distribution"]
    async fn real_ubuntu_and_strix() {
        const NAME: &str = "fresta-teste";
        assert!(installed::distribution_id(NAME).is_none());
        let folder = PathBuf::from(std::env::var_os("STRIX_TEST_FOLDER").unwrap());
        let client = fetch::client().unwrap();
        let release = ubuntu_release(&client).await.unwrap();
        let ubuntu = Source {
            url: &release.url,
            file: "ubuntu-24.04.wsl",
            bytes: release.bytes,
            sha256: &release.sha256,
        };
        let strix = source(&components::STRIX);
        let (ubuntu, strix) = tokio::join!(
            fetch::fetch(&client, &ubuntu, &folder, |_| ()),
            fetch::fetch(&client, &strix, &folder, |_| ())
        );
        let ((ubuntu, _a), (strix, _b)) = (ubuntu.unwrap(), strix.unwrap());
        println!("downloaded");
        let result = async {
            create_distribution(NAME, &ubuntu, Some(&folder.join("wsl"))).await?;
            println!("created");
            install_strix(NAME, &strix).await?;
            install_strix(NAME, &strix).await?;
            Ok::<_, AppError>(wsl::inspect(NAME).await)
        }
        .await;
        let who = wsl::run(NAME, "/usr/bin/id", &[], LINUX_LIMIT).await;
        let version = wsl::run(
            NAME,
            "/usr/bin/env",
            &[
                "STRIX_TELEMETRY=0",
                "/home/strix/.strix/bin/strix",
                "--version",
            ],
            LINUX_LIMIT,
        )
        .await;
        let left = wsl::run(
            NAME,
            "/bin/ls",
            &["-A", "/home/strix/.strix/bin"],
            LINUX_LIMIT,
        )
        .await;
        unregister(NAME).await.unwrap();
        println!("{result:?}\n{who:?}\n{version:?}\n{left:?}");
        assert!(result.unwrap().unwrap().strix.is_some());
        assert!(version.unwrap().stdout.contains("1.8.1"));
        assert!(installed::distribution_id(NAME).is_none());
    }

    /// The whole assistant, as the button runs it, on a computer that can be
    /// thrown away. `STRIX_TEST_HELPER` is an installed `fresta-admin.exe`.
    #[tokio::test]
    #[ignore = "installs WSL, Ubuntu, Docker Desktop, Ollama and Strix on this computer"]
    async fn whole_assistant_on_a_disposable_windows() {
        assert_eq!(
            std::env::var("STRIX_TEST_DISPOSABLE").as_deref(),
            Ok("yes"),
            "this test changes the whole computer"
        );
        let folder = PathBuf::from(std::env::var_os("STRIX_TEST_FOLDER").unwrap());
        let place = Place {
            helper: PathBuf::from(std::env::var_os("STRIX_TEST_HELPER").unwrap()),
            local_ollama: true,
            ..place(&folder)
        };
        let show = |overview: &Overview| {
            for view in &overview.steps {
                println!("  {:?}: {:?} {:?}", view.step, view.state, view.problem);
            }
        };
        println!("before:");
        show(&place.overview().await);
        let started = std::time::Instant::now();
        // Once until Windows wants a restart, and once after it.
        for round in 1..=2 {
            let installer = Installer::default();
            installer.start(place.clone(), true, None).unwrap();
            let mut last = None;
            while installer.is_running() {
                let now = installer.current().map(|now| (now.step, now.activity));
                if now != last {
                    println!("{:>5}s {now:?}", started.elapsed().as_secs());
                    last = now;
                }
                tokio::time::sleep(Duration::from_millis(500)).await;
            }
            let end = installer.current().unwrap();
            println!(
                "{:>5}s round {round}: {:?} {:?}",
                started.elapsed().as_secs(),
                end.outcome,
                end.error
            );
            println!("state:");
            show(&place.overview().await);
            match end.outcome {
                Outcome::Restart if round == 1 => {
                    // A hosted computer cannot restart, so this part is only assumed.
                    println!("RESTART SKIPPED");
                    place
                        .change(|notes| notes.windows_changed_at = None)
                        .unwrap();
                }
                outcome => {
                    assert_eq!(outcome, Outcome::Finished);
                    break;
                }
            }
        }
        let overview = place.overview().await;
        assert!(
            overview
                .steps
                .iter()
                .all(|view| view.state == StepState::Done)
        );
        let docker = docker::check(Some(components::UBUNTU)).await;
        println!("docker from Ubuntu: {docker:?}");
        assert!(docker.is_ready());
        let strix = wsl::inspect(components::UBUNTU)
            .await
            .unwrap()
            .strix
            .unwrap();
        let version = wsl::run(
            components::UBUNTU,
            "/usr/bin/env",
            &["STRIX_TELEMETRY=0", &strix.path, "--version"],
            LINUX_LIMIT,
        )
        .await
        .unwrap();
        println!("strix: {}", version.stdout.trim());
        assert!(version.stdout.contains("1.8.1"));
    }

    /// Expects the Strix archive that the test above left in the folder.
    #[tokio::test]
    #[ignore = "uses the network"]
    async fn real_download_continues_and_refuses_a_changed_file() {
        let folder = PathBuf::from(std::env::var_os("STRIX_TEST_FOLDER").unwrap());
        let client = fetch::client().unwrap();
        let strix = source(&components::STRIX);
        let whole = fs::read(folder.join(strix.file)).unwrap();
        let part = folder.join(format!("{}.part", strix.file));
        let have = whole.len() - 3_000_000;
        fs::remove_file(folder.join(strix.file)).unwrap();
        fs::write(&part, &whole[..have]).unwrap();
        let mut first = None;
        let (path, checked) = fetch::fetch(&client, &strix, &folder, |done| {
            first.get_or_insert(done);
        })
        .await
        .unwrap();
        assert_eq!(first, Some(have as u64));
        drop(checked);
        fs::remove_file(&path).unwrap();
        let mut changed = whole[..have].to_vec();
        changed[1000] ^= 1;
        fs::write(&part, changed).unwrap();
        let error = fetch::fetch(&client, &strix, &folder, |_| ())
            .await
            .unwrap_err();
        assert_eq!(error.code, ErrorCode::UntrustedFile);
        assert!(!path.exists() && !part.exists());
    }

    /// Downloads and checks the Windows installers without running them.
    #[tokio::test]
    #[ignore = "downloads 3 GB"]
    async fn real_installers_are_the_originals() {
        let folder = PathBuf::from(std::env::var_os("STRIX_TEST_FOLDER").unwrap());
        let client = fetch::client().unwrap();
        for (component, signer) in [
            (&components::WSL, "Microsoft Corporation"),
            (&components::DOCKER, components::DOCKER_SIGNER),
            (&components::OLLAMA, components::OLLAMA_SIGNER),
        ] {
            let (path, _checked) = fetch::fetch(&client, &source(component), &folder, |_| ())
                .await
                .unwrap();
            println!("{} checksum ok", component.file);
            require_signature(&path, signer).await.unwrap();
            println!("{} signed by {signer}", component.file);
        }
    }
}
