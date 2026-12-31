//! What the person asks Strix to analyze, and the rules it must pass.

use std::path::{Component, Path, PathBuf};

use serde::Deserialize;
use url::Url;

use crate::error::{AppError, ErrorCode, Result};
use crate::external::check_budget;

const MAX_NOTES: usize = 4_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TargetKind {
    Web,
    Folder,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Mode {
    Quick,
    Standard,
    Deep,
}

/// What the interface asks for. Nothing in it is trusted until `check`.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Request {
    pub kind: TargetKind,
    pub target: String,
    pub mode: Mode,
    #[serde(default)]
    pub notes: String,
    /// The person confirmed they may test this target.
    pub authorized: bool,
    /// US dollars. `None` leaves the spending to Strix; free and local AI ignore it.
    #[serde(default)]
    pub budget_usd: Option<u32>,
}

impl Request {
    /// Returns the request with a normalized target.
    pub fn check(mut self) -> Result<Self> {
        if !self.authorized {
            return Err(AppError::new(
                ErrorCode::NotAuthorized,
                "Confirme que você tem autorização para testar este alvo.",
            ));
        }
        self.budget_usd = self.budget_usd.map(check_budget).transpose()?;
        self.notes = self.notes.trim().to_owned();
        if self.notes.chars().count() > MAX_NOTES || self.notes.contains('\0') {
            return Err(invalid("As orientações podem ter até 4.000 caracteres."));
        }
        self.target = match self.kind {
            TargetKind::Web => web_address(&self.target)?,
            TargetKind::Folder => folder(&self.target)?.display().to_string(),
        };
        Ok(self)
    }
}

fn invalid(message: &str) -> AppError {
    AppError::new(ErrorCode::InvalidTarget, message)
}

/// Strix guesses what an address is, so anything it could read as something
/// other than a site is refused here.
fn web_address(text: &str) -> Result<String> {
    let text = text.trim();
    let example = "Exemplo: https://loja.exemplo.com.br";
    if !text.starts_with("http://") && !text.starts_with("https://") {
        return Err(invalid("O endereço precisa começar com http:// ou https://.").hint(example));
    }
    let url = Url::parse(text).map_err(|_| invalid("Este endereço não é válido.").hint(example))?;
    if url.host().is_none() {
        return Err(invalid("Informe o endereço do site.").hint(example));
    }
    if !url.username().is_empty() || url.password().is_some() {
        return Err(invalid("Não inclua usuário ou senha no endereço.")
            .hint("Se o teste precisa de uma conta, descreva-a nas orientações."));
    }
    if url.path().trim_end_matches('/').ends_with(".git") {
        return Err(
            invalid("Este endereço é de um repositório, não de um site.")
                .hint("Baixe o código e escolha a pasta."),
        );
    }
    Ok(url.to_string())
}

/// Strix receives the folder itself, writable, so these limits keep credentials
/// and whole disks away from an agent that runs commands.
fn folder(text: &str) -> Result<PathBuf> {
    let path = Path::new(text)
        .canonicalize()
        .ok()
        .filter(|path| path.is_dir())
        .ok_or_else(|| invalid("Esta pasta não existe ou não pode ser lida."))?;
    let plain = path.to_string_lossy();
    let plain = PathBuf::from(plain.strip_prefix(r"\\?\").unwrap_or(&plain));
    let names: Vec<String> = plain
        .components()
        .filter_map(|part| match part {
            Component::Normal(name) => Some(name.to_string_lossy().to_lowercase()),
            _ => None,
        })
        .collect();
    let on_drive = plain.to_string_lossy().chars().nth(1) == Some(':');
    if !on_drive {
        return Err(invalid("Escolha uma pasta em um disco deste computador."));
    }
    let system = [
        "windows",
        "program files",
        "program files (x86)",
        "programdata",
    ];
    let secret = [
        ".ssh",
        ".tsh",
        ".brev",
        ".gnupg",
        ".aws",
        ".azure",
        ".kube",
        ".docker",
        ".config",
        ".npm",
        ".pki",
        ".terraform.d",
        "appdata",
    ];
    let too_broad = match names.first().map(String::as_str) {
        None => true,
        Some("users") => names.len() < 3,
        Some(first) => system.contains(&first),
    };
    if too_broad {
        return Err(
            invalid("Esta pasta é do sistema ou ampla demais.").hint("Escolha a pasta do projeto.")
        );
    }
    if names.iter().any(|name| secret.contains(&name.as_str())) {
        return Err(
            invalid("Esta pasta guarda credenciais ou dados de programas, não código.")
                .hint("Escolha a pasta do projeto."),
        );
    }
    Ok(plain)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn request(kind: TargetKind, target: &str) -> Request {
        Request {
            kind,
            target: target.into(),
            mode: Mode::Quick,
            notes: String::new(),
            authorized: true,
            budget_usd: None,
        }
    }

    #[test]
    fn nothing_runs_without_authorization() {
        let mut asked = request(TargetKind::Web, "https://exemplo.com");
        assert!(asked.clone().check().is_ok());
        asked.authorized = false;
        assert_eq!(asked.check().unwrap_err().code, ErrorCode::NotAuthorized);
    }

    #[test]
    fn only_plain_sites_are_web_targets() {
        let ok = request(TargetKind::Web, " http://127.0.0.1:18080 ").check();
        assert_eq!(ok.unwrap().target, "http://127.0.0.1:18080/");
        for text in [
            "",
            "exemplo.com",
            "--config=/x",
            "file:///etc/passwd",
            "postman://1",
            "git@github.com:a/b.git",
            "https://u:p@exemplo.com",
            "https://github.com/a/b.git",
            "https://",
        ] {
            assert!(request(TargetKind::Web, text).check().is_err(), "{text}");
        }
    }

    #[test]
    fn folders_that_hold_more_than_a_project_are_refused() {
        let home = std::env::var("USERPROFILE").unwrap();
        for text in [
            r"C:\",
            r"C:\Windows\System32",
            r"C:\Users",
            home.as_str(),
            &format!(r"{home}\AppData"),
            r"C:\nao-existe",
            "relativa",
        ] {
            assert!(request(TargetKind::Folder, text).check().is_err(), "{text}");
        }
        let project = env!("CARGO_MANIFEST_DIR");
        let checked = request(TargetKind::Folder, project).check().unwrap();
        assert!(!checked.target.starts_with(r"\\"));
    }
}
