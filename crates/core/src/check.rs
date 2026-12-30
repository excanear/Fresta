//! The result of verifying one component, in words the user can act on.

use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CheckState {
    /// Verified just now.
    Ready,
    /// Something to fix here.
    Attention,
    /// Cannot be verified until another component is ready.
    Blocked,
}

/// What the interface may offer. Each maps to one typed command or page.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Action {
    StartDocker,
    StartOllama,
    /// Opens the assistant that installs what is missing.
    Install,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Check {
    pub state: CheckState,
    pub detail: String,
    pub hint: Option<String>,
    pub action: Option<Action>,
}

impl Check {
    fn new(state: CheckState, detail: impl Into<String>) -> Self {
        Self {
            state,
            detail: detail.into(),
            hint: None,
            action: None,
        }
    }

    pub fn ready(detail: impl Into<String>) -> Self {
        Self::new(CheckState::Ready, detail)
    }

    pub fn attention(detail: impl Into<String>) -> Self {
        Self::new(CheckState::Attention, detail)
    }

    pub fn blocked(detail: impl Into<String>) -> Self {
        Self::new(CheckState::Blocked, detail)
    }

    #[must_use]
    pub fn hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = Some(hint.into());
        self
    }

    #[must_use]
    pub fn action(mut self, action: Action) -> Self {
        self.action = Some(action);
        self
    }

    pub fn is_ready(&self) -> bool {
        self.state == CheckState::Ready
    }
}
