use crate::domain::run::{Run, RunError, RunStatus};

pub trait RunTransitionPolicy {
    fn validate_transition(&self, from: &Run, to: RunStatus) -> Result<(), RunError>;
}

pub struct DefaultRunTransitionPolicy;

impl RunTransitionPolicy for DefaultRunTransitionPolicy {
    fn validate_transition(&self, from: &Run, to: RunStatus) -> Result<(), RunError> {
        if from.status == to {
            return Ok(());
        }

        match (from.status, to) {
            (RunStatus::Created, RunStatus::Enqueued) => Ok(()),
            (RunStatus::Created, RunStatus::Cancelled) => Ok(()),

            (RunStatus::Enqueued, RunStatus::Running) => Ok(()),
            (RunStatus::Enqueued, RunStatus::Cancelled) => Ok(()),

            (RunStatus::Running, RunStatus::Succeeded) => Ok(()),
            (RunStatus::Running, RunStatus::Failed) => Ok(()),
            (RunStatus::Running, RunStatus::Cancelled) => Ok(()),
            (RunStatus::Running, RunStatus::TimedOut) => Ok(()),

            (RunStatus::TimedOut, RunStatus::Retrying) => Ok(()),
            (RunStatus::Retrying, RunStatus::Enqueued) => Ok(()),

            _ => Err(RunError::InvalidStateTransition {
                from: from.status,
                to,
            }),
        }
    }
}
