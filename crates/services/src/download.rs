//! One model download at a time, followed from memory.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use serde::Serialize;
use strix_desktop_core::error::{AppError, ErrorCode, Result};
use tokio::sync::oneshot;

use crate::ollama::Ollama;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DownloadState {
    Running,
    Done,
    Cancelled,
    Failed,
}

/// The current download, or the last one until another starts.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Download {
    pub name: String,
    pub state: DownloadState,
    pub done_bytes: u64,
    /// Zero until Ollama says how much there is.
    pub total_bytes: u64,
    pub error: Option<AppError>,
}

#[derive(Default)]
struct Slot {
    download: Option<Download>,
    cancel: Option<oneshot::Sender<()>>,
}

#[derive(Clone, Default)]
pub struct Downloader(Arc<Mutex<Slot>>);

impl Downloader {
    fn slot(&self) -> MutexGuard<'_, Slot> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn current(&self) -> Option<Download> {
        self.slot().download.clone()
    }

    /// Closing the connection makes Ollama stop and keep what it has.
    pub fn cancel(&self) {
        if let Some(cancel) = self.slot().cancel.take() {
            let _ = cancel.send(());
        }
    }

    fn change(&self, apply: impl FnOnce(&mut Download)) {
        if let Some(download) = self.slot().download.as_mut() {
            apply(download);
        }
    }

    /// `name` must already be checked. Returns as soon as the work begins.
    pub fn start(&self, ollama: Ollama, name: String) -> Result<()> {
        let mut slot = self.slot();
        if slot
            .download
            .as_ref()
            .is_some_and(|download| download.state == DownloadState::Running)
        {
            return Err(AppError::new(
                ErrorCode::Busy,
                "Já existe um download em andamento.",
            ));
        }
        let (cancel, cancelled) = oneshot::channel();
        *slot = Slot {
            download: Some(Download {
                name: name.clone(),
                state: DownloadState::Running,
                done_bytes: 0,
                total_bytes: 0,
                error: None,
            }),
            cancel: Some(cancel),
        };
        drop(slot);
        let this = self.clone();
        tokio::spawn(async move {
            let progress = this.clone();
            let pull = ollama.pull(&name, move |done, total| {
                progress.change(|download| {
                    download.done_bytes = done;
                    download.total_bytes = total;
                });
            });
            let (state, error) = tokio::select! {
                result = pull => match result {
                    Ok(()) => (DownloadState::Done, None),
                    Err(error) => (DownloadState::Failed, Some(error)),
                },
                _ = cancelled => (DownloadState::Cancelled, None),
            };
            this.change(|download| {
                download.state = state;
                download.error = error;
            });
        });
        Ok(())
    }
}
