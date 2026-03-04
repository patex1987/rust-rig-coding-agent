use crate::domain::conversation::error::ConversationError;
use crate::domain::run::error::RunError;
use thiserror::Error;

/// Domain-wide errors (Error composition)
///
/// This enum composes specific errors from different domain modules.
/// - Module level error enums are used within their domains, and they don't need to know about
///   other domain errors
/// - this top level error acts as an aggregator container.
///
///
/// Rule of thumb: be careful with nesting, don't go deeper than 2 levels of modules.
/// Note: don't mix up Domain errors with application level errors (IO, network, ...)
#[derive(Error, Debug)]
pub enum DomainError {
    /// Errors related to the Run lifecycle and state.
    #[error(transparent)]
    Run(#[from] RunError),

    /// Errors related to Conversations.
    #[error(transparent)]
    Conversation(#[from] ConversationError),

    /// Event stream sequencing error (primarily used when applying envelopes / projections).
    /// TODO: move this error elsewhere its not a domain
    #[error("Event sequence error: expected seq {expected}, got {actual}")]
    EventSequenceError { expected: u64, actual: u64 },

    /// A domain invariant was violated.
    #[error("Invariant violation in {entity}: {rule}")]
    InvariantViolation { entity: String, rule: String },
}
