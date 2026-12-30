//! Downloads that continue after a cut and are checked before use.

use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

use reqwest::{Client, StatusCode, header::RANGE, redirect::Policy};
use strix_desktop_core::error::{AppError, ErrorCode, Result};
use strix_desktop_platform::trust::{Checked, check_sha256};

const SILENCE: Duration = Duration::from_secs(60);
const ATTEMPTS: u32 = 4;

pub struct Source<'a> {
    pub url: &'a str,
    pub file: &'a str,
    pub bytes: u64,
    pub sha256: &'a str,
}

pub fn client() -> Result<Client> {
    Client::builder()
        .https_only(true)
        .redirect(Policy::limited(5))
        .connect_timeout(Duration::from_secs(20))
        .read_timeout(SILENCE)
        .build()
        .map_err(|_| failed())
}

/// Leaves the checked file in `folder` and returns it locked.
/// Dropping the future keeps the part already downloaded.
pub async fn fetch(
    client: &Client,
    source: &Source<'_>,
    folder: &Path,
    mut report: impl FnMut(u64),
) -> Result<(PathBuf, Checked)> {
    fs::create_dir_all(folder).map_err(|error| disk(&error))?;
    let path = folder.join(source.file);
    if let Some(checked) = check(&path, source.sha256).await {
        report(source.bytes);
        return Ok((path, checked));
    }
    let part = folder.join(format!("{}.part", source.file));
    let mut attempt = 0;
    loop {
        match download(client, source, &part, &mut report).await {
            Ok(()) => break,
            // A dropped connection continues from where it stopped.
            Err(error) if error.code == ErrorCode::DownloadFailed && attempt < ATTEMPTS => {
                attempt += 1;
                tokio::time::sleep(Duration::from_secs(2 * u64::from(attempt))).await;
            }
            Err(error) => return Err(error),
        }
    }
    let _ = fs::remove_file(&path);
    fs::rename(&part, &path).map_err(|error| disk(&error))?;
    match check(&path, source.sha256).await {
        Some(checked) => Ok((path, checked)),
        None => {
            let _ = fs::remove_file(&path);
            Err(AppError::new(
                ErrorCode::UntrustedFile,
                "O arquivo baixado não é o original e foi apagado.",
            )
            .hint("Tente de novo. Se repetir, a rede pode estar alterando os downloads."))
        }
    }
}

async fn check(path: &Path, sha256: &str) -> Option<Checked> {
    let (path, sha256) = (path.to_owned(), sha256.to_owned());
    tokio::task::spawn_blocking(move || check_sha256(&path, &sha256).ok())
        .await
        .ok()
        .flatten()
}

async fn download(
    client: &Client,
    source: &Source<'_>,
    part: &Path,
    report: &mut impl FnMut(u64),
) -> Result<()> {
    let mut have = fs::metadata(part).map_or(0, |found| found.len());
    if have > source.bytes {
        have = 0;
    }
    if have == source.bytes {
        return Ok(());
    }
    let mut request = client.get(source.url);
    if have > 0 {
        request = request.header(RANGE, format!("bytes={have}-"));
    }
    let mut response = request.send().await.map_err(|_| failed())?;
    match response.status() {
        StatusCode::PARTIAL_CONTENT if have > 0 => {}
        StatusCode::OK => have = 0,
        _ => return Err(failed()),
    }
    let mut file = fs::OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(have == 0)
        .append(have > 0)
        .open(part)
        .map_err(|error| disk(&error))?;
    report(have);
    while let Some(chunk) = response.chunk().await.map_err(|_| failed())? {
        have += chunk.len() as u64;
        if have > source.bytes {
            return Err(failed());
        }
        file.write_all(&chunk).map_err(|error| disk(&error))?;
        report(have);
    }
    file.sync_all().map_err(|error| disk(&error))?;
    if have == source.bytes {
        Ok(())
    } else {
        Err(failed())
    }
}

fn failed() -> AppError {
    AppError::new(ErrorCode::DownloadFailed, "O download não terminou.")
        .hint("Confira a internet e tente de novo. Ele continua de onde parou.")
}

fn disk(error: &io::Error) -> AppError {
    let message = if error.kind() == io::ErrorKind::StorageFull {
        "Faltou espaço em disco."
    } else {
        "Não foi possível gravar o arquivo baixado."
    };
    AppError::new(ErrorCode::Storage, message)
        .hint("Verifique o espaço livre no disco do Windows e tente de novo.")
}
