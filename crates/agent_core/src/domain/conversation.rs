use crate::domain::turn::TurnId;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ConversationId(Uuid);

impl ConversationId {
    pub fn into_uuid(self) -> Uuid {
        self.0
    }
}

impl From<Uuid> for ConversationId {
    fn from(value: Uuid) -> Self {
        ConversationId(value)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Conversation {
    title: Option<String>,
    id: ConversationId,
    created_at: DateTime<Utc>,
    root_turn_id: Option<TurnId>,
}

impl Conversation {
    pub fn new(
        id: ConversationId,
        root_turn_id: Option<TurnId>,
        created_at: DateTime<Utc>,
    ) -> Self {
        Conversation {
            title: None,
            id,
            created_at,
            root_turn_id,
        }
    }
}
