# Clean Architecture

You are working in a Rust service that **must follow clean architecture**.

## Core rules

### Pure domain layer

- Code under any `domain` module represents the core business logic.
- Domain modules must be completely pure and independent:
  - No dependencies on frameworks, IO, databases, HTTP, logging, configuration, environment, or other outer concerns.
  - No imports from `infrastructure`, adapters, or other outer layers.
  - Only depend on the Rust standard library and other pure, generic utilities.
- Side effects (network, filesystem, time, randomness, etc.) must **not** occur in the domain layer.

### Layered architecture and visibility

- Conceptual layers (from inner to outer):
  - **Domain**: entities, value objects, domain services, domain events.
  - **Application / use cases**: orchestrate domain objects and define input/output ports.
  - **Adapters / interfaces**: CLI, HTTP handlers, presenters, gateways, etc.
  - **Infrastructure**: DB implementations, external services, frameworks, IO.
- **Dependency rule**: dependencies must always point **inward**, toward more abstract layers:
  - Outer layers may depend on inner layers.
  - Inner layers must not depend on outer layers.
- In practice, the current layer should only "see" the next inner layer:
  - A layer may depend on domain and, if applicable, the immediately inner layer it orchestrates.
  - It must not reach across multiple layers or depend on concrete details from outer layers.

### Depend on traits/abstractions, not concretes

- Cross-layer communication should go through traits (interfaces), not concrete structs:
  - Define repository and gateway traits in the inner (more abstract) layer, typically in `domain` or application/use-case modules.
  - Implement those traits in outer layers (e.g., `infrastructure`, adapters).
- Inner layers should only know these traits/ports, never the concrete implementation types.
- Avoid direct dependencies on concrete types from outer layers:
  - Example: a domain service should depend on a trait like `ConversationRepository`, not on `PostgresConversationRepository`.

## How to apply in this service

### When adding features

1. Express business rules and invariants in the domain layer using pure functions, structs, and enums.
2. Define use cases that orchestrate domain behavior; they should be easily testable in isolation.
3. Connect use cases to concrete infrastructure and adapters via trait implementations.

### When modifying existing code

- If a domain module depends on infrastructure or performs IO, refactor to move those concerns outward.
- If a layer depends directly on concrete types from another layer, introduce a trait in the appropriate inner layer and depend on that instead.

### Rust-specific guidance

- Favor small, focused traits in the domain and application layers to model behavior at boundaries.
- Keep `impl` blocks that touch external systems (DB clients, HTTP clients, etc.) in infrastructure/adapters, behind domain/application traits.
- Prefer passing traits as generics or `dyn` trait objects into services/use cases rather than constructing concrete infrastructure types inside them.

## Checklist

Always ensure that any new or modified code respects:

- **Pure domains** with no outward dependencies or side effects.
- **Layered architecture** with dependencies pointing only inward.
- **Dependency on traits/abstractions** instead of concrete implementations wherever reasonably possible.