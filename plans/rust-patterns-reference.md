# Rust Patterns Quick Reference

This guide covers the key Rust patterns you'll use in Mission 01.

## Newtype Pattern

**Purpose**: Strong typing, preventing type confusion, zero runtime cost

```rust
// Instead of using Uuid directly everywhere
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct RunId(Uuid);

impl RunId {
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }
    
    // Access inner value if needed (keep private if possible)
    fn inner(&self) -> Uuid {
        self.0
    }
}

// Now RunId and TurnId can't be mixed up!
// This would be a compile error:
// let run_id: RunId = turn_id; // ❌ Type error
```

**Why it's useful**:
- Compile-time safety: `RunId` and `ConversationId` can't be confused
- Self-documenting APIs
- Zero runtime overhead (wrapper is optimized away)

## Enums with Data

**Purpose**: Model variants with associated information

```rust
#[derive(Debug, Clone, PartialEq)]
pub enum RunStatus {
    Pending,
    Running,
    CancelRequested,
    Succeeded,
    Failed,
    Cancelled,
}

// More complex enum with data
#[derive(Debug, Clone)]
pub enum DomainError {
    InvalidStateTransition {
        from: RunStatus,
        to: RunStatus,
        reason: String,
    },
    EventSequenceError {
        expected: u64,
        actual: u64,
    },
}

// Pattern matching to extract data
match error {
    DomainError::InvalidStateTransition { from, to, reason } => {
        println!("Cannot go from {:?} to {:?}: {}", from, to, reason);
    }
    DomainError::EventSequenceError { expected, actual } => {
        println!("Expected seq {}, got {}", expected, actual);
    }
}
```

## Result Type for Fallible Operations

**Purpose**: Explicit error handling, no exceptions

```rust
// Prefer pure transitions via a domain service.
// This keeps entities data-focused and makes transitions composable.

pub struct RunStateTransition;

impl RunStateTransition {
    pub fn start(run: &Run) -> Result<Run, DomainError> {
        match run.status() {
            RunStatus::Pending => {
                let mut new_run = run.clone();
                new_run.status = RunStatus::Running;
                new_run.started_at = Some(Utc::now());
                Ok(new_run)
            }
            current => Err(DomainError::InvalidStateTransition {
                from: current,
                to: RunStatus::Running,
                reason: "Can only start a pending run".to_string(),
            }),
        }
    }
}

// Using the result
let run = Run::new(...);

// Option 1: Match on result
match RunStateTransition::start(&run) {
    Ok(started) => println!("Started successfully: {:?}", started.status()),
    Err(e) => println!("Failed to start: {}", e),
}

// Option 2: Use ? to propagate errors
let started = RunStateTransition::start(&run)?;

// Option 3: Unwrap (only in tests!)
let started = RunStateTransition::start(&run).unwrap();
```

## Struct with Private Fields

**Purpose**: Encapsulation, control access, maintain invariants

```rust
#[derive(Debug, Clone)]
pub struct Run {
    id: RunId,                           // Private field
    conversation_id: ConversationId,     // Private field
    status: RunStatus,                   // Private field
    started_at: Option<DateTime<Utc>>,   // Private field
    finished_at: Option<DateTime<Utc>>,  // Private field
}

impl Run {
    // Constructor - only way to create a valid Run
    pub fn new(
        id: RunId,
        conversation_id: ConversationId,
        target_turn_id: TurnId,
    ) -> Self {
        Self {
            id,
            conversation_id,
            target_turn_id,
            status: RunStatus::Pending,  // Enforces invariant!
            started_at: None,
            finished_at: None,
        }
    }

    // Getters - controlled read access
    pub fn id(&self) -> RunId {
        self.id
    }

    pub fn status(&self) -> RunStatus {
        self.status
    }
}

// State transitions are implemented outside the entity (domain service).
// See `RunStateTransition` above.
```

**Why private fields?**:
- Users can't create invalid states
- You control all mutations
- Can add validation logic later without breaking API

## Option Type for Nullable Values

**Purpose**: No null pointer exceptions, explicit handling

```rust
pub struct Run {
    started_at: Option<DateTime<Utc>>,  // May or may not exist
}

// Setting a value
self.started_at = Some(Utc::now());

// Checking if value exists
if self.started_at.is_some() {
    println!("Run has started");
}

// Extracting the value
match self.started_at {
    Some(time) => println!("Started at: {}", time),
    None => println!("Not started yet"),
}

// Using if let for cleaner code
if let Some(time) = self.started_at {
    println!("Started at: {}", time);
}

// Returning from Option
self.started_at?  // Returns None if started_at is None
```

## Common Derives

**Purpose**: Automatic trait implementations

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct RunId(Uuid);
```

**Commonly used derives**:
- `Debug` - Allows `println!("{:?}", run_id)` and `dbg!(run_id)`
- `Clone` - Allows `.clone()` to duplicate the value
- `Copy` - Allows implicit copying (only for small types)
- `PartialEq` - Allows `==` comparison
- `Eq` - Stricter equality (requires `PartialEq`)
- `Hash` - Allows using in `HashMap`, `HashSet`
- `Serialize, Deserialize` - Serde support for JSON/etc

**Copy vs Clone**:
```rust
// Copy types (small, stack-only)
#[derive(Copy, Clone)]  // Copy requires Clone
struct Point { x: i32, y: i32 }

let p1 = Point { x: 1, y: 2 };
let p2 = p1;  // Implicitly copied, p1 still valid

// Clone types (may have heap data)
#[derive(Clone)]
struct Name(String);

let n1 = Name("Alice".to_string());
let n2 = n1.clone();  // Explicitly cloned
// let n3 = n1;  // Would move, n1 no longer valid
```

## Implementing Display Trait

**Purpose**: Human-readable string representation

```rust
use std::fmt;

impl fmt::Display for DomainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DomainError::InvalidStateTransition { from, to, reason } => {
                write!(
                    f,
                    "Invalid state transition from {:?} to {:?}: {}",
                    from, to, reason
                )
            }
            DomainError::EventSequenceError { expected, actual } => {
                write!(
                    f,
                    "Event sequence error: expected {}, got {}",
                    expected, actual
                )
            }
        }
    }
}

// Now you can:
println!("{}", error);  // Uses Display
println!("{:?}", error);  // Uses Debug
```

## Test Module Organization

**Purpose**: Keep tests close to code, compile only when testing

```rust
// In your main code file (e.g., run.rs)

pub struct Run { /* ... */ }

impl Run { /* ... */ }

// Test module at bottom of file
#[cfg(test)]
mod tests {
    use super::*;  // Import everything from parent module
    
    #[test]
    fn test_new_run_is_pending() {
        let run = Run::new(
            RunId::new(),
            ConversationId::new(),
            TurnId::new(),
        );
        
        assert_eq!(run.status(), RunStatus::Pending);
        assert!(run.started_at().is_none());
    }
    
    #[test]
    fn test_can_start_pending_run() {
        let mut run = Run::new(
            RunId::new(),
            ConversationId::new(),
            TurnId::new(),
        );
        
        let result = run.start();
        
        assert!(result.is_ok());
        assert_eq!(run.status(), RunStatus::Running);
        assert!(run.started_at().is_some());
    }
    
    #[test]
    fn test_cannot_start_already_running() {
        let mut run = Run::new(
            RunId::new(),
            ConversationId::new(),
            TurnId::new(),
        );
        
        run.start().unwrap();
        let result = run.start();
        
        assert!(result.is_err());
        match result {
            Err(DomainError::InvalidStateTransition { .. }) => {
                // Expected error type
            }
            _ => panic!("Expected InvalidStateTransition error"),
        }
    }
}
```

## Common Assertion Patterns

```rust
// Equality
assert_eq!(actual, expected);
assert_ne!(actual, not_expected);

// Boolean conditions
assert!(condition);
assert!(run.started_at().is_some());

// Result success
assert!(result.is_ok());
assert!(result.is_err());

// Unwrapping for tests (panics if wrong)
result.unwrap();
result.expect("Should have succeeded");

// Pattern matching assertions
match result {
    Ok(value) => assert_eq!(value, expected),
    Err(e) => panic!("Unexpected error: {}", e),
}

// Should panic tests
#[test]
#[should_panic(expected = "Invalid transition")]
fn test_panics_correctly() {
    // code that should panic
}
```

## Borrowing Quick Reference

```rust
// Immutable borrow (&)
fn read_run(run: &Run) {
    println!("Status: {:?}", run.status());
    // Can read, cannot modify
}

// Mutable borrow (&mut)
fn modify_run(run: &mut Run) {
    run.start().unwrap();
    // Can read and modify
}

// Taking ownership
fn consume_run(run: Run) {
    // Now owns run, original variable invalid after call
}

// Common pattern: &self for getters, &mut self for setters
impl Run {
    pub fn id(&self) -> RunId {  // Immutable self
        self.id
    }
    
    pub fn start(&mut self) -> Result<(), DomainError> {  // Mutable self
        self.status = RunStatus::Running;
        Ok(())
    }
}
```

## Common Beginner Mistakes

### 1. Forgetting to make struct/fields public

```rust
// ❌ Can't use outside module
struct Run { }

// ✅ Correct
pub struct Run {
    id: RunId,  // Private field - good!
}
```

### 2. Not handling Result

```rust
// ❌ Warning: unused Result
run.start();

// ✅ Correct
run.start()?;  // Or
let _ = run.start();  // Or
run.start().unwrap();  // Only in tests!
```

### 3. Trying to modify through immutable reference

```rust
// ❌ Won't compile
fn broken(run: &Run) {
    run.status = RunStatus::Running;  // Error!
}

// ✅ Correct
fn working(run: &mut Run) {
    run.start().unwrap();
}
```

### 4. Moving value twice

```rust
// ❌ Won't compile
let run = Run::new(...);
consume(run);
consume(run);  // Error: run already moved

// ✅ Correct - clone if needed
let run = Run::new(...);
consume(run.clone());
consume(run);  // Original still valid
```

### 5. String vs &str confusion

```rust
// String - owned, heap-allocated, growable
let owned = String::from("hello");
let owned = "hello".to_string();

// &str - borrowed, string slice, immutable
let borrowed: &str = "hello";
let borrowed: &str = &owned;

// Returning string data from struct
impl Run {
    // ❌ Returning internal String loses ownership
    pub fn error_message(self) -> String {
        self.error  // Consumes self!
    }
    
    // ✅ Return a slice reference
    pub fn error_message(&self) -> &str {
        &self.error
    }
    
    // ✅ Or clone if needed
    pub fn error_message(&self) -> String {
        self.error.clone()
    }
}
```

## Tips for This Mission

1. **Start with types, then behavior**
   - Define structs and enums first
   - Add derives
   - Then implement methods

2. **Write tests as you go**
   - After implementing a method, write its test
   - Helps validate your understanding
   - Makes bugs obvious immediately

3. **Use the compiler as a guide**
   - Error messages in Rust are very helpful
   - Read them carefully
   - They often suggest the fix

4. **Keep domain pure**
   - No `println!` in domain code
   - No file I/O
   - No network calls
   - Only pure functions and data transformations

5. **When stuck, check types**
   - Does this need `&self` or `&mut self`?
   - Should this return `Result`?
   - Do I need to clone or can I copy?
   - Is this the right ownership?

## Useful Commands

```bash
# Check if code compiles
cargo check

# Run with helpful error details
cargo build

# Format code
cargo fmt

# Linting
cargo clippy

# Run tests
cargo test

# Run specific test
cargo test test_name

# Run tests with println! output
cargo test -- --nocapture

# Show test output even for passing tests
cargo test -- --show-output

# Generate and open documentation
cargo doc --open
```

## Getting Help

- **Rust Book**: https://doc.rust-lang.org/book/
- **Rust by Example**: https://doc.rust-lang.org/rust-by-example/
- **Compiler errors**: Read them carefully, they're very good!
- **Standard library docs**: https://doc.rust-lang.org/std/
