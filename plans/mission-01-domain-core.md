# Mission 01: Core Domain Entities and Events

## Mission Overview

Build the foundational domain types for the agent runtime: [`Run`](../crates/agent_core/src/domain/run/entity.rs), `RunStateTransition` (planned), [`RunEvent`](../crates/agent_core/src/domain/event.rs), [`RunEventEnvelope`](../crates/agent_core/src/domain/event.rs), and domain-specific error types. This establishes the event-sourced execution model at the heart of the system.

**Goal**: Create a pure, testable domain layer with strong invariants that enforce the execution lifecycle rules defined in [`docs/architecture.md`](../docs/architecture.md) and [`docs/domain-model.md`](../docs/domain-model.md).

**Clean Architecture note:** keep the `Run` entity data-focused. Implement lifecycle transitions in a pure domain service (`RunStateTransition`) that takes `&Run` and returns a new `Run`.

**Duration**: Small and focused - a few hours to one day.

## Learning Objectives

This mission will give you hands-on practice with:

1. **Rust Type System**
   - Strongly-typed IDs using newtype pattern
   - Enum variants with associated data
   - Struct composition and visibility control

2. **Ownership and Borrowing**
   - Designing APIs that expose data safely (getters returning `&str`, `Copy` types, etc.)
   - Understanding when to use `Clone`, `Copy`, and references

3. **Error Handling**
   - Custom error types using enum
   - Result types for fallible operations
   - Domain-specific error variants

4. **State Machines**
   - Modeling valid state transitions
   - Using type system to prevent invalid states

5. **Testing in Rust**
   - Unit test organization with `#[cfg(test)]`
   - Assertion patterns and property-based thinking
   - Testing invariants and edge cases

6. **Clean Architecture in Rust**
   - Pure domain layer with zero external dependencies
   - Domain-driven design patterns
   - Self-documenting types

## Architecture Context

```mermaid
graph TB
    subgraph Domain Layer - Pure Business Logic
        Run[Run Entity]
        Event[RunEvent Enum]
        Envelope[RunEventEnvelope]
        Error[DomainError]
        
        Run --> Error
        Envelope --> Event
        Envelope --> Run
    end
    
    subgraph Already Exists
        Conv[Conversation]
        Turn[Turn]
    end
    
    Conv -.references.-> Turn
    Run -.belongs to.-> Conv
```

## Task Breakdown

### Task 1: Create Run Entity

**Files**:
- [`crates/agent_core/src/domain/run/entity.rs`](../crates/agent_core/src/domain/run/entity.rs)
- [`crates/agent_core/src/domain/run/id.rs`](../crates/agent_core/src/domain/run/id.rs)
- [`crates/agent_core/src/domain/run/status.rs`](../crates/agent_core/src/domain/run/status.rs)

**What to build**:
- `RunId` newtype wrapper around `Uuid`
- `RunStatus` enum with variants: `Pending`, `Running`, `CancelRequested`, `Succeeded`, `Failed`, `Cancelled`
- `Run` struct with fields (data + getters only):
  ```rust
  pub struct Run {
      id: RunId,
      conversation_id: ConversationId,
      target_turn_id: TurnId,
      status: RunStatus,
      started_at: Option<DateTime<Utc>>,
      finished_at: Option<DateTime<Utc>>,
  }
  ```

**State Machine** (business rules):
```mermaid
stateDiagram-v2
    [*] --> Pending
    Pending --> Running: RunStateTransition::start(&Run)
    Running --> CancelRequested: RunStateTransition::request_cancel(&Run)
    Running --> Succeeded: RunStateTransition::mark_succeeded(&Run)
    Running --> Failed: RunStateTransition::mark_failed(&Run)
    CancelRequested --> Cancelled: RunStateTransition::confirm_cancelled(&Run)
    CancelRequested --> Succeeded: RunStateTransition::mark_succeeded(&Run)
    CancelRequested --> Failed: RunStateTransition::mark_failed(&Run)
    Succeeded --> [*]
    Failed --> [*]
    Cancelled --> [*]
```

**Key methods to implement**:
- `new()` - creates Run in `Pending` status
- Getters for all fields

`Run` should not expose mutable transition methods (`&mut self`). Transition logic lives in a domain service (see Task 2).

**Rust concepts practiced**:
- Newtype pattern for `RunId`
- State machine modeling with enums
- Builder pattern (optional)
- `Result<Run, E>` for state transitions (pure functions returning a new value)
- Conditional logic and pattern matching

**Invariants to enforce**:
- Only `Pending` -> `Running` is valid
- Only `Running` or `CancelRequested` -> terminal states
- `started_at` must be `Some` when status is not `Pending`
- `finished_at` must be `Some` for terminal states
- Cannot transition out of terminal states

### Task 2: Implement Run State Machine as a Domain Service

**File**: `crates/agent_core/src/domain/run/state_machine.rs` (planned)

Implement `RunStateTransition` as a pure domain service:

```rust
pub struct RunStateTransition;

impl RunStateTransition {
    pub fn start(run: &Run) -> Result<Run, DomainError> { /* ... */ }
    pub fn request_cancel(run: &Run) -> Result<Run, DomainError> { /* ... */ }
    pub fn mark_succeeded(run: &Run) -> Result<Run, DomainError> { /* ... */ }
    pub fn mark_failed(run: &Run) -> Result<Run, DomainError> { /* ... */ }
    pub fn confirm_cancelled(run: &Run) -> Result<Run, DomainError> { /* ... */ }
}
```

Each method:
- takes `&Run`
- validates the transition based on `RunStatus`
- returns an updated `Run` (typically `run.clone()` with updated fields)
- performs no side effects (no IO)

This keeps entities data-focused and puts business rules in an orchestrating domain service.

### Task 3: Define RunEvent Enum

**File**: `crates/agent_core/src/domain/event.rs`

**What to build**:
Replace the placeholder `Event` enum with complete `RunEvent` enum covering all V1 events from the architecture:

```rust
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum RunEvent {
    RunStarted,
    
    LlmStepProposed {
        step_index: u32,
        prompt_inputs: String,      // Simplified for V1
        model_config: String,        // Simplified for V1
        tool_schema_snapshot: String, // Simplified for V1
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
```

**Additional types needed**:
```rust
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum LlmAction {
    ExecuteTool { tool_name: String },
    Finish { content: String },
}
```

**Rust concepts practiced**:
- Enum variants with named fields
- Nested enums
- Derive macros for common traits
- Serialization readiness

### Task 3:  Create RunEventEnvelope

**File**: `crates/agent_core/src/domain/event.rs` (same file)

**What to build**:
```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunEventEnvelope {
    run_id: RunId,
    seq: u64,
    timestamp: DateTime<Utc>,
    event: RunEvent,
}
```

**Key methods**:
- `new(run_id, seq, event)` - creates envelope with current timestamp
- Getters for all fields
- `with_seq(self, seq) -> Self` - for testing

**Rust concepts practiced**:
- Struct composition
- Encapsulation patterns
- Builder methods

**Invariants to validate**:
- `seq` must be monotonically increasing within a run
- `timestamp` is metadata only (document in comments)

### Task 4: Domain Error Types

**File**: `crates/agent_core/src/domain/error.rs`

**What to build**:
```rust
#[derive(Debug, Clone, PartialEq)]
pub enum DomainError {
    InvalidStateTransition {
        from: RunStatus,
        to: RunStatus,
        reason: String,
    },
    
    InvalidRunState {
        reason: String,
    },
    
    EventSequenceError {
        expected: u64,
        actual: u64,
    },
    
    InvariantViolation {
        entity: String,
        rule: String,
    },
}

impl std::fmt::Display for DomainError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // Implement display for each variant
    }
}

impl std::error::Error for DomainError {}
```

**Rust concepts practiced**:
- Custom error types
- `Display` and `Error` trait implementation
- Error message formatting

### Task 5: Unit Tests for Run Transitions

**File**: `crates/agent_core/src/domain/run/state_machine.rs` (planned, at bottom of file)

**Tests to write**:
```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_run_starts_in_pending_status() { }
    
    #[test]
    fn can_transition_pending_to_running() { }
    
    #[test]
    fn cannot_start_already_running_run() { }
    
    #[test]
    fn can_request_cancel_from_running() { }
    
    #[test]
    fn can_succeed_from_running() { }
    
    #[test]
    fn can_succeed_from_cancel_requested() { }
    
    #[test]
    fn cannot_transition_from_terminal_state() { }
    
    #[test]
    fn started_at_set_when_transitioning_to_running() { }
    
    #[test]
    fn finished_at_set_when_reaching_terminal_state() { }
}
```

**Rust concepts practiced**:
- Test module organization with `#[cfg(test)]`
- Assertion macros: `assert!`, `assert_eq!`, `assert_matches!`
- Testing error cases with `Result`
- Pattern matching on `Result::Err`

### Task 6: Unit Tests for Events

**File**: `crates/agent_core/src/domain/event.rs`

**Tests to write**:
```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn event_envelope_creates_with_correct_fields() { }
    
    #[test]
    fn event_envelope_timestamp_is_metadata_only() { }
    
    #[test]
    fn run_event_variants_are_serializable() { }
    
    #[test]
    fn llm_action_variants_serialize_correctly() { }
}
```

### Task 7: Module Exports and Documentation

**Files to update**:
- [`crates/agent_core/src/domain/run/mod.rs`](../crates/agent_core/src/domain/run/mod.rs) - export `RunStateTransition`
- [`crates/agent_core/src/domain/mod.rs`](../crates/agent_core/src/domain/mod.rs) - export new modules + re-exports
- [`crates/agent_core/src/lib.rs`](../crates/agent_core/src/lib.rs) - may need to expose domain types publicly

**What to add**:
```rust
// In src/domain/mod.rs
pub mod conversation;
pub mod turn;
pub mod run;
pub mod event;
pub mod error;

// Re-export key types for convenience
pub use conversation::{Conversation, ConversationId};
pub use turn::{Turn, TurnId, TurnRole};
pub use run::{Run, RunId, RunStatus};
pub use event::{RunEvent, RunEventEnvelope, LlmAction};
pub use error::DomainError;
```

**Add module-level documentation**:
Each file should have a module doc comment explaining its purpose.

## Acceptance Criteria

### Functional Requirements
- ✅ All `RunStatus` state transitions work correctly via `RunStateTransition`
- ✅ Invalid state transitions return appropriate `DomainError`
- ✅ All V1 `RunEvent` variants are defined
- ✅ `RunEventEnvelope` properly wraps events with sequencing
- ✅ Domain errors implement `Display` and `Error` traits

### Code Quality Requirements
- ✅ All code passes `cargo fmt`
- ✅ All code passes `cargo clippy -- -D warnings`
- ✅ All tests pass with `cargo test`
- ✅ Test coverage includes happy paths and error cases
- ✅ Public APIs are documented with doc comments
- ✅ No `unwrap()` or `expect()` in production code (tests OK)

### Architectural Requirements
- ✅ Domain layer has zero dependencies on infrastructure
- ✅ No I/O operations in domain code
- ✅ All types are properly encapsulated with getters
- ✅ Invariants are enforced at construction and mutation
- ✅ Types are `Serialize + Deserialize` ready for persistence

## How to Verify

Run these commands:

```bash
# Format code
cargo fmt

# Check for issues
cargo clippy -- -D warnings

# Run tests with output
cargo test --package agent_core -- --nocapture

# Run specific test module
cargo test --package agent_core domain::run::tests

# Check documentation builds
cargo doc --package agent_core --no-deps
```

## Rust Learning Checkpoints

After completing this mission, you should be comfortable with:

1. **Type Safety**
   - Creating newtype wrappers for domain IDs
   - Using enums to model states and events
   - Leveraging the type system to prevent invalid states

2. **Error Handling**
   - Creating custom error types
   - Using `Result` for fallible operations
   - Pattern matching on errors

3. **Testing**
   - Writing unit tests in Rust
   - Testing both success and failure cases
   - Using assertions effectively

4. **API Design**
   - Private fields with public getters
   - Builder patterns and fluent APIs
   - Self-documenting function signatures

5. **Traits and Derives**
   - Common derives: `Debug`, `Clone`, `PartialEq`, `Serialize`, `Deserialize`
   - Implementing `Display` and `Error` manually

## Next Steps After Completion

Once this mission is complete, you'll be ready to:

1. **Mission 02**: Build the projection layer that reconstructs state from events
2. **Mission 03**: Define application ports (trait abstractions)
3. **Mission 04**: Implement in-memory storage adapters for testing

## References

- Architecture: [`docs/architecture.md`](../docs/architecture.md:1)
- Domain Model: [`docs/domain-model.md`](../docs/domain-model.md:1)
- Rust Error Handling: [Rust Book Chapter 9](https://doc.rust-lang.org/book/ch09-00-error-handling.html)
- Rust Testing: [Rust Book Chapter 11](https://doc.rust-lang.org/book/ch11-00-testing.html)
- Clean Architecture: [`.ai/rules/clean-architecture.md`](../.ai/rules/clean-architecture.md:1)

## Questions to Consider While Building

1. Why use newtype wrappers like `RunId(Uuid)` instead of just `Uuid`?
2. Why are state transitions methods (`start()`, `mark_succeeded()`) instead of just setting `status` directly?
3. Why is `timestamp` in `RunEventEnvelope` marked as metadata-only?
4. How does the Rust type system help prevent bugs compared to dynamic languages?
5. What's the difference between `#[derive(Clone)]` and implementing `Clone` manually?
