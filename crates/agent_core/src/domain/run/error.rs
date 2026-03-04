use crate::domain::run::status::RunStatus;
use thiserror::Error;

/// Errors specific to the Run domain.
#[derive(Error, Debug, Clone, PartialEq, Eq)]
pub enum RunError {
    /// A requested state transition is not allowed by the Run lifecycle rules.
    #[error("Invalid transition from {from:?} to {to:?}")]
    InvalidStateTransition { from: RunStatus, to: RunStatus },

    /// The current `Run` instance violates invariants (e.g. timestamps missing for a given state).
    #[error("Invalid run state: {reason}")]
    InvalidRunState { reason: String },
}
