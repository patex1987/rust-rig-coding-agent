use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Strongly typed identifier for a `Run`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct RunId(Uuid);

impl RunId {
    pub fn into_uuid(self) -> Uuid {
        self.0
    }
}

impl From<Uuid> for RunId {
    fn from(value: Uuid) -> Self {
        RunId(value)
    }
}
