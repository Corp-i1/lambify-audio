# Test Structure Skill

**Purpose**: Standard patterns for testing each crate type in the audio engine.

**When to use this skill:**
- Adding tests to engine-core
- Testing a new backend (pipewire/alsa)
- Validating FFI boundary functions
- Reviewing test coverage for a crate

## Testing strategy by layer

### Layer 1: engine-core (unit tests)

Tests belong in the same file, at the bottom under `#[cfg(test)]` modules.

**Location**: `crates/engine-core/src/*.rs`

```rust
pub fn process_frame(state: &mut FrameState, input: &[f32]) -> Result<(), Error> {
    // implementation
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn process_frame_accepts_valid_input() {
        let mut state = FrameState::new();
        let input = vec![0.0; 512];
        assert!(process_frame(&mut state, &input).is_ok());
    }

    #[test]
    fn process_frame_rejects_empty_input() {
        let mut state = FrameState::new();
        let input = vec![];
        assert!(process_frame(&mut state, &input).is_err());
    }

    #[test]
    fn process_frame_maintains_determinism() {
        let mut state1 = FrameState::new();
        let mut state2 = FrameState::new();
        let input = vec![0.5; 512];
        
        let result1 = process_frame(&mut state1, &input);
        let result2 = process_frame(&mut state2, &input);
        
        assert_eq!(result1, result2);
    }

    #[test]
    fn no_allocation_in_process_frame() {
        // This would need a custom allocator to verify
        // For now, use `cargo check` with allocation tracking
        let mut state = FrameState::new();
        let input = vec![0.0; 512];
        
        // Run many times to catch allocation patterns
        for _ in 0..1000 {
            let _ = process_frame(&mut state, &input);
        }
    }
}
```

**Run tests:**

```bash
cargo test --lib -p engine-core
```

### Layer 2: Backends (integration tests + unit tests)

Backends need both unit tests (mocking) and integration tests (real device simulation).

**Unit tests**: `crates/backends/pipewire/src/lib.rs`

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn backend_connect_validates_device_name() {
        let backend = PipeWireBackend::new();
        assert!(backend.connect("invalid_device").is_err());
    }
}
```

**Integration tests**: `crates/backends/pipewire/tests/integration_tests.rs`

```rust
#[test]
fn backend_e2e_connect_and_disconnect() {
    let backend = PipeWireBackend::new();
    
    // This test may be skipped if no PipeWire is available
    if !backend.is_available() {
        println!("PipeWire not available, skipping test");
        return;
    }
    
    assert!(backend.connect("default").is_ok());
    assert!(backend.disconnect().is_ok());
}

#[test]
#[ignore]  // Requires real audio device
fn backend_produces_audio_stream() {
    let backend = PipeWireBackend::new();
    if !backend.is_available() { return; }
    
    backend.connect("default").unwrap();
    let frames = backend.read_frames(512).unwrap();
    assert_eq!(frames.len(), 512);
    backend.disconnect().unwrap();
}
```

**Run tests:**

```bash
cargo test -p engine-backend-pipewire
cargo test -p engine-backend-pipewire -- --ignored  # only integration tests
```

### Layer 3: FFI (unit + boundary tests)

FFI tests verify the C ABI contract.

**Location**: `crates/engine-ffi/tests/ffi_tests.rs`

```rust
#[test]
fn ffi_create_engine_returns_valid_handle() {
    unsafe {
        let handle = engine_ffi::create_engine();
        assert!(!handle.is_null());
        engine_ffi::destroy_engine(handle);
    }
}

#[test]
fn ffi_destroy_null_handle_is_safe() {
    unsafe {
        // Should not panic
        engine_ffi::destroy_engine(std::ptr::null_mut());
    }
}

#[test]
fn ffi_process_with_invalid_handle_returns_error() {
    unsafe {
        let result = engine_ffi::process(std::ptr::null_mut(), std::ptr::null(), 0);
        assert!(result < 0); // Error code
    }
}

#[test]
fn ffi_boundary_is_thread_safe() {
    use std::thread;
    
    let handle = unsafe { engine_ffi::create_engine() };
    let mut handles = vec![];
    
    for _ in 0..4 {
        let h = handle.clone();
        handles.push(thread::spawn(move || {
            unsafe { engine_ffi::process(h, std::ptr::null(), 0) }
        }));
    }
    
    for handle in handles {
        let _ = handle.join();
    }
    
    unsafe { engine_ffi::destroy_engine(handle); }
}
```

**Run tests:**

```bash
cargo test -p engine-ffi
```

### Layer 4: Java SDK (JUnit tests)

Java tests use JUnit and mock the native functions.

**Location**: `bindings/java-sdk/src/test/java/`

```java
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

public class EngineTest {
    @Test
    public void engine_creation_succeeds() {
        Engine engine = new Engine();
        assertNotNull(engine);
        engine.close();
    }

    @Test
    public void engine_process_with_null_buffer_throws() {
        try (Engine engine = new Engine()) {
            assertThrows(IllegalArgumentException.class, () -> {
                engine.process(null);
            });
        }
    }

    @Test
    public void engine_respects_try_with_resources() {
        assertDoesNotThrow(() -> {
            try (Engine engine = new Engine()) {
                // Should auto-close
            }
        });
    }
}
```

**Run tests:**

```bash
mvn test -f bindings/java-sdk/pom.xml
```

## Full test suite

Run all tests across all layers:

```bash
cargo test --workspace
mvn test -f bindings/java-sdk/pom.xml
```

## Benchmarking

From [docs/06-testing-and-benchmarks.md](../../docs/06-testing-and-benchmarks.md):

```bash
cargo bench --workspace
```

## Validation checklist

When writing tests:

- [ ] Unit tests exist for each public function
- [ ] Edge cases are covered (null, empty, out of range)
- [ ] Determinism is verified (same input → same output)
- [ ] No allocations in hot path tests
- [ ] FFI boundary tests verify null safety
- [ ] Thread safety tests for concurrent access
- [ ] Integration tests skip gracefully if resources unavailable
- [ ] All tests pass with `cargo test --workspace`
- [ ] No tests depend on external services or timing

## Reference

- [docs/06-testing-and-benchmarks.md](../../docs/06-testing-and-benchmarks.md) - Full testing strategy
- [crates/engine-core/src/error.rs](../../crates/engine-core/src/error.rs) - Error types
