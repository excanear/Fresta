//! Lets Strix, inside WSL, reach an Ollama that only listens on this computer.
//!
//! A small Python listener on the distribution's own loopback hands each
//! connection to our Windows relay program, which connects to 127.0.0.1. No
//! port opens on any network, no firewall rule or administrator is needed, and
//! the WSL network address, which changes, is never used.

use std::io;
use std::path::Path;
use std::process::Stdio;
use std::time::Duration;

use fresta_core::check::Check;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::Child;

use crate::wsl;

/// Ends when its standard input closes, so it cannot outlive whoever opened it.
pub(crate) const LISTEN: &str = r#"
import os, socket, subprocess, sys, threading
relay = subprocess.check_output(["wslpath", "-u", sys.argv[1]], text=True).strip()
if not os.path.isfile(relay):
    sys.exit(3)
server = socket.create_server(("127.0.0.1", 0))
print(server.getsockname()[1], flush=True)
def stop_with_parent():
    sys.stdin.buffer.read()
    os._exit(0)
threading.Thread(target=stop_with_parent, daemon=True).start()
while True:
    client, _ = server.accept()
    with client:
        child = subprocess.Popen([relay, sys.argv[2]], stdin=client, stdout=client, stderr=subprocess.DEVNULL)
    threading.Thread(target=child.wait, daemon=True).start()
"#;

const REACH: &str = r#"
import sys, urllib.request
opener = urllib.request.build_opener(urllib.request.ProxyHandler({}))
with opener.open(sys.argv[1] + "/api/version", timeout=20) as reply:
    print("ok" if reply.status == 200 and b"version" in reply.read(4096) else "error")
"#;

pub struct Bridge {
    url: String,
    /// Dropping it closes the listener's input and kills `wsl.exe`.
    _listener: Child,
}

impl Bridge {
    pub async fn open(distribution: &str, relay: &Path, port: u16) -> io::Result<Self> {
        let relay = relay
            .to_str()
            .ok_or_else(|| io::Error::other("the relay path is not valid text"))?;
        let mut command = wsl::command(
            distribution,
            "python3",
            &["-c", LISTEN, relay, &port.to_string()],
        );
        let mut listener = command.stdin(Stdio::piped()).spawn()?;
        let output = listener
            .stdout
            .take()
            .ok_or_else(|| io::Error::other("the listener has no output"))?;
        let mut line = String::new();
        tokio::time::timeout(
            Duration::from_secs(60),
            BufReader::new(output).read_line(&mut line),
        )
        .await??;
        let port: u16 = line
            .trim()
            .parse()
            .map_err(|_| io::Error::other("the listener did not start"))?;
        Ok(Self {
            url: format!("http://127.0.0.1:{port}"),
            _listener: listener,
        })
    }

    /// The Ollama address as seen from inside the distribution.
    pub fn url(&self) -> &str {
        &self.url
    }
}

/// Asks Ollama for its version from inside the distribution.
pub async fn reaches(distribution: &str, url: &str) -> bool {
    wsl::run(
        distribution,
        "python3",
        &["-c", REACH, url],
        Duration::from_secs(40),
    )
    .await
    .is_ok_and(|finished| finished.stdout.trim() == "ok")
}

pub async fn check_this_computer(distribution: &str, relay: &Path, port: u16) -> Check {
    match Bridge::open(distribution, relay, port).await {
        Ok(bridge) if reaches(distribution, bridge.url()).await => {
            Check::ready("O Ubuntu alcança o Ollama deste computador, sem abrir portas na rede.")
        }
        Ok(_) => Check::attention("O Ubuntu não alcançou o Ollama deste computador.")
            .hint("Confirme que o Ollama está aberto e verifique de novo."),
        Err(_) => Check::attention("Não foi possível ligar o Ubuntu ao Ollama deste computador.")
            .hint("O WSL precisa poder abrir programas do Windows (interop) e acessar os discos do Windows."),
    }
}

pub async fn check_other_machine(distribution: &str, url: &str) -> Check {
    if reaches(distribution, url).await {
        Check::ready("O Ubuntu alcança o Ollama da outra máquina.")
    } else {
        Check::attention("Este computador alcança o Ollama da outra máquina, mas o Ubuntu não.")
            .hint("Uma VPN ou um firewall pode estar bloqueando a rede do WSL.")
    }
}
