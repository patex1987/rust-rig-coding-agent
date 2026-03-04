# 🚀 START HERE - Mission 01

> **Goal**: Build core domain types for the agent execution model  
> **Time**: 3-6 hours  
> **Difficulty**: Beginner-friendly with Rust fundamentals

## Quick Start (5 minutes)

1. **Read this file** (you are here!)
2. **Skim** [`mission-01-overview.md`](mission-01-overview.md) - Visual overview
3. **Reference while coding** [`rust-patterns-reference.md`](rust-patterns-reference.md) - Copy-paste examples
4. **Check details as needed** [`mission-01-domain-core.md`](mission-01-domain-core.md) - Full specifications

## What You're Building Today

You will implement and test the core domain types for the agent execution model.

**Important design note (Clean Architecture):** the `Run` entity should be a pure data structure (constructor + getters). State transition logic lives in a *domain service* that returns a new `Run` instead of mutating the existing one.

Expected changes are centered around these domain modules:

```
crates/agent_core/src/domain/
├── error.rs                 ← Domain-wide error types (may already exist)
├── event.rs                 ← RunEvent + envelope
├── run/                     ← Run domain module
│   ├── entity.rs            ← Run entity (data + getters only)
│   ├── id.rs                ← RunId newtype
│   ├── status.rs            ← RunStatus enum
│   ├── error.rs             ← Run-scoped errors (if needed)
│   ├── state_machine.rs     ← Create/Update: RunStateTransition service (planned)
│   └── mod.rs               ← Exports
└── mod.rs                   ← Re-exports for convenience
```

## The 30-Second Version

1. Ensure domain error types cover invariant violations and invalid transitions
2. Implement `Run` as a pure entity + implement transitions in `RunStateTransition`
3. Update events with `RunEvent` + `RunEventEnvelope`
4. Write tests for everything
5. Run `cargo test` and fix until green ✅

## Step-by-Step Implementation

### Step 1: Create / Verify Error Types (15 min)

Create or update [`crates/agent_core/src/domain/error.rs`](../crates/agent_core/src/domain/error.rs) to include transition and invariant errors (see full list in [`mission-01-domain-core.md`](mission-01-domain-core.md)).

```rust
#[derive(Debug, Clone, PartialEq)]
pub enum DomainError {
    InvalidStateTransition {
        from: String,  // Use String for RunStatus repr for now
        to: String,
        reason: String,
    },
    InvariantViolation {
        entity: String,
        rule: String,
    },
}

impl std::fmt::Display for DomainError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DomainError::InvalidStateTransition { from, to, reason } => {
                write!(f, "Invalid transition from {} to {}: {}", from, to, reason)
            }
            DomainError::InvariantViolation { entity, rule } => {
                write!(f, "Invariant violation in {}: {}", entity, rule)
            }
        }
    }
}

impl std::error::Error for DomainError {}
```

✅ **Verify**: `cargo check --package agent_core`

### Step 2: Implement Run Types (30 min)

Work in the `run/` module:

- [`crates/agent_core/src/domain/run/id.rs`](../crates/agent_core/src/domain/run/id.rs:1): `RunId`
- [`crates/agent_core/src/domain/run/status.rs`](../crates/agent_core/src/domain/run/status.rs:1): `RunStatus`
- [`crates/agent_core/src/domain/run/entity.rs`](../crates/agent_core/src/domain/run/entity.rs:1): `Run` entity (constructor + getters only)

```rust
use uuid::Uuid;
use chrono::{DateTime, Utc};
use serde::{Serialize, Deserialize};
use crate::domain::{ConversationId, TurnId};
use crate::domain::error::DomainError;

// 1. RunId newtype
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct RunId(Uuid);

impl RunId {
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }
}

// 2. RunStatus enum
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RunStatus {
    Pending,
    Running,
    CancelRequested,
    Succeeded,
    Failed,
    Cancelled,
}

// 3. Run struct
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Run {
    id: RunId,
    conversation_id: ConversationId,
    target_turn_id: TurnId,
    status: RunStatus,
    started_at: Option<DateTime<Utc>>,
    finished_at: Option<DateTime<Utc>>,
}

// State transitions live in a domain service (see Step 3).
```

✅ **Verify**: `cargo check --package agent_core`

💡 **Hint**: Use the service pattern: transitions take `&Run` and return `Result<Run, DomainError>`.

### Step 3: Implement RunStateTransition (45 min)

Create/update `crates/agent_core/src/domain/run/state_machine.rs` with:

- `pub struct RunStateTransition;`
- pure transition functions:
  - `start(run: &Run) -> Result<Run, DomainError>`
  - `request_cancel(run: &Run) -> Result<Run, DomainError>`
  - `mark_succeeded(run: &Run) -> Result<Run, DomainError>`
  - `mark_failed(run: &Run) -> Result<Run, DomainError>`
  - `confirm_cancelled(run: &Run) -> Result<Run, DomainError>`

Each transition validates the current status and returns a new `Run` (clone + field updates), without mutating the input.

✅ **Verify**: `cargo check --package agent_core`

### Step 4: Add Tests (45 min)

Add tests next to the transition logic (recommended: in `crates/agent_core/src/domain/run/state_machine.rs`).

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_run_is_pending() {
        let run = Run::new(
            RunId::new(),
            ConversationId::new(),
            TurnId::new(),
        );
        
        assert_eq!(run.status(), RunStatus::Pending);
        assert!(run.started_at().is_none());
        assert!(run.finished_at().is_none());
    }
    
    #[test]
    fn can_start_pending_run() {
        let run = Run::new(RunId::new(), ConversationId::new(), TurnId::new());
        let run = RunStateTransition::start(&run).unwrap();

        assert_eq!(run.status(), RunStatus::Running);
        assert!(run.started_at().is_some());
    }
    
    // Add more tests! See mission-01-domain-core.md for full list
}
```

✅ **Verify**: `cargo test --package agent_core`

### Step 5: Update Events (30 min)

Replace content in `crates/agent_core/src/domain/event.rs`:

```rust
use serde::{Serialize, Deserialize};
use chrono::{DateTime, Utc};
use crate::domain::run::{RunId, RunStatus};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum LlmAction {
    ExecuteTool { tool_name: String },
    Finish { content: String },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum RunEvent {
    RunStarted,
    LlmStepProposed {
        step_index: u32,
        model_config: String,
        chosen_action: LlmAction,
    },
    ToolCallPlanned {
        tool_call_idx: u32,
        tool_name: String,
        tool_input: String,
    },
    ToolCallSucceeded {
        tool_call_idx: u32,
        output: String,
    },
    ToolCallFailed {
        tool_call_idx: u32,
        error_message: String,
    },
    AssistantContentProduced {
        content: String,
    },
    CheckpointReached {
        checkpoint_id: String,
    },
    CancellationRequested,
    RunFinished {
        final_status: RunStatus,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunEventEnvelope {
    run_id: RunId,
    seq: u64,
    timestamp: DateTime<Utc>,
    event: RunEvent,
}

impl RunEventEnvelope {
    pub fn new(run_id: RunId, seq: u64, event: RunEvent) -> Self {
        Self {
            run_id,
            seq,
            timestamp: Utc::now(),
            event,
        }
    }
    
    pub fn run_id(&self) -> RunId { self.run_id }
    pub fn seq(&self) -> u64 { self.seq }
    pub fn event(&self) -> &RunEvent { &self.event }
}
```

✅ **Verify**: `cargo check --package agent_core`

### Step 6: Update Module Exports (5 min)

Update [`crates/agent_core/src/domain/mod.rs`](../crates/agent_core/src/domain/mod.rs) and [`crates/agent_core/src/domain/run/mod.rs`](../crates/agent_core/src/domain/run/mod.rs) to re-export the new service type.

```rust
pub mod conversation;
pub mod turn;
pub mod run;
pub mod event;
pub mod error;

// Re-exports for convenience
pub use conversation::{Conversation, ConversationId};
pub use turn::{Turn, TurnId, TurnRole};
pub use run::{Run, RunId, RunStatus};
pub use event::{RunEvent, RunEventEnvelope, LlmAction};
pub use error::DomainError;
```

✅ **Verify**: `cargo check --package agent_core`

### Step 7: Final Verification (10 min)

Run all quality checks:

```bash
# Format
cargo fmt

# Lint
cargo clippy -- -D warnings

# Test
cargo test --package agent_core

# Documentation
cargo doc --package agent_core --no-deps
```

All should pass! ✅

## When You're Stuck

1. **Compiler errors**: Read them carefully - they tell you exactly what's wrong
2. **Pattern questions**: Check [`rust-patterns-reference.md`](rust-patterns-reference.md)
3. **Architecture questions**: Check [`mission-01-domain-core.md`](mission-01-domain-core.md)
4. **State machine questions**: See the diagram in [`mission-01-domain-core.md`](mission-01-domain-core.md)

## Done? Here's What You Built! 🎉

- ✅ Strongly-typed domain entities
- ✅ State machine with compile-time safety
- ✅ Comprehensive event model
- ✅ Custom error handling
- ✅ Complete test coverage
- ✅ Pure, zero-dependency domain layer

## Next Steps

After Mission 01:
- **Mission 02**: Build projection logic (reconstruct state from events)
- **Mission 03**: Define application layer traits
- **Mission 04**: Implement in-memory storage

But first, celebrate! You've built the foundation of an event-sourced system in Rust! 🚀

---

**Ready to code?** Switch to Code mode and start with Step 1!
