use crate::domain::conversation::id::ConversationId;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Conversation {
    title: Option<String>,
    id: ConversationId,
    created_at: DateTime<Utc>,
}

impl Conversation {
    pub fn new(id: ConversationId, created_at: DateTime<Utc>) -> Self {
        Conversation {
            title: None,
            id,
            created_at,
        }
    }
}
