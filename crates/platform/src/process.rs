//! The only place that starts programs. Always an absolute path plus separate
//! arguments: nothing goes through a shell, and nothing is found through PATH.

use std::ffi::OsStr;
use std::io;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;

use tokio::process::Command;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[derive(Debug)]
pub struct Finished {
    pub success: bool,
    pub code: Option<i32>,
    pub stdout: String,
}

pub fn system_program(name: &str) -> PathBuf {
    let root = std::env::var_os("SystemRoot").unwrap_or_else(|| r"C:\Windows".into());
    Path::new(&root).join("System32").join(name)
}

/// A hidden command that dies with the value holding it.
pub fn hidden(program: &Path) -> Command {
    let mut command = Command::new(program);
    command
        .creation_flags(CREATE_NO_WINDOW)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true);
    command
}

/// Runs a constant script. Values must travel in the environment.
pub fn powershell(script: &'static str) -> Command {
    let mut command = hidden(&system_program(r"WindowsPowerShell\v1.0\powershell.exe"));
    command
        // Inherited from a newer PowerShell, it breaks the built-in modules.
        .env_remove("PSModulePath")
        .args(["-NoProfile", "-NonInteractive", "-Command", script]);
    command
}

/// Runs to the end or fails with `TimedOut`, killing the program.
pub async fn run(mut command: Command, limit: Duration) -> io::Result<Finished> {
    let output = tokio::time::timeout(limit, command.output())
        .await
        .map_err(|_| io::Error::from(io::ErrorKind::TimedOut))??;
    Ok(Finished {
        success: output.status.success(),
        code: output.status.code(),
        stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
    })
}

/// Starts a program meant to outlive this one, such as a service's own app.
pub fn launch(program: &Path, environment: &[(&str, &OsStr)]) -> io::Result<()> {
    std::process::Command::new(program)
        .envs(environment.iter().copied())
        .creation_flags(CREATE_NO_WINDOW)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map(drop)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn slow_programs_are_cut_off() {
        let mut command = hidden(&system_program("ping.exe"));
        command.args(["-n", "20", "127.0.0.1"]);
        let error = run(command, Duration::from_millis(300)).await.unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::TimedOut);
    }

    #[tokio::test]
    async fn arguments_are_never_interpreted() {
        let mut command = hidden(&system_program("where.exe"));
        command.args(["/Q", "cmd.exe & exit 0"]);
        let finished = run(command, Duration::from_secs(20)).await.unwrap();
        assert!(!finished.success);
    }
}
