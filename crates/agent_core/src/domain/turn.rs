use crate::domain::conversation::ConversationId;
use crate::domain::run::RunId;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
/// Author of an immutable turn inside a conversation.
pub enum TurnRole {
    User,
    Assistant,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
/// Immutable message node in a conversation tree.
///
/// `parent_turn_id` enables branching for edit/retry scenarios.
pub struct Turn {
    pub id: TurnId,
    pub conversation_id: ConversationId,
    pub parent_turn_id: Option<TurnId>,
    pub content: String,
    pub created_at: DateTime<Utc>,
    pub kind: TurnKind,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "role", rename_all = "snake_case")]
pub enum TurnKind {
    User,
    Assistant { produced_by_run_id: RunId },
}

impl Turn {
    pub fn new_user(
        id: TurnId,
        conversation_id: ConversationId,
        parent_turn_id: Option<TurnId>,
        content: impl Into<String>,
        created_at: DateTime<Utc>,
    ) -> Self {
        Self {
            id,
            conversation_id,
            parent_turn_id,
            content: content.into(),
            created_at,
            kind: TurnKind::User,
        }
    }

    pub fn new_assistant(
        id: TurnId,
        conversation_id: ConversationId,
        parent_turn_id: Option<TurnId>,
        content: impl Into<String>,
        produced_by_run_id: RunId,
        created_at: DateTime<Utc>,
    ) -> Self {
        Self {
            id,
            conversation_id,
            parent_turn_id,
            content: content.into(),
            created_at,
            kind: TurnKind::Assistant { produced_by_run_id },
        }
    }

    pub fn produced_by_run_id(&self) -> Option<RunId> {
        match &self.kind {
            TurnKind::Assistant { produced_by_run_id } => Some(*produced_by_run_id),
            TurnKind::User => None,
        }
    }

    pub fn id(&self) -> TurnId {
        self.id
    }

    pub fn conversation_id(&self) -> ConversationId {
        self.conversation_id
    }

    pub fn role(&self) -> TurnRole {
        match &self.kind {
            TurnKind::User => TurnRole::User,
            TurnKind::Assistant { .. } => TurnRole::Assistant,
        }
    }

    pub fn content(&self) -> &str {
        &self.content
    }

    pub fn parent_turn_id(&self) -> Option<TurnId> {
        self.parent_turn_id
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    #[test]
    fn assistant_turn_exposes_run_id_and_role() {
        let conversation_id = ConversationId::from(Uuid::from_u128(1));
        let turn_id = TurnId::from(Uuid::from_u128(2));
        let run_id = RunId::from(Uuid::from_u128(3));
        let created_at = Utc.timestamp_opt(1_700_000_000, 0).unwrap();

        let turn = Turn::new_assistant(turn_id, conversation_id, None, "hello", run_id, created_at);

        assert_eq!(turn.role(), TurnRole::Assistant);
        assert_eq!(turn.produced_by_run_id(), Some(run_id));
    }

    #[test]
    fn user_turn_has_no_run_id_and_role_is_user() {
        let conversation_id = ConversationId::from(Uuid::from_u128(10));
        let turn_id = TurnId::from(Uuid::from_u128(20));
        let created_at = Utc.timestamp_opt(1_700_000_000, 0).unwrap();

        let turn = Turn::new_user(turn_id, conversation_id, None, "hi", created_at);

        assert_eq!(turn.role(), TurnRole::User);
        assert_eq!(turn.produced_by_run_id(), None);
    }
}
