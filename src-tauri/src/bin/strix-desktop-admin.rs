//! The only program of Strix Desktop that runs as administrator.
//!
//! It does one thing: turns on the Windows feature WSL 2 needs and installs
//! Microsoft's WSL package. The package must have the exact checksum written
//! here, so a different file is refused even with permission granted.
//!
//! Whoever starts it is not trusted: neither the folder of the package nor
//! the environment variables, which any program of the same user can change.

#![windows_subsystem = "windows"]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use strix_desktop_platform::installed::system_folder;
use strix_desktop_platform::trust::check_sha256;
use strix_desktop_services::components::WSL;

/// Windows finished but wants a restart.
const RESTART: i32 = 3010;

/// Deleted when the program ends, whatever happened.
struct PrivateCopy(PathBuf);

impl Drop for PrivateCopy {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

fn main() -> ExitCode {
    let mut arguments = std::env::args_os().skip(1);
    let (Some(package), None) = (arguments.next(), arguments.next()) else {
        return ExitCode::from(2);
    };
    match install(Path::new(&package)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(code) => ExitCode::from(code),
    }
}

fn install(package: &Path) -> Result<(), u8> {
    let system = system_folder().ok_or(6)?;
    // Next to this program, in Program Files, where only administrators write.
    // In the person's folder, a link could be swapped after the check.
    let copy = std::env::current_exe()
        .map_err(|_| 6)?
        .with_file_name("wsl-package.msi");
    let copy = PrivateCopy(copy);
    fs::copy(package, &copy.0).map_err(|_| 3)?;
    let checked = check_sha256(&copy.0, WSL.sha256).map_err(|_| 3)?;
    let mut feature = Command::new(system.join("Dism.exe"));
    feature.args([
        "/Online",
        "/Enable-Feature",
        "/FeatureName:VirtualMachinePlatform",
        "/All",
        "/NoRestart",
        "/Quiet",
    ]);
    if !succeeded(feature) {
        return Err(4);
    }
    let mut install = Command::new(system.join("msiexec.exe"));
    install
        .arg("/i")
        .arg(&copy.0)
        .args(["/quiet", "/norestart"]);
    let installed = succeeded(install);
    // The lock must go before the copy can be deleted.
    drop(checked);
    if installed { Ok(()) } else { Err(5) }
}

fn succeeded(mut command: Command) -> bool {
    command
        .status()
        .is_ok_and(|status| status.success() || status.code() == Some(RESTART))
}
