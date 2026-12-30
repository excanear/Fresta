//! Whether Windows can run WSL 2, and the one change that needs an administrator.

use std::path::Path;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::Deserialize;

use crate::process;

/// First WSL that installs a distribution from a file.
const MIN_WSL: [u32; 3] = [2, 4, 4];

const FACTS: &str = r#"
$feature = Get-CimInstance Win32_OptionalFeature -Filter "Name='VirtualMachinePlatform'"
$computer = Get-CimInstance Win32_ComputerSystem
$processor = Get-CimInstance Win32_Processor | Select-Object -First 1
@{ feature = ($feature.InstallState -eq 1); hypervisor = [bool]$computer.HypervisorPresent; firmware = [bool]$processor.VirtualizationFirmwareEnabled } | ConvertTo-Json -Compress"#;

/// `Start-Process -Verb RunAs` is what shows the Windows authorization prompt.
const ELEVATE: &str = r#"
try { $p = Start-Process -FilePath $env:STRIX_HELPER -ArgumentList ('"' + $env:STRIX_FILE + '"') -Verb RunAs -WindowStyle Hidden -Wait -PassThru -ErrorAction Stop } catch { exit 1223 }
exit $p.ExitCode"#;
const ELEVATED_LIMIT: Duration = Duration::from_secs(20 * 60);
const REFUSED: i32 = 1223;

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
struct Facts {
    feature: bool,
    hypervisor: bool,
    firmware: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Readiness {
    Ready,
    /// WSL or the Windows feature is missing or too old.
    NeedsInstall,
    /// Turned off in the computer's firmware. No program can fix it.
    VirtualizationOff,
    Unknown,
}

pub async fn readiness() -> Readiness {
    let facts = async {
        let finished = process::run(process::powershell(FACTS), Duration::from_secs(60)).await;
        serde_json::from_str::<Facts>(finished.ok()?.stdout.trim()).ok()
    };
    let (facts, version) = tokio::join!(facts, wsl_version());
    match facts {
        Some(facts) => judge(&facts, version),
        None => Readiness::Unknown,
    }
}

fn judge(facts: &Facts, version: Option<[u32; 3]>) -> Readiness {
    // Windows reports the firmware as off while its own hypervisor uses it.
    if !facts.hypervisor && !facts.firmware {
        Readiness::VirtualizationOff
    } else if facts.feature && version.is_some_and(|version| version >= MIN_WSL) {
        Readiness::Ready
    } else {
        Readiness::NeedsInstall
    }
}

async fn wsl_version() -> Option<[u32; 3]> {
    let mut command = process::hidden(&process::system_program("wsl.exe"));
    command.env("WSL_UTF8", "1").arg("--version");
    let finished = process::run(command, Duration::from_secs(30)).await.ok()?;
    finished
        .success
        .then(|| parse_version(&finished.stdout))
        .flatten()
}

/// The first line carries the version; its words depend on the language.
fn parse_version(text: &str) -> Option<[u32; 3]> {
    let number = text.lines().next()?.split_whitespace().last()?;
    let mut parts = number.split('.').map(|part| part.parse().ok());
    Some([parts.next()??, parts.next()??, parts.next()??])
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Elevated {
    Done,
    /// The person said no to the Windows prompt.
    Refused,
    Failed,
}

/// Turns on the Windows feature and installs the WSL package, through the
/// separate helper program. The helper checks the package again by itself.
pub async fn install_wsl(helper: &Path, package: &Path) -> Elevated {
    let mut command = process::powershell(ELEVATE);
    command
        .env("STRIX_HELPER", helper)
        .env("STRIX_FILE", package);
    match process::run(command, ELEVATED_LIMIT).await {
        Ok(finished) if finished.success => Elevated::Done,
        Ok(finished) if finished.code == Some(REFUSED) => Elevated::Refused,
        _ => Elevated::Failed,
    }
}

/// Seconds since 1970 when Windows last started. When Windows does not say, it
/// counts as just now, so nobody is asked to restart forever.
pub fn boot_time() -> u64 {
    sysinfo::System::boot_time().unwrap_or_else(|_| now())
}

pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_version_in_any_language() {
        assert_eq!(
            parse_version("Versão do WSL: 3.0.5.0\r\nVersão do kernel: 6.18"),
            Some([3, 0, 5])
        );
        assert_eq!(parse_version("WSL version: 2.4.4.0"), Some([2, 4, 4]));
        assert_eq!(parse_version("Opção de linha de comando inválida"), None);
        assert_eq!(parse_version(""), None);
    }

    #[test]
    fn an_active_hypervisor_proves_virtualization() {
        let facts = |feature, hypervisor, firmware| Facts {
            feature,
            hypervisor,
            firmware,
        };
        let new = Some([3, 0, 5]);
        assert_eq!(judge(&facts(true, true, false), new), Readiness::Ready);
        assert_eq!(
            judge(&facts(false, false, false), None),
            Readiness::VirtualizationOff
        );
        assert_eq!(
            judge(&facts(false, false, true), new),
            Readiness::NeedsInstall
        );
        assert_eq!(
            judge(&facts(true, true, true), Some([2, 3, 9])),
            Readiness::NeedsInstall
        );
    }
}
