# Real-Time Safety Check Skill

**Purpose**: Validate that code changes preserve real-time safety in the audio thread.

**When to use this skill:**
- Before committing changes to `engine-core` or backends
- When adding new allocations or I/O operations
- When modifying the audio processing loop
- To audit code for blocking calls or locks

## What this checks

### Forbidden patterns

Look for these violations on the audio thread:

```rust
// ❌ Heap allocation
vec![item]
Box::new(value)
String::from("text")
HashMap::new()

// ❌ Blocking I/O
std::fs::read()
std::process::Command::new()
socket.read()

// ❌ Unbounded locks
mutex.lock()  // Can block forever
RwLock::read()

// ❌ Java callbacks
call_java_method()
JNI callback inside buffer loop

// ❌ Heavy logging
log::debug!() inside hot path
println!() in audio loop
```

### Safe patterns

Look for these approved patterns:

```rust
// ✅ Pre-allocated state
struct BufferPool {
    pool: Vec<Buffer>,  // Allocated once, not in loop
}

// ✅ Try-lock with timeout
match mutex.try_lock_for(Duration::from_micros(100)) {
    Ok(guard) => { /* process */ },
    Err(_) => { /* skip frame or log underrun */ }
}

// ✅ Lock-free datastructures
crossbeam::queue::ArrayQueue  // bounded, allocation-free
parking_lot::Once  // for initialization only

// ✅ Off-thread callbacks
channel.try_send(event)  // send to safe thread, return quickly
```

## Audit checklist

When reviewing a PR or change:

1. **Allocation search**: `grep -r "vec!\|Box::\|String::\|HashMap" crates/engine-core/src/ crates/backends/`
   - Each match must be outside the hot path (initialization, not per-buffer)

2. **I/O search**: `grep -r "fs::\|std::process\|socket\|read\(\)" crates/engine-core/ crates/backends/`
   - I/O belongs in backends only, never in engine-core

3. **Lock search**: `grep -r "\.lock()\|RwLock::" crates/engine-core/ crates/backends/`
   - Use `try_lock()` with timeout, never unbounded `lock()`

4. **Callback search**: `grep -r "java_call\|JNI\|call_java" crates/engine-core/ crates/backends/`
   - Zero JNI calls on audio thread; marshal to FFI boundary

5. **Logging search**: `grep -r "log::\|println!" crates/engine-core/src/transport.rs`
   - Transport must not log in hot path

## Fix patterns

**Problem: Allocation in loop**
```rust
// ❌ Before
for frame in input {
    let buffer = vec![0; 1024];
    process(&buffer);
}

// ✅ After
let mut buffer = vec![0; 1024];
for frame in input {
    buffer.clear();
    process(&buffer);
}
```

**Problem: Blocking lock**
```rust
// ❌ Before
let state = self.config.lock().unwrap();
process(&state);

// ✅ After
let state = match self.config.try_lock_for(Duration::from_micros(50)) {
    Ok(guard) => guard,
    Err(_) => {
        self.report_underrun();
        return;
    }
};
process(&state);
```

**Problem: Java callback on audio thread**
```rust
// ❌ Before
on_buffer_ready(buffer, java_callback);
java_callback(buffer);  // blocks!

// ✅ After
on_buffer_ready(buffer, || {
    self.event_channel.try_send(Event::BufferReady(buffer))
        .unwrap_or_else(|_| self.report_overrun());
});
```

## Validation

After fixing violations, run:

```bash
cargo test --workspace
cargo test --release
```

Also run a manual audit:
```bash
cargo check --all-targets
# Review any warnings about allocations or blocking
```

## Reference

- [docs/03-realtime-constraints.md](../../docs/03-realtime-constraints.md) - Full constraints
- [docs/06-testing-and-benchmarks.md](../../docs/06-testing-and-benchmarks.md) - Benchmarking guidance
