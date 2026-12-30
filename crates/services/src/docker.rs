//! Docker Desktop: the engine itself, and whether the distribution can use it.

use std::io;
use std::time::{Duration, Instant};

use strix_desktop_core::check::{Action, Check};
use strix_desktop_core::error::{AppError, ErrorCode, Result};
use strix_desktop_platform::{installed, process};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::windows::named_pipe::ClientOptions;

use crate::wsl;

const ENGINE_PIPE: &str = r"\\.\pipe\dockerDesktopLinuxEngine";
const ASK_LIMIT: Duration = Duration::from_secs(5);
const START_LIMIT: Duration = Duration::from_secs(240);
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
            Check::attention("O Docker Desktop não está instalado.")
                .hint("Esta versão ainda não instala o Docker.")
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
    use strix_desktop_core::check::CheckState;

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
