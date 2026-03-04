use crate::domain::run::transition_policy::RunTransitionPolicy;
use crate::domain::run::{Run, RunError, RunStatus};

/// Use case for transitioning a Run to a new status.
///
/// This service orchestrates the validation and execution of a run status transition.
/// TODO: once we have a run orchestrator service, this can be omitted and the policy called directly
pub struct RunTransitionService;

impl RunTransitionService {
    /// Executes a transition of the given run to a new status.
    ///
    /// # Arguments
    ///
    /// * `run` - The run to transition (will be mutated if successful)
    /// * `new_status` - The target status
    /// * `policy` - The transition policy to validate the transition
    ///
    /// # Returns
    ///
    /// Returns `Ok(())` if the transition is valid and executed, or `Err(RunError)` if invalid.
    pub fn execute(
        run: &mut Run,
        new_status: RunStatus,
        policy: Box<dyn RunTransitionPolicy>,
    ) -> Result<(), RunError> {
        policy.validate_transition(run, new_status)?;
        run.status = new_status;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::run::id::RunId;
    use crate::domain::run::transition_policy::DefaultRunTransitionPolicy;
    use uuid::Uuid;

    #[test]
    fn test_valid_transition() {
        let mut run = Run {
            id: RunId::from(Uuid::new_v4()),
            status: RunStatus::Created,
        };

        let policy = Box::new(DefaultRunTransitionPolicy);
        let result = RunTransitionService::execute(&mut run, RunStatus::Enqueued, policy);

        assert!(result.is_ok());
        assert_eq!(run.status, RunStatus::Enqueued);
    }

    #[test]
    fn test_invalid_transition() {
        let mut run = Run {
            id: RunId::from(Uuid::new_v4()),
            status: RunStatus::Succeeded,
        };

        let policy = Box::new(DefaultRunTransitionPolicy);
        let result = RunTransitionService::execute(&mut run, RunStatus::Running, policy);

        assert!(result.is_err());
        assert_eq!(run.status, RunStatus::Succeeded); // Status should not change
    }

    #[test]
    fn test_same_status_transition() {
        let mut run = Run {
            id: RunId::from(Uuid::new_v4()),
            status: RunStatus::Running,
        };

        let policy = Box::new(DefaultRunTransitionPolicy);
        let result = RunTransitionService::execute(&mut run, RunStatus::Running, policy);

        assert!(result.is_ok());
        assert_eq!(run.status, RunStatus::Running);
    }
}
