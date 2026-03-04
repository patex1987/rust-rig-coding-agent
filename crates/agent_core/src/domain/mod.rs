//! Domain layer (clean architecture).
//!
//! Rules of thumb:
//! - Domain types are deterministic and side-effect free.
//! - Do not generate IDs, timestamps, randomness, or perform IO in this module.
//! - Instead, pass those values in from the application/use-case layer.
//!
//! Example (application layer pseudocode):
//! ```rust,ignore
//! let id = turn_id_generator.next_turn_id();
//! let now = clock.now();
//! let turn = Turn::new_assistant(id, conversation_id, parent_id, content, run_id, now);
//! ```
pub mod conversation;
pub mod error;
pub mod event;
pub mod run;
pub mod turn;

// Re-exports for convenience
pub use error::DomainError;
