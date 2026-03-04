use crate::domain::run::id::RunId;
use crate::domain::run::status::RunStatus;

pub struct Run {
    pub id: RunId,
    pub status: RunStatus,
}
