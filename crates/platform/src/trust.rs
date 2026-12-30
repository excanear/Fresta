//! Nothing downloaded runs before passing here.

use std::fs::{File, OpenOptions};
use std::io::{self, Read};
use std::os::windows::fs::OpenOptionsExt;
use std::path::Path;
use std::time::Duration;

use sha2::{Digest, Sha256};

use crate::process;

const SHARE_READ_ONLY: u32 = 1;
const SIGNATURE_LIMIT: Duration = Duration::from_secs(180);

/// The path arrives through the environment, so it is never read as code.
const SIGNATURE: &str = r"$s = Get-AuthenticodeSignature -LiteralPath $env:STRIX_FILE; if ($s.Status -eq 'Valid') { $s.SignerCertificate.Subject }";

/// A checked file. While this value lives, no program can change, replace or
/// delete it, so what runs is what was checked.
#[derive(Debug)]
pub struct Checked(#[allow(dead_code)] File);

/// Blocking: reads the whole file.
pub fn check_sha256(path: &Path, expected: &str) -> io::Result<Checked> {
    let mut file = OpenOptions::new()
        .read(true)
        .share_mode(SHARE_READ_ONLY)
        .open(path)?;
    let mut hash = Sha256::new();
    let mut buffer = vec![0; 1 << 20];
    loop {
        let read = file.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        hash.update(&buffer[..read]);
    }
    let found: String = hash
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    if found.eq_ignore_ascii_case(expected) {
        Ok(Checked(file))
    } else {
        Err(io::Error::new(io::ErrorKind::InvalidData, "wrong checksum"))
    }
}

/// Whether Windows trusts the signature and it belongs to `organization`.
pub async fn is_signed_by(path: &Path, organization: &str) -> bool {
    let mut command = process::powershell(SIGNATURE);
    command.env("STRIX_FILE", path);
    match process::run(command, SIGNATURE_LIMIT).await {
        Ok(finished) => belongs_to(&finished.stdout, organization),
        Err(_) => false,
    }
}

/// Compares the whole O= field, so "Docker Inc Fake" is not Docker Inc.
fn belongs_to(subject: &str, organization: &str) -> bool {
    let mut rest = subject.trim();
    while !rest.is_empty() {
        let (name, after) = rest.split_once('=').unwrap_or((rest, ""));
        let (value, next) = match after.strip_prefix('"') {
            Some(quoted) => {
                let (value, tail) = quoted.split_once('"').unwrap_or((quoted, ""));
                (value, tail.trim_start_matches([',', ' ']))
            }
            None => after.split_once(',').unwrap_or((after, "")),
        };
        if name.trim() == "O" && value == organization {
            return true;
        }
        rest = next.trim_start();
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_changed_file_is_refused_and_a_good_one_is_locked() {
        let path = std::env::temp_dir().join(format!("strix-trust-{}", std::process::id()));
        std::fs::write(&path, b"abc").unwrap();
        let good = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
        assert!(check_sha256(&path, &good.replace('b', "c")).is_err());
        let checked = check_sha256(&path, good).unwrap();
        assert!(std::fs::write(&path, b"outro").is_err());
        assert!(std::fs::remove_file(&path).is_err());
        drop(checked);
        std::fs::remove_file(&path).unwrap();
    }

    #[test]
    fn only_the_exact_organization_matches() {
        let docker = "CN=Docker Inc, O=Docker Inc, L=Palo Alto, C=US";
        assert!(belongs_to(docker, "Docker Inc"));
        assert!(belongs_to(r#"CN="A, B", O="A, B", C=US"#, "A, B"));
        for fake in [
            "",
            "CN=Docker Inc, O=Outra",
            "O=Docker Inc Falsa",
            r#"CN="x, O=Docker Inc", O=Outra"#,
        ] {
            assert!(!belongs_to(fake, "Docker Inc"), "{fake}");
        }
    }

    #[tokio::test]
    async fn windows_own_signature_is_recognised() {
        let program = process::system_program(r"WindowsPowerShell\v1.0\powershell.exe");
        assert!(is_signed_by(&program, "Microsoft Corporation").await);
        assert!(!is_signed_by(&program, "Docker Inc").await);
        assert!(!is_signed_by(Path::new(r"C:\nao existe'; exit"), "Docker Inc").await);
    }
}
