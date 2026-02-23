# Domain Model

This document defines the domain contract for conversations, turns, and run execution.
Architecture decisions and layering details live in `docs/architecture.md`.

## Conceptual Hierarchy
```text
Conversation
 ├─ Turn (user)
 ├─ Turn (assistant)
 │    └─ Run
 │         ├─ RunEvents
 │         ├─ Checkpoints
 │         ├─ ToolCalls
 │         └─ Cancellation
```

## Entities and Value Objects

### Conversation
- `conversation_id`
- `title`
- `created_at`
- `root_turn_id`

Meaning:
- Long-lived thread for one agent interaction tree.
- Turn ordering is derived from parent references plus timestamps/sequence in read models.
- Persisted as a standalone entity (e.g., `data/conversations/{id}.json`) to support CLI operations like `list`, `show`, and `delete`.

### Turn
- `turn_id`
- `conversation_id`
- `parent_turn_id`
- `role` (`user` or `assistant`)
- `content`
- `created_at`
- `produced_by_run_id` (assistant turns only)

Meaning:
- Immutable message node in a conversation tree.
- Persisted separately (e.g., `data/turns/{id}.json`) to support query operations independent of active runs.

### Run
- `run_id`
- `conversation_id`
- `initiated_by_turn_id` (the user turn that triggered this run—enables 1:Many relationship)
- `target_turn_id` (the assistant turn this run will produce)
- `status`
- `started_at`
- `finished_at`

Meaning:
- One execution attempt that can produce exactly one assistant turn.
- Multiple runs can target the same `target_turn_id` (retries after failures).
- `initiated_by_turn_id` enables querying all runs spawned by a single user turn.
- Supports bidirectional traversal: User Turn → Runs → Assistant Turn, and vice versa.

### RunEventEnvelope
- `run_id`
- `seq` (strictly monotonic per run)
- `timestamp` (Strictly metadata; must never leak into projection logic to ensure determinism)
- `event`

Meaning:
- Canonical execution log for replay, audit, and resume.

## Core Invariants
- **Strict Determinism**: Determinism is guaranteed *only given the persisted event stream*. Any projection or state rebuild must rely entirely on the sequence of events without re-evaluating external IO (like LLMs or Routers).
- **Timestamp Isolation**: Wall-clock timestamps exist only for observability and metadata. They must never dictate business logic or state transitions during replay.
- **Single Writer Enforcement**: Concurrent runs or resumes for the same `run_id` must be prevented via file-locking or a strict single-writer mechanism to prevent `seq` interleaving and JSONL corruption.
- **Immutable Turns**: Turns are immutable after persistence.
- **Turn Lineage**: Assistant turns must reference a producing run. User turns must not reference a producing run.
- **Append-Only Streams**: Run event streams are strictly append-only.
- **Monotonicity**: `seq` is unique and monotonic within a run. Partial tail writes from crashes must be safely ignored.
- **Explicit Checkpointing**: A checkpoint occurs after *every* persisted event append, and specifically immediately before and after any tool execution.
- **Cooperative Cancellation**: Cancellation only occurs at defined checkpoints, never abruptly mid-step.

## Run Lifecycle
```text
Pending -> Running -> (CancelRequested)
                  -> Succeeded
                  -> Failed
                  -> Cancelled
```

Allowed transitions must be enforced in domain/application logic.

## Event Set (V1)
- `RunStarted`
- `LlmStepProposed` (Must contain full context: prompt inputs, model config, tool schema snapshots, and the exact chosen action to prevent LLM drift and explain "why did it do that?")
- `ToolCallPlanned`
- `ToolCallSucceeded`
- `ToolCallFailed`
- `AssistantContentProduced` (Represents the final persisted assistant output; live streaming UI deltas are ephemeral and not persisted here)
- `CheckpointReached`
- `CancellationRequested`
- `RunFinished`

## Idempotency Contract
- Tool effects must be idempotent for key format:
  - `"{run_id}:{tool_call_idx}"`
- **Stable Ordering**: The idempotency key only prevents duplicates if the tool executor strictly guarantees that tool calls are never reordered or renumbered upon a resume.
- Replayed runs must not duplicate external side effects when events already confirm success.

## Tool Safety Model
- **Allow/Deny Lists**: Hard limits on available tool sets per conversation or run.
- **Confirmation Rules**: Critical or sensitive tools require explicit terminal UI confirmation before execution.
- **Redaction**: Sensitive inputs/outputs (like API keys) must be filtered before reaching the append-only event log or the UI.
- **Sandboxing**: Execution environments for tools should be isolated where applicable.
