//! The WSL distribution that holds Strix.
//!
//! Scripts are constants. Anything variable travels as a separate argument.

use std::io;
use std::time::Duration;

use strix_desktop_core::check::Check;
use strix_desktop_platform::installed::Distribution;
use strix_desktop_platform::process::{self, Finished};
use tokio::process::Command;

/// Covers a cold start of the WSL virtual machine on slow disks.
const BOOT_LIMIT: Duration = Duration::from_secs(60);

const INSPECT: &str = r#"
[ -r /etc/os-release ] && . /etc/os-release
printf 'system=%s\n' "$PRETTY_NAME"
command -v python3 >/dev/null && echo python=yes
for file in "$HOME/.strix/bin/strix" "$HOME/.local/bin/strix" "$(command -v strix)"; do
  if [ -x "$file" ]; then
    printf 'strix=%s\nstamp=%s\n' "$file" "$(stat -L -c '%s-%Y' "$file")"
    break
  fi
done
"#;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Contents {
    pub system: String,
    pub has_python: bool,
    pub strix: Option<StrixFile>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StrixFile {
    pub path: String,
    /// Changes whenever the file is replaced.
    pub stamp: String,
}

/// The saved choice if it still exists, otherwise the WSL default.
pub fn choose<'a>(all: &'a [Distribution], saved: Option<&str>) -> Option<&'a Distribution> {
    match saved {
        Some(name) => all.iter().find(|item| item.name == name),
        None => all.iter().find(|item| item.is_default).or(all.first()),
    }
}

/// `program` and `arguments` run directly, with no Linux shell in between.
pub fn command(distribution: &str, program: &str, arguments: &[&str]) -> Command {
    let mut command = process::hidden(&process::system_program("wsl.exe"));
    command
        .env("WSL_UTF8", "1")
        .args(["--distribution", distribution, "--exec", program])
        .args(arguments);
    command
}

pub async fn run(
    distribution: &str,
    program: &str,
    arguments: &[&str],
    limit: Duration,
) -> io::Result<Finished> {
    process::run(command(distribution, program, arguments), limit).await
}

/// Starts the distribution if it is stopped, then looks inside.
pub async fn inspect(distribution: &str) -> io::Result<Contents> {
    let finished = run(distribution, "/bin/sh", &["-c", INSPECT], BOOT_LIMIT).await?;
    if finished.success || finished.stdout.contains("system=") {
        Ok(parse(&finished.stdout))
    } else {
        Err(io::Error::other("the distribution did not start"))
    }
}

fn parse(text: &str) -> Contents {
    let value = |name: &str| {
        text.lines()
            .find_map(|line| line.trim_end().strip_prefix(name)?.strip_prefix('='))
            .filter(|value| !value.is_empty())
            .map(str::to_owned)
    };
    Contents {
        system: value("system").unwrap_or_else(|| "Linux".into()),
        has_python: value("python").is_some(),
        strix: value("strix")
            .zip(value("stamp"))
            .map(|(path, stamp)| StrixFile { path, stamp }),
    }
}

pub fn check(
    all: &[Distribution],
    saved: Option<&str>,
    contents: Option<&io::Result<Contents>>,
) -> Check {
    let Some(chosen) = choose(all, saved) else {
        return match saved {
            Some(name) => Check::attention(format!("A distribuição {name} não existe mais."))
                .hint("Escolha outra em Sistema."),
            None => Check::attention("Nenhuma distribuição Linux está instalada no WSL.")
                .hint("Esta versão ainda não instala o Ubuntu."),
        };
    };
    if chosen.wsl_version != 2 {
        return Check::attention(format!(
            "{} usa o WSL 1, e o Docker precisa do WSL 2.",
            chosen.name
        ));
    }
    match contents {
        Some(Ok(contents)) if !contents.has_python => {
            Check::attention(format!("Falta o Python 3 em {}.", chosen.name))
                .hint("O aplicativo usa o Python do Ubuntu para ligar o Strix à IA.")
        }
        Some(Ok(contents)) => Check::ready(format!(
            "{}, distribuição {}.",
            contents.system, chosen.name
        )),
        _ => Check::attention(format!("{} não iniciou.", chosen.name))
            .hint("Reinicie o computador e verifique de novo."),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use strix_desktop_core::check::CheckState;

    fn distribution(name: &str, wsl_version: u32, is_default: bool) -> Distribution {
        Distribution {
            name: name.into(),
            wsl_version,
            is_default,
        }
    }

    #[test]
    fn a_saved_choice_is_never_silently_replaced() {
        let all = [
            distribution("Ubuntu", 2, true),
            distribution("Outra", 2, false),
        ];
        assert_eq!(choose(&all, None).unwrap().name, "Ubuntu");
        assert_eq!(choose(&all, Some("Outra")).unwrap().name, "Outra");
        assert!(choose(&all, Some("Removida")).is_none());
        assert_eq!(
            check(&all, Some("Removida"), None).state,
            CheckState::Attention
        );
    }

    #[test]
    fn reads_what_the_script_prints() {
        let contents = parse(
            "system=Ubuntu 24.04.3 LTS\npython=yes\nstrix=/home/a b/.strix/bin/strix\nstamp=161-17\n",
        );
        assert_eq!(contents.system, "Ubuntu 24.04.3 LTS");
        assert!(contents.has_python);
        assert_eq!(contents.strix.unwrap().path, "/home/a b/.strix/bin/strix");
        assert_eq!(parse("system=\n").strix, None);
    }

    #[test]
    fn needs_wsl_2_python_and_a_distribution_that_starts() {
        let good = Ok(Contents {
            has_python: true,
            ..Default::default()
        });
        let state = |version, contents: &io::Result<Contents>| {
            check(
                &[distribution("Ubuntu", version, true)],
                None,
                Some(contents),
            )
            .state
        };
        assert_eq!(state(2, &good), CheckState::Ready);
        assert_eq!(state(1, &good), CheckState::Attention);
        assert_eq!(state(2, &Ok(Contents::default())), CheckState::Attention);
        assert_eq!(state(2, &Err(io::Error::other("x"))), CheckState::Attention);
        assert_eq!(check(&[], None, None).state, CheckState::Attention);
    }
}
