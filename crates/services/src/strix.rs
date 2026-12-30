//! The official Strix installation inside the distribution.

use std::time::Duration;

use strix_desktop_core::check::Check;
use tokio::sync::Mutex;

use crate::wsl::{self, StrixFile};

/// The version every integration detail in this application was verified against.
pub const TESTED_VERSION: &str = "1.8.1";
/// Asking for the version took 13 s on a slow computer.
const VERSION_LIMIT: Duration = Duration::from_secs(90);

/// Remembers the version of a file until the file changes.
#[derive(Default)]
pub struct VersionCache(Mutex<Option<(String, StrixFile, String)>>);

impl VersionCache {
    async fn version(&self, distribution: &str, file: &StrixFile) -> Option<String> {
        let mut cached = self.0.lock().await;
        if let Some((name, known, version)) = cached.as_ref()
            && name == distribution
            && known == file
        {
            return Some(version.clone());
        }
        let arguments = ["STRIX_TELEMETRY=0", &file.path, "--version"];
        let finished = wsl::run(distribution, "/usr/bin/env", &arguments, VERSION_LIMIT)
            .await
            .ok()?;
        let version = parse(&finished.stdout).filter(|_| finished.success)?;
        *cached = Some((distribution.into(), file.clone(), version.clone()));
        Some(version)
    }

    pub async fn check(&self, distribution: &str, file: Option<&StrixFile>) -> Check {
        let Some(file) = file else {
            return Check::attention(format!("O Strix não está instalado em {distribution}."))
                .hint("Esta versão ainda não instala o Strix.");
        };
        match self.version(distribution, file).await {
            Some(version) if version == TESTED_VERSION => Check::ready(format!("Strix {version}.")),
            Some(version) => Check::ready(format!("Strix {version}.")).hint(format!(
                "O aplicativo foi testado com a versão {TESTED_VERSION}. Outras podem se comportar de outro jeito."
            )),
            None => Check::attention("O Strix está instalado, mas não respondeu.")
                .hint("Verifique de novo. Se continuar, reinstale o Strix."),
        }
    }
}

fn parse(text: &str) -> Option<String> {
    let version = text
        .lines()
        .find_map(|line| line.trim().strip_prefix("strix "))?;
    let valid = version.starts_with(|c: char| c.is_ascii_digit())
        && version
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || ".-+".contains(c));
    valid.then(|| version.to_owned())
}

#[cfg(test)]
mod tests {
    #[test]
    fn reads_the_version_line_only() {
        assert_eq!(super::parse("strix 1.8.1\n").as_deref(), Some("1.8.1"));
        assert_eq!(
            super::parse("aviso\nstrix 2.0.0-rc1").as_deref(),
            Some("2.0.0-rc1")
        );
        for text in ["", "strix", "strix failed to load", "strix 1.0 <b>"] {
            assert_eq!(super::parse(text), None);
        }
    }
}
