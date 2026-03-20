use uuid::Uuid;
use crate::domain::event::Event;
use crate::domain::run::{Run, RunError, RunId, RunStatus};

pub struct RunOrchestratorService;

impl RunOrchestratorService {
    fn create_run() -> Result<Run, RunError> {
        // TODO: push to the run intake store
        let created_run = Run::new(RunId::from(Uuid::new_v4()), RunStatus::Created);
        Ok(created_run)
    }

    fn get_run() -> Result<Run, RunError> {
        ...
    }

    fn cancel_run() -> Result<bool, RunError> {
        ...
    }

    fn list_events() -> Result<Vec<Event>, RunError> {
        ...
    }
}