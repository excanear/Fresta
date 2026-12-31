//! Starts, follows, stops and lists evaluations.
//!
//! A supervisor inside the distribution owns each Strix process. It stops
//! Strix and removes its containers when asked, or when this application
//! disappears and its input closes.

use std::collections::BTreeMap;
use std::io;
use std::path::PathBuf;
use std::process::Stdio;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use fresta_core::error::{AppError, ErrorCode, Result};
use fresta_core::evaluation::{self, Facts, Mode, Request, State, TargetKind};
use fresta_core::external::HostedModel;
use fresta_core::model::Assessment;
use fresta_platform::computer::available_memory;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::{Value, json};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::process::Child;
use tokio::sync::{oneshot, watch};

use crate::bridge::Bridge;
use crate::ollama::Ollama;
use crate::wsl;

const SCRIPT: &str = include_str!("evaluations.py");
const READ_LIMIT: Duration = Duration::from_secs(60);
/// Ubuntu, Docker and Strix's sandbox still have to grow after the start.
const MEMORY_TO_START: u64 = 2 << 30;
const MEMORY_TO_CONTINUE: u64 = 600 << 20;
const MEMORY_INTERVAL: Duration = Duration::from_secs(5);
const AI_INTERVAL: Duration = Duration::from_secs(10);
/// Recent messages Strix keeps word for word when it summarizes older ones.
const KEEP_TOKENS: u64 = 2_000;
/// Hosted models take far more, but every request pays for all of it again.
const HOSTED_CONTEXT: u64 = 200_000;

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub(crate) struct Raw {
    about: Option<About>,
    supervised: bool,
    strix_status: String,
    ended: bool,
    stopped: bool,
    ended_at: Option<String>,
    has_snapshot: bool,
    #[serde(flatten)]
    progress: Progress,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct About {
    pub id: String,
    pub kind: TargetKind,
    pub target: String,
    pub mode: Mode,
    pub notes: String,
    pub model: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Progress {
    findings: Vec<Finding>,
    requests: u64,
    tokens: u64,
    agents: Vec<Agent>,
    activity: Vec<Step>,
    technical: String,
    /// Stopped by the application to keep the computer usable.
    out_of_memory: bool,
    /// Ended by itself at the spending limit.
    out_of_budget: bool,
    #[serde(default)]
    out_of_requests: bool,
    /// US dollars.
    cost: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Finding {
    id: String,
    title: String,
    severity: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Agent {
    name: String,
    status: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Step {
    id: i64,
    agent: String,
    when: String,
    tool: String,
    text: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Evaluation {
    #[serde(flatten)]
    pub about: About,
    pub state: State,
    pub can_resume: bool,
    pub ended_at: Option<String>,
    #[serde(flatten)]
    pub progress: Progress,
}

impl Raw {
    /// `None` for a directory this version cannot understand.
    pub(crate) fn read(self) -> Option<Evaluation> {
        let facts = Facts {
            supervised: self.supervised,
            strix_status: &self.strix_status,
            ended: self.ended,
            stopped: self.stopped,
            has_snapshot: self.has_snapshot,
        };
        let state = evaluation::state(&facts);
        Some(Evaluation {
            state,
            can_resume: evaluation::can_resume(&facts),
            ended_at: self.ended_at.filter(|_| state != State::Running),
            about: self.about?,
            progress: self.progress,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Phase {
    LoadingModel,
    Connecting,
    Copying,
    Running,
    Stopping,
}

/// The evaluation in progress, as last reported.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Live {
    pub id: String,
    pub phase: Phase,
    /// Strix keeps retrying for minutes when Ollama goes away, and says nothing.
    pub ai_responding: bool,
    pub evaluation: Option<Evaluation>,
}

pub enum Work {
    New(Request),
    Resume(String),
}

pub struct Setup {
    pub distribution: String,
    pub strix: String,
    pub ai: Ai,
}

pub enum Ai {
    Own {
        relay: PathBuf,
        ollama: Ollama,
        /// Set when Ollama is on this computer and needs the private bridge.
        local_port: Option<u16>,
        model: Box<Assessment>,
    },
    OpenRouter {
        key: String,
        model: HostedModel,
        budget_usd: u32,
    },
}

struct Slot {
    live: Live,
    stop: watch::Sender<bool>,
}

/// At most one evaluation runs at a time.
#[derive(Clone, Default)]
pub struct Runner(Arc<Mutex<Option<Slot>>>);

/// Frees the slot however the work ends.
struct Reservation(Runner);

impl Drop for Reservation {
    fn drop(&mut self) {
        *self.0.slot() = None;
    }
}

impl Runner {
    fn slot(&self) -> MutexGuard<'_, Option<Slot>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn current(&self) -> Option<Live> {
        self.slot().as_ref().map(|slot| slot.live.clone())
    }

    /// Asks for a clean stop. Does nothing when nothing is running.
    pub fn stop(&self) {
        if let Some(slot) = self.slot().as_mut() {
            slot.live.phase = Phase::Stopping;
            slot.stop.send_replace(true);
        }
    }

    fn update(&self, phase: Phase, evaluation: Option<Evaluation>) {
        if let Some(slot) = self.slot().as_mut() {
            // A late report must not hide that the person asked to stop.
            if slot.live.phase != Phase::Stopping {
                slot.live.phase = phase;
            }
            if evaluation.is_some() {
                slot.live.evaluation = evaluation;
            }
        }
    }

    /// Never ends. One slow answer is not enough to raise the alarm.
    async fn watch_ai(&self, own: Option<&Own>) {
        let Some(Own { ollama, .. }) = own else {
            // OpenRouter may be asked only by Strix, which has the key.
            return std::future::pending().await;
        };
        let mut failures = 0;
        loop {
            tokio::time::sleep(AI_INTERVAL).await;
            failures = if ollama.responds().await {
                0
            } else {
                failures + 1
            };
            if let Some(slot) = self.slot().as_mut() {
                slot.live.ai_responding = failures < 2;
            }
        }
    }

    fn reserve(&self, id: &str) -> Result<(Reservation, watch::Receiver<bool>)> {
        let mut slot = self.slot();
        if slot.is_some() {
            return Err(busy());
        }
        let (stop, stopped) = watch::channel(false);
        *slot = Some(Slot {
            live: Live {
                id: id.into(),
                phase: Phase::LoadingModel,
                ai_responding: true,
                evaluation: None,
            },
            stop,
        });
        Ok((Reservation(self.clone()), stopped))
    }

    /// Returns the identifier once the supervisor accepts the work. The rest
    /// happens in the background and shows up in `current`.
    pub async fn start<F>(&self, work: Work, prepare: F) -> Result<String>
    where
        F: Future<Output = Result<Setup>> + Send + 'static,
    {
        let id = match &work {
            Work::New(_) => new_id(),
            Work::Resume(id) => {
                evaluation::check_id(id)?;
                id.clone()
            }
        };
        let (reservation, stopped) = self.reserve(&id)?;
        let (started, answer) = oneshot::channel();
        let runner = self.clone();
        let task_id = id.clone();
        tokio::spawn(async move {
            let result = runner
                .launch(&task_id, work, prepare, stopped.clone())
                .await;
            match result {
                Ok(session) => {
                    let _ = started.send(Ok(()));
                    runner.follow(session, stopped).await;
                    drop(reservation);
                }
                Err(error) => {
                    // The slot must be free before the person can try again.
                    drop(reservation);
                    let _ = started.send(Err(error));
                }
            }
        });
        answer.await.unwrap_or_else(|_| Err(failed()))?;
        Ok(id)
    }

    async fn launch(
        &self,
        id: &str,
        work: Work,
        prepare: impl Future<Output = Result<Setup>>,
        mut stopped: watch::Receiver<bool>,
    ) -> Result<Session> {
        let ready = async {
            let setup = prepare.await?;
            let (relay, ollama, local_port, model) = match setup.ai {
                Ai::Own {
                    relay,
                    ollama,
                    local_port,
                    model,
                } => (relay, ollama, local_port, model),
                Ai::OpenRouter {
                    key,
                    model,
                    budget_usd,
                } => {
                    self.update(Phase::Connecting, None);
                    let name = format!("openrouter/{}", model.id);
                    let environment = hosted_environment(&model, &key);
                    let mut job = job(id, &work, &setup.strix, &name, environment);
                    // Nothing to limit in a free model, and Strix could estimate a price for it.
                    if !model.free {
                        job["budget"] = budget_usd.into();
                    }
                    let supervisor = Supervisor::spawn(&setup.distribution, &job)
                        .await
                        .map_err(|_| failed())?;
                    return Ok(Session {
                        supervisor,
                        own: None,
                    });
                }
            };
            let context = ollama.load(&model).await?;
            let local = local_port.is_some();
            let model = model.model.name;
            // Measured with the model already open. Without room for Ubuntu and
            // Docker, Windows stops answering instead of failing.
            if local && let Some(free) = available_memory().filter(|free| *free < MEMORY_TO_START) {
                ollama.unload(&model).await;
                return Err(little_memory(free));
            }
            self.update(Phase::Connecting, None);
            let (url, bridge) = match local_port {
                Some(port) => {
                    let bridge = Bridge::open(&setup.distribution, &relay, port)
                        .await
                        .map_err(|_| no_path())?;
                    (bridge.url().to_owned(), Some(bridge))
                }
                None => (ollama.portable_url(), None),
            };
            let environment = environment(&model, &url, context);
            let job = job(id, &work, &setup.strix, &model, environment);
            let supervisor = Supervisor::spawn(&setup.distribution, &job)
                .await
                .map_err(|_| failed())?;
            Ok(Session {
                supervisor,
                own: Some(Own {
                    ollama,
                    model,
                    local,
                    _bridge: bridge,
                }),
            })
        };
        tokio::select! {
            result = ready => result,
            () = stop_asked(&mut stopped) => Err(AppError::new(
                ErrorCode::Cancelled,
                "A avaliação foi cancelada antes de começar.",
            )),
        }
    }

    async fn follow(&self, session: Session, mut stopped: watch::Receiver<bool>) {
        let Session {
            mut supervisor,
            own,
        } = session;
        let local = own.as_ref().is_some_and(|own| own.local);
        let mut asked = false;
        let watch_ai = self.watch_ai(own.as_ref());
        tokio::pin!(watch_ai);
        let exhausted = memory_exhausted(available_memory);
        tokio::pin!(exhausted);
        loop {
            tokio::select! {
                () = &mut watch_ai => {}
                line = supervisor.lines.next_line() => match line {
                    Ok(Some(line)) => {
                        if let Ok(Report { phase: Some(phase), evaluation }) = serde_json::from_str(&line) {
                            self.update(phase, evaluation.and_then(Raw::read));
                        }
                    }
                    _ => break,
                },
                () = stop_asked(&mut stopped), if !asked => {
                    asked = true;
                    supervisor.ask_to_stop("stop").await;
                }
                () = &mut exhausted, if local && !asked => {
                    asked = true;
                    self.update(Phase::Stopping, None);
                    supervisor.ask_to_stop("memory").await;
                    // Strix needs memory too, to save its progress.
                    if let Some(own) = &own {
                        own.ollama.unload(&own.model).await;
                    }
                }
            }
        }
        let _ = supervisor.child.wait().await;
    }
}

/// Everything that must live exactly as long as the evaluation.
struct Session {
    supervisor: Supervisor,
    /// `None` with external AI.
    own: Option<Own>,
}

/// AI on a machine of the person.
struct Own {
    ollama: Ollama,
    model: String,
    /// The model uses this computer's memory.
    local: bool,
    _bridge: Option<Bridge>,
}

/// Ends when memory stays nearly gone. A short dip is normal.
async fn memory_exhausted(free: impl Fn() -> Option<u64>) {
    let mut short = 0;
    while short < 3 {
        tokio::time::sleep(MEMORY_INTERVAL).await;
        short = match free() {
            Some(bytes) if bytes < MEMORY_TO_CONTINUE => short + 1,
            _ => 0,
        };
    }
}

fn little_memory(free: u64) -> AppError {
    AppError::new(
        ErrorCode::ModelLoadFailed,
        format!(
            "Com o modelo aberto sobra só {} GB de memória, e o computador travaria.",
            format!("{:.1}", free as f64 / (1u64 << 30) as f64).replace('.', ",")
        ),
    )
    .hint("Feche outros programas, escolha um modelo menor ou use o Ollama de outra máquina.")
}

async fn stop_asked(stopped: &mut watch::Receiver<bool>) {
    if stopped.wait_for(|stop| *stop).await.is_err() {
        // The slot is gone, so nobody can ask any more.
        std::future::pending::<()>().await;
    }
}

#[derive(Deserialize)]
struct Report {
    phase: Option<Phase>,
    evaluation: Option<Raw>,
}

struct Supervisor {
    child: Child,
    input: tokio::process::ChildStdin,
    lines: tokio::io::Lines<BufReader<tokio::process::ChildStdout>>,
}

impl Supervisor {
    async fn spawn(distribution: &str, job: &Value) -> io::Result<Self> {
        let mut child = wsl::command(distribution, "python3", &["-c", SCRIPT, "run"])
            .stdin(Stdio::piped())
            .spawn()?;
        let missing = || io::Error::other("the supervisor has no pipes");
        let mut input = child.stdin.take().ok_or_else(missing)?;
        let output = child.stdout.take().ok_or_else(missing)?;
        input.write_all(format!("{job}\n").as_bytes()).await?;
        input.flush().await?;
        Ok(Self {
            child,
            input,
            lines: BufReader::new(output).lines(),
        })
    }

    /// The reason is `stop` or `memory`.
    async fn ask_to_stop(&mut self, reason: &str) {
        let _ = self.input.write_all(format!("{reason}\n").as_bytes()).await;
        let _ = self.input.flush().await;
    }
}

fn job(
    id: &str,
    work: &Work,
    strix: &str,
    model: &str,
    environment: BTreeMap<&'static str, String>,
) -> Value {
    let about = match work {
        Work::New(request) => json!({
            "id": id, "kind": request.kind, "target": request.target,
            "mode": request.mode, "notes": request.notes, "model": model,
            "authorized": request.authorized,
        }),
        Work::Resume(_) => Value::Null,
    };
    json!({
        "id": id,
        "resume": matches!(work, Work::Resume(_)),
        "strix": strix,
        "model": model,
        "about": about,
        "environment": environment,
    })
}

/// Verified against Strix 1.8.1; see `docs/decisions/0004-contexto-da-ia.md`.
fn environment(model: &str, url: &str, context: u64) -> BTreeMap<&'static str, String> {
    BTreeMap::from([
        ("STRIX_LLM", format!("ollama/{model}")),
        ("LLM_API_BASE", url.into()),
        // `options` reaches Ollama; `num_ctx` on its own would be ignored.
        // Without `truncate: false` Ollama cuts the prompt and says nothing.
        (
            "LLM_EXTRA_BODY",
            json!({ "options": { "num_ctx": context }, "truncate": false }).to_string(),
        ),
        ("STRIX_CONTEXT_FALLBACK_TOKENS", context.to_string()),
        // Strix undercounts, so every retry after a refusal must summarize.
        (
            "STRIX_CONTEXT_BUFFER_TOKENS",
            (context - KEEP_TOKENS).to_string(),
        ),
        ("STRIX_CONTEXT_KEEP_TOKENS", KEEP_TOKENS.to_string()),
        ("STRIX_TOOL_OUTPUT_MAX_TOKENS", "4000".into()),
        // Local models are slow: minutes may pass before the first word.
        ("LLM_PREFLIGHT_TIMEOUT", "900".into()),
        ("LLM_TIMEOUT", "7200".into()),
        ("LLM_STREAM_FIRST_EVENT_TIMEOUT", "3600".into()),
        ("LLM_STREAM_IDLE_TIMEOUT", "1800".into()),
        ("LLM_STREAM_TOTAL_TIMEOUT", "7200".into()),
        ("STRIX_TELEMETRY", "0".into()),
        ("STRIX_NO_UPDATE_CHECK", "1".into()),
    ])
}

/// The key reaches the supervisor by its input, never on a command line.
fn hosted_environment(model: &HostedModel, key: &str) -> BTreeMap<&'static str, String> {
    BTreeMap::from([
        ("STRIX_LLM", format!("openrouter/{}", model.id)),
        ("LLM_API_KEY", key.into()),
        // Only providers that promise not to keep the data for training.
        // Free models rarely promise it, and the person accepted that apart.
        (
            "LLM_EXTRA_BODY",
            json!({ "provider": { "data_collection": if model.free { "allow" } else { "deny" } } })
                .to_string(),
        ),
        (
            "STRIX_CONTEXT_FALLBACK_TOKENS",
            model.context_tokens.min(HOSTED_CONTEXT).to_string(),
        ),
        // Keeps each agent on one provider, whose cache makes it cheaper.
        ("STRIX_OPENROUTER_STICKY_SESSIONS", "1".into()),
        ("LLM_PREFLIGHT_TIMEOUT", "120".into()),
        ("STRIX_TELEMETRY", "0".into()),
        ("STRIX_NO_UPDATE_CHECK", "1".into()),
    ])
}

#[derive(Deserialize)]
struct Listing {
    evaluations: Vec<Raw>,
}

/// Runs the script in one of its reading modes.
pub(crate) async fn ask<T: DeserializeOwned>(distribution: &str, arguments: &[&str]) -> Result<T> {
    let unreadable = || {
        AppError::new(
            ErrorCode::Storage,
            "Não foi possível ler as avaliações salvas no Ubuntu.",
        )
        .hint("Abra Sistema e confira se o Ubuntu está pronto.")
    };
    let arguments = [&["-c", SCRIPT], arguments].concat();
    let finished = wsl::run(distribution, "python3", &arguments, READ_LIMIT)
        .await
        .map_err(|_| unreadable())?;
    serde_json::from_str(&finished.stdout).map_err(|_| unreadable())
}

async fn read(distribution: &str, arguments: &[&str]) -> Result<Vec<Evaluation>> {
    let listing: Listing = ask(distribution, arguments).await?;
    Ok(listing
        .evaluations
        .into_iter()
        .filter_map(Raw::read)
        .collect())
}

/// Newest first.
pub async fn list(distribution: &str) -> Result<Vec<Evaluation>> {
    read(distribution, &["list"]).await
}

pub async fn show(distribution: &str, id: &str) -> Result<Evaluation> {
    evaluation::check_id(id)?;
    read(distribution, &["show", id])
        .await?
        .pop()
        .ok_or_else(unknown)
}

pub(crate) fn unknown() -> AppError {
    AppError::new(
        ErrorCode::UnknownEvaluation,
        "Esta avaliação não existe mais.",
    )
}

/// Grows with time, so names sort by age.
fn new_id() -> String {
    let nanoseconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    format!("{:016x}", nanoseconds as u64)
}

fn busy() -> AppError {
    AppError::new(ErrorCode::Busy, "Já existe uma avaliação em andamento.")
        .hint("Espere ela terminar ou pare-a antes.")
}

fn failed() -> AppError {
    AppError::new(ErrorCode::EvaluationFailed, "A avaliação não começou.")
        .hint("Abra Sistema, verifique os componentes e tente de novo.")
}

fn no_path() -> AppError {
    AppError::new(ErrorCode::NotReady, "O Ubuntu não alcança o Ollama.")
        .hint("Abra Sistema e verifique os componentes.")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn asks_ollama_for_the_context_and_never_lets_it_cut() {
        let variables = environment("grande:32b", "http://127.0.0.1:1", 98_304);
        let body: Value = serde_json::from_str(&variables["LLM_EXTRA_BODY"]).unwrap();
        assert_eq!(body["options"]["num_ctx"], 98_304);
        assert_eq!(body["truncate"], false);
        assert_eq!(variables["STRIX_CONTEXT_FALLBACK_TOKENS"], "98304");
        assert_eq!(variables["STRIX_TELEMETRY"], "0");
    }

    #[test]
    fn external_ai_gets_the_key_and_refuses_training_on_the_data() {
        let model = |id, price| HostedModel::new(id, "", 1_048_576, true, (price, price)).unwrap();
        let free = hosted_environment(&model("z-ai/glm-5.3:free", 0.0), "sk-or-x");
        assert!(free["LLM_EXTRA_BODY"].contains("allow"));
        let variables = hosted_environment(&model("z-ai/glm-5.3", 1.0), "sk-or-x");
        assert_eq!(variables["STRIX_LLM"], "openrouter/z-ai/glm-5.3");
        let body: Value = serde_json::from_str(&variables["LLM_EXTRA_BODY"]).unwrap();
        assert_eq!(body["provider"]["data_collection"], "deny");
        assert_eq!(variables["LLM_API_KEY"], "sk-or-x");
        assert_eq!(variables["STRIX_CONTEXT_FALLBACK_TOKENS"], "200000");
        assert_eq!(variables["STRIX_TELEMETRY"], "0");
        assert!(!variables.contains_key("LLM_API_BASE"));
    }

    #[test]
    fn ids_are_valid_and_grow() {
        let first = new_id();
        evaluation::check_id(&first).unwrap();
        assert!(new_id() >= first);
    }

    #[test]
    fn reads_what_the_supervisor_prints() {
        let line = json!({"phase": "running", "evaluation": {
            "about": {"id": "0123456789abcdef", "kind": "web", "target": "http://a/", "mode": "quick",
                "notes": "", "model": "m", "createdAt": "2026-12-30T00:00:00+00:00", "authorized": true},
            "supervised": true, "strixStatus": "running", "ended": false, "stopped": false,
            "endedAt": null, "hasSnapshot": true,
            "findings": [{"id": "vuln-0001", "title": "SQL", "severity": "high"}],
            "requests": 3, "tokens": 10, "agents": [], "activity": [], "technical": ""
        }})
        .to_string();
        let report: Report = serde_json::from_str(&line).unwrap();
        let evaluation = report.evaluation.unwrap().read().unwrap();
        assert_eq!(evaluation.state, State::Running);
        assert_eq!(evaluation.progress.findings.len(), 1);
        assert_eq!(Raw::default().read(), None);
    }

    #[tokio::test]
    async fn one_at_a_time_and_the_slot_is_freed_after_a_failure() {
        let runner = Runner::default();
        let id = new_id();
        let (reservation, _stopped) = runner.reserve(&id).unwrap();
        let second = runner.start(Work::Resume(id.clone()), async { Err(failed()) });
        assert_eq!(second.await.unwrap_err().code, ErrorCode::Busy);
        drop(reservation);
        let third = runner.start(Work::Resume(id), async { Err(no_path()) });
        assert_eq!(third.await.unwrap_err().code, ErrorCode::NotReady);
        assert!(runner.current().is_none());
    }

    #[tokio::test]
    async fn stopping_while_preparing_cancels() {
        let runner = Runner::default();
        let waiting = runner.clone();
        let started = tokio::spawn(async move {
            waiting
                .start(Work::Resume(new_id()), std::future::pending())
                .await
        });
        while runner.current().is_none() {
            tokio::task::yield_now().await;
        }
        runner.stop();
        let error = started.await.unwrap().unwrap_err();
        assert_eq!(error.code, ErrorCode::Cancelled);
        assert!(runner.current().is_none());
    }

    #[tokio::test(start_paused = true)]
    async fn only_a_lasting_lack_of_memory_stops_the_evaluation() {
        use std::cell::Cell;
        let run = |samples: &'static [u64]| async move {
            let next = Cell::new(0);
            memory_exhausted(|| {
                let index = next.get();
                next.set(index + 1);
                Some(samples[index] << 20)
            })
            .await;
            next.get()
        };
        assert_eq!(run(&[100, 100, 100]).await, 3);
        assert_eq!(run(&[100, 100, 5000, 100, 100, 100]).await, 6);
        assert!(little_memory(966_367_641).message.contains("0,9 GB"));
    }
}
