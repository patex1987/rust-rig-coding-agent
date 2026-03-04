use serde::{Deserialize, Serialize};

///
///     CREATED
///         Run record exists
///         Not yet visible to workers
///         Used for validation / idempotency
///         Very short-lived
///     ENQUEUED
///         Run is eligible for workers
///         No worker owns it yet
///         Safe to retry enqueue
///     RUNNING
///         Worker has claimed run
///         Lease / heartbeat active
///         Progress events allowed
///     SUCCEEDED
///         Terminal
///         Result available
///         Immutable
///     FAILED
///         Terminal
///         Error recorded
///         Retry possible (new attempt)
///     CANCELLED
///         Terminal
///         User/system decision
///         No retry unless explicitly requeued
///         This does not mean execution has stopped.
///         It means execution is no longer allowed to make progress.
///     TIMED_OUT
///         Terminal (or transitional to RETRYING)
///         Worker lost lease
///         Treated differently from FAILED
///     RETRYING
///
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RunStatus {
    Created,
    Enqueued,
    Running,
    // TODO: i don't think cancel requested should be a separate state, it should be just a flag
    CancelRequested,
    Succeeded,
    Failed,
    Cancelled,
    TimedOut,
    Retrying,
}
