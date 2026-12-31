//! Docker Desktop: the engine itself, and whether the distribution can use it.

use std::collections::HashMap;
use std::io;
use std::time::{Duration, Instant};

use fresta_core::check::{Action, Check};
use fresta_core::error::{AppError, ErrorCode, Result};
use fresta_platform::{installed, process};
use serde::Deserialize;
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::windows::named_pipe::ClientOptions;

use crate::wsl;

const ENGINE_PIPE: &str = r"\\.\pipe\dockerDesktopLinuxEngine";
const ASK_LIMIT: Duration = Duration::from_secs(5);
const START_LIMIT: Duration = Duration::from_secs(240);
/// Docker connects to the distribution some time after its engine answers.
const ACCESS_LIMIT: Duration = Duration::from_secs(120);
/// Unpacking a large layer is silent on slow disks.
const PULL_SILENCE: Duration = Duration::from_secs(15 * 60);
const MAX_REPLY_BYTES: u64 = 256 * 1024;

const PING: &str = r#"
import socket
try:
    s = socket.socket(socket.AF_UNIX)
    s.settimeout(8)
    s.connect("/var/run/docker.sock")
    s.sendall(b"GET /_ping HTTP/1.0\r\nHost: docker\r\n\r\n")
    print("ok" if b" 200 " in s.recv(64) else "error")
except PermissionError:
    print("denied")
except OSError:
    print("missing")
"#;

/// The engine's version, or `None` when it is not answering.
pub async fn engine_version() -> Option<String> {
    tokio::time::timeout(ASK_LIMIT, ask_engine())
        .await
        .ok()?
        .ok()?
}

/// Whether the engine already has this image.
pub async fn has_image(repository: &str, tag: &str) -> bool {
    let ask = async {
        let mut pipe = ClientOptions::new().open(ENGINE_PIPE)?;
        let request =
            format!("GET /images/{repository}:{tag}/json HTTP/1.0\r\nHost: docker\r\n\r\n");
        pipe.write_all(request.as_bytes()).await?;
        let mut head = [0; 12];
        pipe.read_exact(&mut head).await?;
        io::Result::Ok(head.ends_with(b"200"))
    };
    matches!(tokio::time::timeout(ASK_LIMIT, ask).await, Ok(Ok(true)))
}

/// Downloads an image, reporting (done, total) bytes. The engine keeps the
/// finished layers when the download is interrupted.
pub async fn pull_image(
    repository: &str,
    tag: &str,
    mut report: impl FnMut(u64, u64),
) -> Result<()> {
    let failed = || {
        AppError::new(
            ErrorCode::DownloadFailed,
            "O Docker não terminou de baixar o ambiente isolado.",
        )
        .hint("Confira a internet e tente de novo. As partes prontas são aproveitadas.")
    };
    let mut pipe = ClientOptions::new()
        .open(ENGINE_PIPE)
        .map_err(|_| failed())?;
    let request = format!(
        "POST /images/create?fromImage={repository}&tag={tag} HTTP/1.0\r\nHost: docker\r\nContent-Length: 0\r\n\r\n"
    );
    pipe.write_all(request.as_bytes())
        .await
        .map_err(|_| failed())?;
    let mut lines = BufReader::new(pipe).lines();
    let mut layers: HashMap<String, (u64, u64)> = HashMap::new();
    loop {
        let line = tokio::time::timeout(PULL_SILENCE, lines.next_line())
            .await
            .map_err(|_| failed())?;
        // The pipe reports its end as an error on some versions.
        let Ok(Some(line)) = line else { break };
        // Headers and blank lines are not events.
        let Ok(event) = serde_json::from_str::<PullEvent>(&line) else {
            continue;
        };
        if event.error.is_some() {
            return Err(failed());
        }
        if event.status == "Downloading" && event.progress.total > 0 {
            layers.insert(event.id, (event.progress.current, event.progress.total));
        } else if event.status == "Download complete"
            && let Some(layer) = layers.get_mut(&event.id)
        {
            layer.0 = layer.1;
        }
        let sum = |pick: fn(&(u64, u64)) -> u64| layers.values().map(pick).sum();
        report(sum(|layer| layer.0), sum(|layer| layer.1));
    }
    // The engine's own answer decides, not the end of the stream.
    if has_image(repository, tag).await {
        Ok(())
    } else {
        Err(failed())
    }
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct PullEvent {
    status: String,
    id: String,
    error: Option<String>,
    #[serde(rename = "progressDetail")]
    progress: PullProgress,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct PullProgress {
    current: u64,
    total: u64,
}

async fn ask_engine() -> io::Result<Option<String>> {
    let mut pipe = ClientOptions::new().open(ENGINE_PIPE)?;
    pipe.write_all(b"GET /version HTTP/1.0\r\nHost: docker\r\n\r\n")
        .await?;
    let mut reply = Vec::new();
    pipe.take(MAX_REPLY_BYTES).read_to_end(&mut reply).await?;
    Ok(parse_version(&reply))
}

fn parse_version(reply: &[u8]) -> Option<String> {
    let text = std::str::from_utf8(reply).ok()?;
    let (head, body) = text.split_once("\r\n\r\n")?;
    if head.split(' ').nth(1) != Some("200") {
        return None;
    }
    let body: serde_json::Value = serde_json::from_str(body).ok()?;
    Some(body.get("Version")?.as_str()?.to_owned())
}

pub async fn check(distribution: Option<&str>) -> Check {
    let Some(version) = engine_version().await else {
        return if installed::docker_cli().is_some() {
            Check::attention("O Docker Desktop está parado.").action(Action::StartDocker)
        } else {
            Check::attention("O Docker Desktop não está instalado.").action(Action::Install)
        };
    };
    let Some(distribution) = distribution else {
        return Check::blocked("O Docker está ligado. Falta o Ubuntu para usá-lo.");
    };
    let answer = wsl::run(
        distribution,
        "python3",
        &["-c", PING],
        Duration::from_secs(60),
    )
    .await
    .map(|finished| finished.stdout);
    access(
        &version,
        distribution,
        answer.as_deref().unwrap_or("").trim(),
    )
}

/// Like `check`, but gives Docker time to connect to the distribution.
pub async fn wait_for_access(distribution: Option<&str>) -> Check {
    let deadline = Instant::now() + ACCESS_LIMIT;
    loop {
        let found = check(distribution).await;
        if found.is_ready() || distribution.is_none() || Instant::now() >= deadline {
            return found;
        }
        tokio::time::sleep(Duration::from_secs(2)).await;
    }
}

fn access(version: &str, distribution: &str, answer: &str) -> Check {
    match answer {
        "ok" => Check::ready(format!("Docker {version}, acessível em {distribution}.")),
        "denied" => Check::attention(format!(
            "O usuário do {distribution} não tem permissão para usar o Docker."
        ))
        .hint("Inclua o usuário no grupo docker e reinicie a distribuição."),
        _ => Check::attention(format!(
            "O Docker está ligado, mas {distribution} não o alcança."
        ))
        .hint(format!(
            "No Docker Desktop, abra Settings, Resources, WSL integration e ative {distribution}."
        )),
    }
}

/// Starts Docker Desktop unless the engine already answers, and waits for it.
pub async fn start() -> Result<()> {
    if engine_version().await.is_some() {
        return Ok(());
    }
    let cli = installed::docker_cli().ok_or_else(|| {
        AppError::new(
            ErrorCode::NotInstalled,
            "O Docker Desktop não está instalado.",
        )
    })?;
    let failed = || {
        AppError::new(ErrorCode::StartFailed, "O Docker Desktop não iniciou.")
            .hint("Abra o Docker Desktop pelo Menu Iniciar e veja se ele pede alguma ação.")
    };
    let deadline = Instant::now() + START_LIMIT;
    let mut command = process::hidden(&cli);
    command.args(["desktop", "start", "--detach"]);
    match process::run(command, Duration::from_secs(60)).await {
        Ok(finished) if finished.success => {}
        _ => return Err(failed()),
    }
    while Instant::now() < deadline {
        if engine_version().await.is_some() {
            return Ok(());
        }
        tokio::time::sleep(Duration::from_secs(2)).await;
    }
    Err(failed())
}

#[cfg(test)]
mod tests {
    use super::*;
    use fresta_core::check::CheckState;

    #[test]
    fn only_a_successful_reply_counts_as_running() {
        let ok = b"HTTP/1.0 200 OK\r\nServer: x\r\n\r\n{\"Version\":\"29.10.1\"}";
        assert_eq!(parse_version(ok).as_deref(), Some("29.10.1"));
        for reply in [
            &b"HTTP/1.0 503 Starting\r\n\r\n{\"Version\":\"29\"}"[..],
            b"HTTP/1.0 200 OK\r\n\r\n<html>",
            b"",
        ] {
            assert_eq!(parse_version(reply), None);
        }
    }

    #[test]
    fn a_running_engine_is_not_enough() {
        assert_eq!(access("29", "Ubuntu", "ok").state, CheckState::Ready);
        for answer in ["missing", "denied", "error", ""] {
            assert_eq!(access("29", "Ubuntu", answer).state, CheckState::Attention);
        }
    }
}
