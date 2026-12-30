//! The only program of Strix Desktop that runs as administrator.
//!
//! It does one thing: turns on the Windows feature WSL 2 needs and installs
//! Microsoft's WSL package. The package must have the exact checksum written
//! here, so a different file is refused even with permission granted.

#![windows_subsystem = "windows"]

use std::path::Path;
use std::process::{Command, ExitCode};

use strix_desktop_platform::process::system_program;
use strix_desktop_platform::trust::check_sha256;
use strix_desktop_services::components::WSL;

/// Windows finished but wants a restart.
const RESTART: i32 = 3010;

fn main() -> ExitCode {
    let mut arguments = std::env::args_os().skip(1);
    let (Some(package), None) = (arguments.next(), arguments.next()) else {
        return ExitCode::from(2);
    };
    let package = Path::new(&package);
    // Held until the end: nobody can swap the file after the check.
    let Ok(_checked) = check_sha256(package, WSL.sha256) else {
        return ExitCode::from(3);
    };
    let mut feature = Command::new(system_program("Dism.exe"));
    feature.args([
        "/Online",
        "/Enable-Feature",
        "/FeatureName:VirtualMachinePlatform",
        "/All",
        "/NoRestart",
        "/Quiet",
    ]);
    if !succeeded(feature) {
        return ExitCode::from(4);
    }
    let mut install = Command::new(system_program("msiexec.exe"));
    install
        .arg("/i")
        .arg(package)
        .args(["/quiet", "/norestart"]);
    if !succeeded(install) {
        return ExitCode::from(5);
    }
    ExitCode::SUCCESS
}

fn succeeded(mut command: Command) -> bool {
    command
        .status()
        .is_ok_and(|status| status.success() || status.code() == Some(RESTART))
}
