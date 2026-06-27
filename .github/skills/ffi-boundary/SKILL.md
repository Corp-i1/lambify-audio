# FFI Boundary Skill

**Purpose**: Template and patterns for extending the FFI boundary between Rust and Java.

**When to use this skill:**
- Adding new functions to the FFI layer
- Exposing new engine capabilities to Java
- Modifying handle types or ownership semantics
- Designing error-handling across the boundary

## FFI design principles

From [docs/02-ffi-contract.md](../../docs/02-ffi-contract.md):

1. **Opaque handles** - Java sees only `*const Handle`, never raw structs
2. **Explicit ownership** - Each handle has a clear creator and destroyer
3. **Safe threading** - No direct audio thread calls from Java; marshal through safe thread
4. **Error codes** - Return tagged values, not exceptions (map to Java at edge)

## Template: Adding a new opaque type

**Step 1: Define in `engine-ffi/src/lib.rs`**

```rust
use engine_core::MyComponent;

/// Opaque handle for Java-facing MyComponent wrapper
#[repr(C)]
pub struct MyComponentHandle {
    _private: [u8; 0],  // Zero-sized, prevents direct construction
}

/// Safety: Transmutation requires explicit unsafe, documents ownership boundary
impl MyComponentHandle {
    unsafe fn as_ref(handle: *const Self) -> &'static MyComponent {
        &*(handle as *const MyComponent)
    }

    unsafe fn as_mut(handle: *mut Self) -> &'static mut MyComponent {
        &mut *(handle as *mut MyComponent)
    }
}

/// Create a new MyComponent
///
/// # Safety
/// Caller must call `my_component_destroy(result)` exactly once.
#[no_mangle]
pub extern "C" fn my_component_create() -> *mut MyComponentHandle {
    Box::into_raw(Box::new(MyComponent::new())) as *mut MyComponentHandle
}

/// Process data on MyComponent
///
/// # Safety
/// - `handle` must be valid and created by `my_component_create()`
/// - `handle` must not be destroyed while this call is in progress
#[no_mangle]
pub extern "C" fn my_component_process(
    handle: *mut MyComponentHandle,
    data: *const u8,
    len: usize,
) -> i32 {
    if handle.is_null() || data.is_null() {
        return -1; // Error code
    }
    
    unsafe {
        match MyComponentHandle::as_mut(handle).process(
            std::slice::from_raw_parts(data, len)
        ) {
            Ok(()) => 0,
            Err(e) => e.code(), // Structured error code
        }
    }
}

/// Destroy MyComponent
///
/// # Safety
/// - `handle` must be valid and created by `my_component_create()`
/// - Must not be called twice
#[no_mangle]
pub extern "C" fn my_component_destroy(handle: *mut MyComponentHandle) {
    if !handle.is_null() {
        unsafe {
            let _ = Box::from_raw(handle as *mut MyComponent);
        }
    }
}
```

**Step 2: Define Java wrapper in `bindings/java-sdk/src/main/java/`**

```java
public class MyComponent implements AutoCloseable {
    private final long handle;
    
    private native long createNative();
    private native int processNative(long handle, byte[] data);
    private native void destroyNative(long handle);
    
    public MyComponent() {
        this.handle = createNative();
        if (this.handle == 0) {
            throw new RuntimeException("Failed to create MyComponent");
        }
    }
    
    public void process(byte[] data) throws EngineException {
        if (data == null) throw new IllegalArgumentException("data cannot be null");
        int code = processNative(handle, data);
        if (code != 0) {
            throw EngineException.fromCode(code);
        }
    }
    
    @Override
    public void close() {
        if (handle != 0) {
            destroyNative(handle);
        }
    }
}
```

## Error handling across the boundary

**Rust side**: Define error codes in `engine-core/src/error.rs`

```rust
#[derive(Debug, thiserror::Error)]
pub enum EngineError {
    #[error("invalid parameter")]
    InvalidParameter,
    
    #[error("operation failed: {0}")]
    OperationFailed(String),
    
    #[error("underrun")]
    Underrun,
}

impl EngineError {
    pub fn code(&self) -> i32 {
        match self {
            Self::InvalidParameter => -1,
            Self::OperationFailed(_) => -2,
            Self::Underrun => -3,
        }
    }
}
```

**Java side**: Map codes to exceptions

```java
public class EngineException extends Exception {
    public static EngineException fromCode(int code) {
        return switch (code) {
            case -1 -> new EngineException("Invalid parameter");
            case -2 -> new EngineException("Operation failed");
            case -3 -> new EngineException("Audio underrun");
            default -> new EngineException("Unknown error: " + code);
        };
    }
}
```

## Threading rules at the boundary

**CRITICAL**: The audio thread is never called from Java directly.

```rust
// ❌ DON'T expose audio operations directly to Java
#[no_mangle]
pub extern "C" fn process_buffer(handle: *mut Handle, buffer: *mut f32, len: usize) {
    // This might be called on ANY thread, breaks real-time safety!
}

// ✅ DO expose control operations through a safe queue
#[no_mangle]
pub extern "C" fn schedule_event(handle: *mut Handle, event: *const Event) -> i32 {
    unsafe {
        Handle::as_mut(handle)
            .event_queue
            .try_send((*event).clone())
            .map_err(|_| -1)
            .map(|_| 0)
    }
}
```

## Validation checklist

When adding a new FFI function:

- [ ] Handle type uses `#[repr(C)]` and `_private: [u8; 0]` pattern
- [ ] All functions are `#[no_mangle]` and `extern "C"`
- [ ] Pointers are checked for null before use
- [ ] Ownership is documented: create/destroy pair exists
- [ ] No raw audio thread operations exposed
- [ ] Error codes are defined and mapped to Java exceptions
- [ ] Safety comments document caller responsibilities
- [ ] Java wrapper uses `AutoCloseable` and try-with-resources
- [ ] No blocking I/O in hot-path functions
- [ ] `cargo test --workspace` passes

## Reference

- [docs/02-ffi-contract.md](../../docs/02-ffi-contract.md) - Full FFI contract
- [docs/05-java-api.md](../../docs/05-java-api.md) - Java API design
- [crates/engine-ffi/src/lib.rs](../../crates/engine-ffi/src/lib.rs) - Current FFI layer
