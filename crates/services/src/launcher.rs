//! Opens the Strix CLI in its own terminal window, already configured.
//!
//! The Fresta application does not run the evaluation: it prepares everything
//! and hands over to Strix's own interface. Every value, including the API
//! key, travels in the environment, never on a command line, and WSL forwards
//! only the names listed in `WSLENV`.

use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::path::PathBuf;

use fresta_core::error::{AppError, ErrorCode, Result};
use fresta_core::external::HostedModel;
use fresta_core::model::Assessment;
use fresta_core::request::{Mode, Request, TargetKind};
use fresta_platform::computer::available_memory;
use fresta_platform::process::{self, system_program};
use serde_json::json;

use crate::bridge;
use crate::ollama::Ollama;

/// Everything Strix needs, checked at the moment it opens.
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
    },
}

/// Ubuntu, Docker and Strix's sandbox still have to grow after the start. With
/// 2 GB, a computer with 16 GB was left with 0.2 GB (measured on 2026-12-31).
const MEMORY_TO_START: u64 = 4 << 30;
/// Recent messages Strix keeps word for word when it summarizes older ones.
const KEEP_TOKENS: u64 = 2_000;
/// Hosted models take far more, but every request pays for all of it again.
const HOSTED_CONTEXT: u64 = 200_000;

/// Runs in the new terminal, with the bridge's listener as its only argument.
/// It reads the environment, connects to this computer's Ollama when asked,
/// copies a folder so the original stays untouched, and runs Strix. No value of
/// the person's is ever written here, so quoting cannot turn into a command.
///
/// Strix saves the environment it receives, key and address included, so it
/// gets a home of its own and that file is erased while it runs and after.
/// The bridge belongs to this shell: it lives as long as the window, even if
/// the application closes. The window waits for Enter, so errors stay readable.
const SCRIPT: &str = r#"
set -e
umask 077
listen="$1"
base="$HOME/.local/share/fresta"
export HOME="$base/home"
sweeper=
forget() { rm -f "$HOME/.strix/cli-config.json"; }
leave() {
  if [ -n "$sweeper" ]; then kill "$sweeper" 2>/dev/null || true; fi
  forget
  echo
  echo "O Strix terminou. Os resultados ficam em:"
  wslpath -w "$base/runs" || true
  echo "Pressione Enter para fechar."
  read -r REPLY
}
trap leave EXIT
mkdir -p "$HOME" "$base/runs"
cd "$base/runs"
forget
while kill -0 $$ 2>/dev/null; do sleep 1; forget; done &
sweeper=$!
if [ -n "$FRESTA_PORT" ]; then
  coproc LINK { exec python3 -c "$listen" "$FRESTA_RELAY" "$FRESTA_PORT"; }
  if ! read -r port <&"${LINK[0]}"; then
    echo "O Ubuntu nao conseguiu se ligar ao Ollama deste computador."
    exit 1
  fi
  export LLM_API_BASE="http://127.0.0.1:$port"
fi
t="$FRESTA_TARGET"
if [ "$FRESTA_KIND" = folder ]; then
  source="$(wslpath -u "$FRESTA_TARGET")"
  size="$(du -sb "$source" 2>/dev/null | cut -f1)"
  if [ "${size:-0}" -gt 2147483648 ]; then
    echo "A pasta tem mais de 2 GB. Escolha so o codigo do projeto."
    exit 1
  fi
  echo "Copiando a pasta. O Strix vai trabalhar na copia."
  copy="$base/sources/$(date +%Y%m%d-%H%M%S)-$$"
  mkdir -p "$copy"
  cp -rP -- "$source" "$copy/"
  chmod -R a+rX,u+w "$copy"
  t="$copy/$(basename "$source")"
fi
set -- --target "$t" --scan-mode "$FRESTA_MODE"
if [ -n "$FRESTA_INSTRUCTION" ]; then set -- "$@" --instruction "$FRESTA_INSTRUCTION"; fi
if [ -n "$FRESTA_BUDGET" ]; then set -- "$@" --max-budget "$FRESTA_BUDGET"; fi
"$FRESTA_STRIX" "$@"
"#;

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

/// The key only ever travels in the environment, never on a command line.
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

fn mode(mode: Mode) -> &'static str {
    match mode {
        Mode::Quick => "quick",
        Mode::Standard => "standard",
        Mode::Deep => "deep",
    }
}

/// The scope is an order to the AI, not a network block. The person's own notes
/// come last.
fn instruction(request: &Request) -> String {
    let scope = match request.kind {
        TargetKind::Web => format!(
            "Authorized scope: only {}. Do not test, scan or contact any other host.",
            request.target
        ),
        TargetKind::Folder => "Authorized scope: only the source code provided. Do not test, scan or contact third-party hosts.".into(),
    };
    let language = "Write every finding and the final report in Brazilian Portuguese. Keep code, payloads and evidence unchanged.";
    let text = format!("{scope} {language}\n\n{}", request.notes);
    text.trim_end().to_owned()
}

/// The whole plan: what to run and the environment it carries. Pure, so a test
/// can check it without opening a window.
fn plan<'a>(
    distribution: &'a str,
    strix: &str,
    request: &Request,
    ai: BTreeMap<&'static str, String>,
    budget: Option<u32>,
    link: Option<(&str, u16)>,
) -> (Vec<&'a str>, BTreeMap<&'static str, String>) {
    let mut vars = ai;
    let (relay, port) = link
        .map(|(relay, port)| (relay.to_owned(), port.to_string()))
        .unwrap_or_default();
    vars.extend([
        ("FRESTA_STRIX", strix.into()),
        ("FRESTA_TARGET", request.target.clone()),
        (
            "FRESTA_KIND",
            match request.kind {
                TargetKind::Folder => "folder",
                TargetKind::Web => "web",
            }
            .into(),
        ),
        ("FRESTA_MODE", mode(request.mode).into()),
        ("FRESTA_INSTRUCTION", instruction(request)),
        (
            "FRESTA_BUDGET",
            budget
                .map(|dollars| dollars.to_string())
                .unwrap_or_default(),
        ),
        ("FRESTA_RELAY", relay),
        ("FRESTA_PORT", port),
        ("DOCKER_HOST", "unix:///var/run/docker.sock".into()),
    ]);
    let shared = vars.keys().copied().collect::<Vec<_>>().join(":");
    vars.insert("WSLENV", shared);
    // Not `--`: that goes through one more shell, which would expand the script
    // and run any command hidden in the person's values.
    let arguments = vec![
        "--distribution",
        distribution,
        "--exec",
        "bash",
        "-lc",
        SCRIPT,
        "fresta",
        bridge::LISTEN,
    ];
    (arguments, vars)
}

/// Opens Strix in a new terminal window, configured and ready. A local model is
/// loaded first, which can take minutes, so a refusal shows up in the
/// application and not halfway through the analysis.
pub async fn open(setup: Setup, request: &Request) -> Result<()> {
    let failed = || {
        AppError::new(ErrorCode::StartFailed, "Não foi possível abrir o Strix.")
            .hint("Tente de novo. Se persistir, reinicie o computador.")
    };
    let mut relay_path = None;
    let (ai, budget) = match setup.ai {
        Ai::Own {
            relay,
            ollama,
            local_port,
            model,
        } => {
            let context = ollama.load(&model).await?;
            let name = &model.model.name;
            // Without room for Ubuntu and Docker, Windows stops answering.
            if local_port.is_some()
                && let Some(free) = available_memory().filter(|free| *free < MEMORY_TO_START)
            {
                ollama.unload(name).await;
                return Err(little_memory(free));
            }
            let mut ai = environment(name, &ollama.portable_url(), context);
            if let Some(port) = local_port {
                // The window finds out the bridge's address by itself.
                ai.remove("LLM_API_BASE");
                relay_path = Some((relay.to_str().ok_or_else(failed)?.to_owned(), port));
            }
            (ai, None)
        }
        Ai::OpenRouter { key, model } => (
            hosted_environment(&model, &key),
            request.budget_usd.filter(|_| !model.free),
        ),
    };
    let link = relay_path
        .as_ref()
        .map(|(relay, port)| (relay.as_str(), *port));
    let (arguments, vars) = plan(&setup.distribution, &setup.strix, request, ai, budget, link);
    let mut all = vec![("WSL_UTF8", OsStr::new("1"))];
    all.extend(
        vars.iter()
            .map(|(name, value)| (*name, OsStr::new(value.as_str()))),
    );
    process::open_console(&system_program("wsl.exe"), &arguments, &all).map_err(|_| failed())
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

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    fn model(id: &str, free: bool) -> HostedModel {
        HostedModel::new(
            id,
            "",
            1_048_576,
            true,
            if free { (0.0, 0.0) } else { (0.1, 1.0) },
        )
        .unwrap()
    }

    fn request() -> Request {
        Request {
            kind: TargetKind::Folder,
            target: r"C:\Projetos\loja".into(),
            mode: Mode::Quick,
            notes: String::new(),
            authorized: true,
            budget_usd: Some(2),
        }
    }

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
    fn strix_is_told_to_stay_on_the_target() {
        let mut asked = request();
        assert!(instruction(&asked).contains("only the source code provided"));
        asked.kind = TargetKind::Web;
        asked.target = "https://exemplo.com/".into();
        asked.notes = "Foque no login.".into();
        let text = instruction(&asked);
        assert!(text.starts_with("Authorized scope: only https://exemplo.com/."));
        assert!(text.ends_with("\n\nFoque no login."));
    }

    #[test]
    fn says_how_much_memory_is_left() {
        assert!(little_memory(966_367_641).message.contains("0,9 GB"));
    }

    #[test]
    fn no_value_reaches_the_command_line() {
        let ai = hosted_environment(&model("z-ai/glm-5.3", false), "sk-or-x");
        let (arguments, vars) = plan("Ubuntu-24.04", "/s/strix", &request(), ai, Some(2), None);
        assert_eq!(arguments[..3], ["--distribution", "Ubuntu-24.04", "--exec"]);
        let joined = arguments.join(" ");
        assert!(!joined.contains("loja") && !joined.contains("sk-or-x"));
        assert_eq!(vars["LLM_API_KEY"], "sk-or-x");
        assert_eq!(vars["FRESTA_TARGET"], r"C:\Projetos\loja");
        assert_eq!(vars["FRESTA_KIND"], "folder");
        assert_eq!(vars["FRESTA_BUDGET"], "2");
        assert_eq!(vars["FRESTA_PORT"], "");
    }

    #[test]
    fn wsl_forwards_every_variable() {
        let ai = environment("grande", "http://192.168.0.20:11434", 98_304);
        let (_, vars) = plan("Ubuntu-24.04", "/s/strix", &request(), ai, None, None);
        let shared: Vec<_> = vars["WSLENV"].split(':').collect();
        for name in vars.keys().filter(|name| **name != "WSLENV") {
            assert!(shared.contains(name), "{name} missing from WSLENV");
        }
        assert_eq!(vars["LLM_API_BASE"], "http://192.168.0.20:11434");
        assert!(!vars.contains_key("LLM_API_KEY"));
    }

    #[test]
    fn this_computers_ollama_goes_through_the_bridge() {
        let ai = environment("grande", "", 98_304);
        let relay = Some((r"C:\Fresta\fresta-relay.exe", 11434));
        let (arguments, vars) = plan("Ubuntu-24.04", "/s/strix", &request(), ai, None, relay);
        assert_eq!(vars["FRESTA_PORT"], "11434");
        assert_eq!(vars["FRESTA_RELAY"], r"C:\Fresta\fresta-relay.exe");
        assert_eq!(arguments.last(), Some(&bridge::LISTEN));
    }
}
