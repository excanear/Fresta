//! Preferences on disk. Nothing secret is stored here: the key for external AI
//! lives in the Windows Credential Manager.

use std::fs;
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::endpoint::Endpoint;
use crate::error::{AppError, ErrorCode, Result};
use crate::external::{DEFAULT_BUDGET_USD, Provider};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub endpoint: Endpoint,
    pub model: Option<String>,
    /// WSL distribution that holds Strix. `None` follows the WSL default.
    pub distribution: Option<String>,
    /// Start Docker and the local Ollama when the application opens.
    pub auto_start: bool,
    pub provider: Provider,
    /// Kept apart from `model`, so going back to Ollama loses nothing.
    pub external_model: Option<String>,
    /// Most that one evaluation may spend with external AI.
    pub budget_usd: u32,
    /// The person accepted that the data leaves this computer.
    pub accepts_external: bool,
    /// The person accepted that free models may train on that data.
    pub accepts_free: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            endpoint: Endpoint::default(),
            model: None,
            distribution: None,
            auto_start: true,
            provider: Provider::Ollama,
            external_model: None,
            budget_usd: DEFAULT_BUDGET_USD,
            accepts_external: false,
            accepts_free: false,
        }
    }
}

pub struct SettingsStore {
    path: PathBuf,
}

impl SettingsStore {
    pub fn new(directory: &Path) -> Self {
        Self {
            path: directory.join("settings.json"),
        }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// An unreadable file is kept as `settings.invalid.json`, never discarded.
    pub fn load(&self) -> Result<Settings> {
        let bytes = match fs::read(&self.path) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Settings::default()),
            Err(_) => return Err(storage("Não foi possível ler as preferências.")),
        };
        if let Ok(settings) = serde_json::from_slice(&bytes) {
            return Ok(settings);
        }
        fs::rename(&self.path, self.path.with_extension("invalid.json"))
            .map_err(|_| storage("O arquivo de preferências está danificado."))?;
        Ok(Settings::default())
    }

    /// Writes beside the target and renames, so a crash cannot leave half a file.
    pub fn save(&self, settings: &Settings) -> Result<()> {
        let write = || -> std::io::Result<()> {
            if let Some(directory) = self.path.parent() {
                fs::create_dir_all(directory)?;
            }
            let temporary = self.path.with_extension("tmp");
            let mut file = fs::File::create(&temporary)?;
            file.write_all(&serde_json::to_vec_pretty(settings)?)?;
            file.sync_all()?;
            drop(file);
            fs::rename(&temporary, &self.path)
        };
        write().map_err(|_| storage("Não foi possível salvar as preferências."))
    }
}

fn storage(message: &str) -> AppError {
    AppError::new(ErrorCode::Storage, message)
        .hint("Verifique o espaço em disco e as permissões da pasta do aplicativo.")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_with_defaults_and_round_trips() {
        let directory = tempfile::tempdir().unwrap();
        let store = SettingsStore::new(&directory.path().join("novo"));
        assert_eq!(store.load().unwrap(), Settings::default());
        let settings = Settings {
            endpoint: Endpoint::parse("192.168.0.20").unwrap(),
            model: Some("grande".into()),
            distribution: Some("Ubuntu-24.04".into()),
            auto_start: false,
            provider: Provider::OpenRouter,
            external_model: Some("z-ai/glm-5.3".into()),
            budget_usd: 12,
            accepts_external: true,
            accepts_free: true,
        };
        store.save(&settings).unwrap();
        store.save(&settings).unwrap();
        assert_eq!(store.load().unwrap(), settings);
    }

    #[test]
    fn reads_files_from_older_versions() {
        let directory = tempfile::tempdir().unwrap();
        let store = SettingsStore::new(directory.path());
        fs::write(store.path(), r#"{"endpoint":"http://10.0.0.5:11434"}"#).unwrap();
        let settings = store.load().unwrap();
        assert_eq!(settings.endpoint, Endpoint::parse("10.0.0.5").unwrap());
        assert!(settings.auto_start);
        assert_eq!(settings.provider, Provider::Ollama);
        assert!(!settings.accepts_external && !settings.accepts_free);
        assert_eq!(settings.budget_usd, DEFAULT_BUDGET_USD);
    }

    #[test]
    fn keeps_a_damaged_file_for_inspection() {
        let directory = tempfile::tempdir().unwrap();
        let store = SettingsStore::new(directory.path());
        fs::write(store.path(), r#"{"endpoint":"http://8.8.8.8"}"#).unwrap();
        assert_eq!(store.load().unwrap(), Settings::default());
        assert!(directory.path().join("settings.invalid.json").exists());
    }
}
