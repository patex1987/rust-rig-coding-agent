# Rust Rig Agent Project Plan

## Scope
This document is the execution roadmap for delivering the agent from early prototype to a stable CLI product using Ratatui.
Architecture and domain intent are defined in:
- `docs/architecture.md`
- `docs/domain-model.md`

## Guiding Delivery Strategy
- **Strict Determinism**: Determinism is guaranteed *only given the persisted event stream*. Router/LLM calls are non-deterministic external IO; their exact outputs must be persisted. Replay must never contact the LLM.
- Keep run state event-sourced from day one.
- Start with file-backed storage: JSONL for run events, and discrete JSON files for `Conversation` and `Turn` entities to support full CLI operations.
- Keep domain and application layers pure and testable; push IO into infrastructure.
- Build for a rich terminal UX using Ratatui, supporting multiple conversations, pluggable tools (like MCP), and specialized coding skills.

## Current Baseline
- `crates/agent_core` exists with initial model code.
- `crates/cli` exists as a minimal entry point.
- End-to-end run orchestration is not complete yet.

## Workstreams
- `WS1 Domain`: entities, invariants, run state machine, determinism guarantees.
- `WS2 Application`: use cases and orchestration services, checkpointing rules.
- `WS3 Infrastructure`: event store, locking, router, tool runtime, model gateway, safety model.
- `WS4 CLI`: Ratatui UI, REPL, commands, progress streaming UX.
- `WS5 Quality`: tests, linting, CI, observability.

## Phase Plan

### Phase 0: Foundation and Contracts
Goals:
- Lock architecture direction in docs and ADRs.
- Define boundary traits (ports) needed by the application layer.
- Define a strict Tool Safety Model contract.
- Ensure CI runs `cargo fmt`, `cargo clippy -- -D warnings`, and `cargo test`.

Deliverables:
- ADR: Event sourcing + JSONL-first storage for runs, JSON for conversations/turns.
- ADR: Router abstraction, execution contract, and LLM drift prevention.
- ADR: Cancellation, checkpoint definitions, and idempotency policy.
- ADR: Tool Safety Model (allow/deny, confirmation, sandboxing, redaction).
- CI job covering all crates.

Exit criteria:
- Contracts are documented and reviewed.
- CI quality gate is blocking.

### Phase 1: Domain Completion
Goals:
- Finalize conversation/turn/run aggregates and value types.
- Enforce lifecycle transitions and invariants with typed domain errors.
- Define run event schema (including `AssistantContentProduced`) and projection state.
- Define explicit checkpointing rules ("checkpoint after every persisted event append, and before/after tool execution").

Deliverables:
- Domain modules for runs, events, lifecycle transitions.
- Deterministic projection builder from event streams.
- Unit tests for invariants and transition rules.

Exit criteria:
- Domain behavior is 100% deterministic under replay.
- All domain tests pass.

### Phase 2: Application Orchestration
Goals:
- Implement use cases for conversation and run lifecycle.
- Implement execution loop: propose step, plan tool call, execute, checkpoint, finish.
- Implement resumability behavior from partial event streams.

Deliverables:
- Use cases:
  - create/list/get conversation
  - append user turn
  - start/resume/cancel run
  - finalize assistant turn on success
- Application services using trait-based ports only.
- In-memory doubles for deterministic orchestration tests.

Exit criteria:
- End-to-end orchestration passes with in-memory adapters.
- Resume and cancellation flows are test-backed.

### Phase 3: Infrastructure V1
Goals:
- Implement append-only JSONL run event store with fsync/atomic appends.
- Implement discrete JSON file storage for `Conversation` and `Turn` entities.
- Enforce per-run file locking to prevent concurrent writer corruption.
- Implement router adapters and tool runtime with strict idempotency and safety model rules.
- Implement first model gateway integration behind trait port.

Deliverables:
- File event store under `data/runs/`.
- File store for `data/conversations/` and `data/turns/`.
- Router/tool/model adapters wired in composition root.
- Integration tests for filesystem persistence, locking, and recovery.

Exit criteria:
- Crash/restart simulation resumes correctly from persisted events.
- Duplicate tool effects are prevented for completed calls.
- Tool schemas and prompt inputs are fully snapshotted.

### Phase 4: CLI Productization (Ratatui)
Goals:
- Deliver a usable Ratatui-based terminal UI and session commands.
- Support multiple conversations, activating tools (e.g., MCP), and using coding skills.
- Support ephemeral live progress/streaming UX from run events (persisting only final content).
- Expose cancellation controls and recovery commands.

Deliverables:
- TUI/CLI Commands: `new`, `list`, `show`, `resume`, `cancel`, `delete`.
- Interactive TUI mode and non-interactive scriptable mode.
- Implementation of UX streaming deltas that do not leak into deterministic storage.

Exit criteria:
- Typical user journey works fully from the TUI:
  - manage multiple conversations
  - toggle tools and specialized skills
  - send prompts and observe streamed generation
  - cancel/resume gracefully
  - inspect history cleanly

### Phase 5: Hardening and Evolution Hooks
Goals:
- Improve observability and failure diagnostics.
- Add performance safeguards for long conversations.
- Prepare migration path for snapshots/read models.

Deliverables:
- Structured tracing/logging.
- Load and recovery tests.
- Design doc for snapshot + SQLite read-model introduction.

Exit criteria:
- Operational behavior is observable and stable.
- Next-step scalability path is documented with low-risk rollout.

## Milestones
- `M1`: Architecture contracts + domain invariants complete.
- `M2`: Deterministic orchestration with in-memory adapters.
- `M3`: JSON/JSONL persistence + locks + resumability + cancellation in integration tests.
- `M4`: Usable Ratatui CLI workflows for daily operation with tool toggles.
- `M5`: Hardening complete; ready for REST/UI integration.

## Testing Strategy
- Unit tests:
  - domain invariants
  - lifecycle transitions
  - projection determinism
- Application tests:
  - orchestration loop with in-memory ports
  - cancellation checkpoint behavior
  - resume from partial event history
- Infrastructure integration tests:
  - JSONL append/replay with partial tail corruption simulation
  - concurrent locking semantics
  - idempotent tool execution contract
  - router/model adapter behavior with mocks
- CLI smoke tests:
  - command lifecycle and non-zero exit paths

## Risks and Concrete Failure Modes
- **JSONL Corruption**: Crashes can truncate the last line. 
  - *Mitigation*: Replay must ignore partial tail records; use fsync/atomic append strategies.
- **Concurrent Writers**: Two CLI instances resuming the same run can interleave events.
  - *Mitigation*: Implement strict per-run file locking or single-writer enforcement.
- **Idempotency Weakness**: The `"{run_id}:{tool_call_idx}"` key fails if calls are reordered.
  - *Mitigation*: Schema and executor rules must strictly prevent reordering/renumbering on resume; tools must correctly implement the idempotency contract.
- **Timestamp Leakage**: Wall-clock timestamps bleeding into logic breaks deterministic replay.
  - *Mitigation*: Timestamps must be treated purely as metadata; projections cannot use them for decision-making.
- **LLM/Router Drift**: Replays lose context ("why did it do that?") if inputs change.
  - *Mitigation*: `LlmStepProposed` must snapshot prompt inputs, model config, tool schemas, and the exact chosen action.
- **Tool Safety**: Blind execution of tools poses a massive risk to the host.
  - *Mitigation*: Enforce a first-class Tool Safety Model (allow/deny lists, UX confirmation prompts, sandboxing, and redaction).

## Backlog After V1
- Tool batching per LLM step.
- Parallel tool execution with deterministic merge policy.
- Snapshots and compaction.
- SQLite read models for queries.
- REST API crate and frontend UI.