//! What Windows says is installed. Reads the registry only.

use std::io;
use std::path::{Path, PathBuf};

use serde::Serialize;
use winreg::RegKey;
use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE};

const UNINSTALL: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall";
const DOCKER_KEY: &str = "Docker Desktop";
const OLLAMA_KEY: &str = "{44E83376-CE68-45EB-8FC1-393500EB558C}_is1";
const WSL_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Lxss";

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Distribution {
    pub name: String,
    pub wsl_version: u32,
    pub is_default: bool,
}

/// Registered WSL distributions, without the ones Docker Desktop keeps for itself.
pub fn distributions() -> io::Result<Vec<Distribution>> {
    let root = match RegKey::predef(HKEY_CURRENT_USER).open_subkey(WSL_KEY) {
        Ok(key) => key,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error),
    };
    let default: String = root.get_value("DefaultDistribution").unwrap_or_default();
    let mut found: Vec<Distribution> = root
        .enum_keys()
        .filter_map(Result::ok)
        .filter_map(|id| {
            let key = root.open_subkey(&id).ok()?;
            Some(Distribution {
                name: key.get_value("DistributionName").ok()?,
                wsl_version: key.get_value("Version").unwrap_or(1),
                is_default: id == default,
            })
        })
        .filter(|item| !item.name.starts_with("docker-desktop"))
        .collect();
    found.sort_by(|a, b| b.is_default.cmp(&a.is_default).then(a.name.cmp(&b.name)));
    Ok(found)
}

pub fn docker_cli() -> Option<PathBuf> {
    const CLI: &str = r"resources\bin\docker.exe";
    program(DOCKER_KEY, CLI).or_else(|| {
        // Documented folder of the installation for a single user.
        let data = std::env::var_os("LOCALAPPDATA")?;
        let path = Path::new(&data).join(r"Programs\DockerDesktop").join(CLI);
        path.is_file().then_some(path)
    })
}

/// Windows' own identifier. It changes if a distribution is made again.
pub fn distribution_id(name: &str) -> Option<String> {
    let root = RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey(WSL_KEY)
        .ok()?;
    root.enum_keys().filter_map(Result::ok).find(|id| {
        root.open_subkey(id)
            .and_then(|key| key.get_value::<String, _>("DistributionName"))
            .is_ok_and(|found| found == name)
    })
}

/// Opens this program once, the next time the person signs in.
pub fn open_after_restart() -> io::Result<()> {
    let program = std::env::current_exe()?;
    let (key, _) = RegKey::predef(HKEY_CURRENT_USER)
        .create_subkey(r"Software\Microsoft\Windows\CurrentVersion\RunOnce")?;
    key.set_value("FrestaIntelligence", &format!("\"{}\"", program.display()))
}

/// The Ollama tray app, which keeps the service visible to the user.
pub fn ollama_app() -> Option<PathBuf> {
    program(OLLAMA_KEY, "ollama app.exe")
}

/// System32, from a place only administrators can change. The environment
/// variable is not safe for a program that runs as administrator.
pub fn system_folder() -> Option<PathBuf> {
    let root: String = RegKey::predef(HKEY_LOCAL_MACHINE)
        .open_subkey(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion")
        .ok()?
        .get_value("SystemRoot")
        .ok()?;
    Some(Path::new(&root).join("System32"))
}

fn program(key: &str, file: &str) -> Option<PathBuf> {
    [HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE]
        .into_iter()
        .filter_map(|hive| {
            let key = RegKey::predef(hive)
                .open_subkey(format!(r"{UNINSTALL}\{key}"))
                .ok()?;
            let folder: String = key.get_value("InstallLocation").ok()?;
            Some(Path::new(folder.trim_matches('"')).join(file))
        })
        .find(|path| path.is_absolute() && path.is_file())
}
