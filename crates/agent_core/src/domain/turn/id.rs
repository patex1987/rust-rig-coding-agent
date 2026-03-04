use serde::{Deserialize, Serialize};
use std::fmt;
use uuid::Uuid;

/// Strongly typed identifier for a `Turn`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct TurnId(Uuid);

impl TurnId {
    pub fn into_uuid(self) -> Uuid {
        self.0
    }
}

impl From<Uuid> for TurnId {
    fn from(value: Uuid) -> Self {
        TurnId(value)
    }
}

impl fmt::Display for TurnId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}
