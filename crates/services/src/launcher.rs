//! Opens the Strix CLI in its own terminal window, already configured.
//!
//! The Fresta application does not run the evaluation: it prepares everything
//! and hands over to Strix's own interface. Every value, including the API
//! key, travels in the environment, never on a command line, and WSL forwards
//! only the names listed in `WSLENV`.

use std::ffi::OsStr;
use std::io;

use fresta_core::external::HostedModel;
use fresta_platform::process::{self, system_program};
use serde::Deserialize;

/// How thorough the Strix scan is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    Quick,
    Standard,
    Deep,
}

impl Mode {
    fn flag(self) -> &'static str {
        match self {
            Mode::Quick => "quick",
            Mode::Standard => "standard",
            Mode::Deep => "deep",
        }
    }
}

/// What the person wants Strix to test.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Target {
    /// A folder's code (a Windows path) rather than a site.
    pub folder: bool,
    pub target: String,
    pub mode: Mode,
    pub instruction: String,
    /// US dollars; only sent for paid models.
    pub budget_usd: Option<u32>,
}

/// Capped like the supervisor did: some providers refuse a larger window.
const HOSTED_CONTEXT: u64 = 200_000;

/// Runs in the new terminal. It reads the environment, turns a folder's
/// Windows path into a WSL one, and runs Strix. The window waits for Enter at
/// the end, so an error stays readable. No value of the person's is ever
/// written here, so quoting cannot turn into a command.
const SCRIPT: &str = concat!(
    "set -e; trap 'echo; echo \"O Strix terminou. Pressione Enter para fechar.\"; read -r REPLY' EXIT; ",
    "t=\"$FRESTA_TARGET\"; ",
    "if [ \"$FRESTA_KIND\" = folder ]; then t=\"$(wslpath -u \"$FRESTA_TARGET\")\"; fi; ",
    "set -- --target \"$t\" --scan-mode \"$FRESTA_MODE\"; ",
    "if [ -n \"$FRESTA_INSTRUCTION\" ]; then set -- \"$@\" --instruction \"$FRESTA_INSTRUCTION\"; fi; ",
    "if [ -n \"$FRESTA_BUDGET\" ]; then set -- \"$@\" --max-budget \"$FRESTA_BUDGET\"; fi; ",
    "\"$FRESTA_STRIX\" \"$@\""
);

/// The environment the terminal receives. Names only; values are below.
fn variables(
    distribution: &str,
    strix: &str,
    target: &Target,
    model: &HostedModel,
    key: &str,
) -> Vec<(&'static str, String)> {
    let _ = distribution;
    let data_collection = if model.free { "allow" } else { "deny" };
    let fallback = model.context_tokens.min(HOSTED_CONTEXT);
    vec![
        ("FRESTA_STRIX", strix.into()),
        ("FRESTA_TARGET", target.target.clone()),
        (
            "FRESTA_KIND",
            if target.folder { "folder" } else { "web" }.into(),
        ),
        ("FRESTA_MODE", target.mode.flag().into()),
        ("FRESTA_INSTRUCTION", target.instruction.clone()),
        (
            "FRESTA_BUDGET",
            target
                .budget_usd
                .filter(|_| !model.free)
                .map(|dollars| dollars.to_string())
                .unwrap_or_default(),
        ),
        ("STRIX_LLM", format!("openrouter/{}", model.id)),
        ("LLM_API_KEY", key.into()),
        (
            "LLM_EXTRA_BODY",
            format!("{{\"provider\":{{\"data_collection\":\"{data_collection}\"}}}}"),
        ),
        ("STRIX_CONTEXT_FALLBACK_TOKENS", fallback.to_string()),
        ("STRIX_OPENROUTER_STICKY_SESSIONS", "1".into()),
        ("LLM_PREFLIGHT_TIMEOUT", "120".into()),
        ("STRIX_TELEMETRY", "0".into()),
        ("STRIX_NO_UPDATE_CHECK", "1".into()),
        ("DOCKER_HOST", "unix:///var/run/docker.sock".into()),
    ]
}

/// The whole plan: what to run and the environment it carries. Pure, so a test
/// can check it without opening a window.
fn plan<'a>(
    distribution: &'a str,
    strix: &str,
    target: &Target,
    model: &HostedModel,
    key: &str,
) -> (Vec<&'a str>, Vec<(&'static str, String)>) {
    let mut vars = variables(distribution, strix, target, model, key);
    let shared = vars
        .iter()
        .map(|(name, _)| *name)
        .collect::<Vec<_>>()
        .join(":");
    // Not `--`: that goes through one more shell, which would expand the script
    // and run any command hidden in the person's values.
    let arguments = vec![
        "--distribution",
        distribution,
        "--exec",
        "bash",
        "-lc",
        SCRIPT,
    ];
    vars.push(("WSLENV", shared));
    (arguments, vars)
}

/// Opens Strix in a new terminal window, configured and ready.
pub fn open(
    distribution: &str,
    strix: &str,
    target: &Target,
    model: &HostedModel,
    key: &str,
) -> io::Result<()> {
    let (arguments, vars) = plan(distribution, strix, target, model, key);
    let environment: Vec<(&str, &OsStr)> = vars
        .iter()
        .map(|(name, value)| (*name, OsStr::new(value.as_str())))
        .collect();
    let mut all = vec![("WSL_UTF8", OsStr::new("1"))];
    all.extend(environment);
    process::open_console(&system_program("wsl.exe"), &arguments, &all)
}

#[cfg(test)]
mod tests {
    use super::*;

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

    fn target() -> Target {
        Target {
            folder: true,
            target: r"C:\Projetos\loja".into(),
            mode: Mode::Quick,
            instruction: String::new(),
            budget_usd: Some(2),
        }
    }

    fn value<'a>(vars: &'a [(&str, String)], name: &str) -> &'a str {
        &vars.iter().find(|(key, _)| *key == name).unwrap().1
    }

    #[test]
    fn builds_the_command_without_any_value_on_it() {
        let (arguments, _) = plan(
            "Ubuntu-24.04",
            "/home/u/.strix/bin/strix",
            &target(),
            &model("z-ai/glm-5.3", false),
            "sk-or-x",
        );
        assert_eq!(arguments[..3], ["--distribution", "Ubuntu-24.04", "--exec"]);
        // The target, the key and the instruction never appear as arguments.
        let joined = arguments.join(" ");
        assert!(!joined.contains("loja") && !joined.contains("sk-or-x"));
        assert!(SCRIPT.ends_with("; \"$FRESTA_STRIX\" \"$@\""));
    }

    #[test]
    fn the_key_and_the_inputs_travel_in_the_environment() {
        let (_, vars) = plan(
            "Ubuntu-24.04",
            "/s/strix",
            &target(),
            &model("z-ai/glm-5.3", false),
            "sk-or-x",
        );
        assert_eq!(value(&vars, "LLM_API_KEY"), "sk-or-x");
        assert_eq!(value(&vars, "STRIX_LLM"), "openrouter/z-ai/glm-5.3");
        assert_eq!(value(&vars, "FRESTA_TARGET"), r"C:\Projetos\loja");
        assert_eq!(value(&vars, "FRESTA_KIND"), "folder");
        assert_eq!(value(&vars, "FRESTA_BUDGET"), "2");
        assert!(value(&vars, "LLM_EXTRA_BODY").contains("deny"));
        // WSLENV must list every name, so WSL forwards them all.
        let shared = value(&vars, "WSLENV");
        for name in ["LLM_API_KEY", "STRIX_LLM", "FRESTA_TARGET", "DOCKER_HOST"] {
            assert!(shared.contains(name), "{name} missing from WSLENV");
        }
    }

    #[test]
    fn a_free_model_allows_data_and_gets_no_budget() {
        let (_, vars) = plan(
            "Ubuntu-24.04",
            "/s/strix",
            &target(),
            &model("z-ai/glm-5.3:free", true),
            "sk-or-x",
        );
        assert!(value(&vars, "LLM_EXTRA_BODY").contains("allow"));
        assert_eq!(value(&vars, "FRESTA_BUDGET"), "");
    }
}
