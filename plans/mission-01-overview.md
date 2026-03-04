# Mission 01 Overview: Core Domain Foundation

## What You're Building

```mermaid
graph LR
    subgraph "New Files to Create"
        RE[run/<br/>Run Entity (data + getters)<br/>RunId<br/>RunStatus]
        SM[run/state_machine.rs<br/>RunStateTransition service]
        EV[event.rs update<br/>RunEvent enum<br/>RunEventEnvelope<br/>LlmAction]
        ER[error.rs<br/>DomainError<br/>Display impl]
    end
    
    subgraph "Existing Files"
        C[conversation.rs<br/>Conversation<br/>ConversationId]
        T[turn.rs<br/>Turn<br/>TurnId]
    end
    
    RE --> C
    RE --> T
    SM --> RE
    SM --> ER
    RE --> ER
    EV --> RE
    
    style RE fill:#a8e6cf
    style EV fill:#a8e6cf
    style ER fill:#a8e6cf
    style C fill:#ffd3b6
    style T fill:#ffd3b6
```

## Files You'll Create/Modify

| File | What's Inside | Lines of Code | Complexity |
|------|---------------|---------------|------------|
| [`crates/agent_core/src/domain/run/`](../crates/agent_core/src/domain/run/) | `Run` entity (`entity.rs`), `RunId` (`id.rs`), `RunStatus` (`status.rs`) | ~150 | ⭐⭐ |
| `crates/agent_core/src/domain/run/state_machine.rs` | `RunStateTransition` domain service (pure transitions, planned) | ~120 | ⭐⭐ |
| [`crates/agent_core/src/domain/event.rs`](../crates/agent_core/src/domain/event.rs) | `RunEvent` enum, `RunEventEnvelope`, `LlmAction` | ~100 | ⭐ |
| [`crates/agent_core/src/domain/error.rs`](../crates/agent_core/src/domain/error.rs) | `DomainError`, trait impls | ~50 | ⭐ |
| [`crates/agent_core/src/domain/mod.rs`](../crates/agent_core/src/domain/mod.rs) | Module exports | ~15 | ⭐ |

**Total**: ~315 lines of code, achievable in a few hours to one day.

## Learning Focus

### Primary Rust Concepts
1. **Type System** - Newtypes, enums with data, strong typing
2. **Error Handling** - Custom errors, Result type, pattern matching
3. **State Machines** - Modeling valid transitions with types
4. **Testing** - Unit tests, assertions, test organization
5. **Clean Architecture** - Pure domain, invariant enforcement

### Secondary Skills
- Derive macros and trait implementation
- Ownership and borrowing patterns
- API design with encapsulation
- Documentation and code organization

## Implementation Sequence

```mermaid
flowchart TD
    Start([Start Mission 01]) --> Step1[1. Create error.rs<br/>DomainError types]
    Step1 --> Step2[2. Implement run/<br/>RunId + RunStatus + Run entity]
    Step2 --> Step3[3. Implement run/state_machine.rs<br/>RunStateTransition service]
    Step3 --> Step4[4. Write transition tests]
    Step4 --> Step5[5. Update event.rs<br/>RunEvent + Envelope]
    Step5 --> Step6[6. Write Event tests]
    Step6 --> Step7[7. Update mod.rs<br/>exports]
    Step8 --> Verify{Run cargo test<br/>+ clippy}
    Verify -->|Pass| Done([Mission Complete! ✅])
    Verify -->|Fail| Fix[Fix issues]
    Fix --> Verify
    
    style Start fill:#e1f5ff
    style Done fill:#a8e6cf
    style Verify fill:#fff9c4
```

## Quick Start Checklist

```markdown
### Setup
- [ ] Read [`plans/mission-01-domain-core.md`](mission-01-domain-core.md) - Full mission details
- [ ] Read [`plans/rust-patterns-reference.md`](rust-patterns-reference.md) - Rust patterns guide
- [ ] Ensure `cargo build` works in current state

### Implementation Order
- [ ] Task 1: Create [`error.rs`](../crates/agent_core/src/domain/error.rs) with `DomainError` enum
- [ ] Task 2: Implement [`run/`](../crates/agent_core/src/domain/run/) module (`id.rs`, `status.rs`, `entity.rs`)
- [ ] Task 3: Implement `RunStateTransition` in `crates/agent_core/src/domain/run/state_machine.rs` (pure transitions)
- [ ] Task 4: Write unit tests for transitions (happy path + error cases)
- [ ] Task 6: Update [`event.rs`](../crates/agent_core/src/domain/event.rs) with `RunEvent` enum and `RunEventEnvelope`
- [ ] Task 7: Write unit tests for events
- [ ] Task 8: Update [`mod.rs`](../crates/agent_core/src/domain/mod.rs) with exports

### Verification
- [ ] `cargo fmt` - Format code
- [ ] `cargo clippy -- -D warnings` - No warnings
- [ ] `cargo test --package agent_core` - All tests pass
- [ ] `cargo doc --package agent_core` - Documentation builds
```

## Expected Output

After completing Mission 01, you'll have:

### ✅ Working Code
- Fully functional `Run` entity with state machine implemented via `RunStateTransition`
- Complete event type system
- Custom domain errors
- Comprehensive test coverage

### ✅ Skills Gained
- Confidence with Rust type system
- Understanding of error handling patterns
- Experience writing unit tests
- Practice with clean architecture principles

### ✅ Foundation for Next Steps
- Ready to build projection layer (Mission 02)
- Ready to define application traits (Mission 03)
- Ready to implement storage adapters (Mission 04)

## Time Estimate

| Activity | Estimated Time |
|----------|---------------|
| Reading documentation | 30 min |
| Implementing types & structs | 1-2 hours |
| Writing tests | 1-2 hours |
| Debugging & fixing issues | 30-60 min |
| **Total** | **3-6 hours** |

*Note: First time with Rust might take longer - that's expected and valuable learning!*

## Success Metrics

You'll know you're done when:

1. ✅ `cargo test` shows all tests passing
2. ✅ `cargo clippy -- -D warnings` has zero warnings
3. ✅ You can explain the state machine transitions
4. ✅ You understand why timestamps are "metadata only"
5. ✅ You can create a `Run`, transition through states, and handle errors

## Getting Help

If you get stuck:

1. **Read compiler errors carefully** - Rust's compiler is excellent at explaining issues
2. **Check [`plans/rust-patterns-reference.md`](rust-patterns-reference.md)** - Common patterns and examples
3. **Run `cargo check`** - Faster than full build for finding issues
4. **Look at existing code** - See how `Turn` and `Conversation` are structured:
   - `crates/agent_core/src/domain/turn/`
   - `crates/agent_core/src/domain/conversation/`
5. **Use `cargo doc --open`** - Read standard library documentation

## Next Mission Preview

After Mission 01, Mission 02 will focus on:
- Building event projection logic
- Reconstructing state from event streams
- Implementing deterministic replay
- Understanding event sourcing patterns

But first, let's nail the fundamentals! 🚀

## Reference Documents

- 📋 **Mission Details**: [`plans/mission-01-domain-core.md`](mission-01-domain-core.md)
- 📚 **Rust Patterns**: [`plans/rust-patterns-reference.md`](rust-patterns-reference.md)
- 🏗️ **Architecture**: [`docs/architecture.md`](../docs/architecture.md)
- 📖 **Domain Model**: [`docs/domain-model.md`](../docs/domain-model.md)
- 🗺️ **Project Plan**: [`docs/project_plan.md`](../docs/project_plan.md)
