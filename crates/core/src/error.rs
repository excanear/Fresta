use serde::Serialize;

/// Stable identifiers the interface can branch on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ErrorCode {
    InvalidAddress,
    PublicAddress,
    AddressNotFound,
    Unreachable,
    Timeout,
    UnexpectedResponse,
    ModelNotFound,
    ModelUnsuitable,
    Storage,
    ComputerUnreadable,
    NotInstalled,
    UnknownDistribution,
    StartFailed,
    InvalidTarget,
    NotAuthorized,
    Busy,
    NotReady,
    ModelLoadFailed,
    EvaluationFailed,
    UnknownEvaluation,
    Cancelled,
    InvalidModelName,
    InvalidKey,
    InvalidBudget,
    DownloadFailed,
    NothingToExport,
    ExportFailed,
    UntrustedFile,
    InstallFailed,
}

/// An error a person can act on. Raw technical detail never goes in `message`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, thiserror::Error)]
#[error("{message}")]
pub struct AppError {
    pub code: ErrorCode,
    pub message: String,
    pub hint: Option<String>,
}

impl AppError {
    pub fn new(code: ErrorCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            hint: None,
        }
    }

    #[must_use]
    pub fn hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = Some(hint.into());
        self
    }
}

pub type Result<T> = std::result::Result<T, AppError>;
