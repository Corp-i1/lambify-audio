# Roadmap

## Status legend

- `[ ]` not started
- `[-]` in progress
- `[x]` completed
- `[!]` blocked

## Phase 0 - repository foundation

- [x] Create repository docs and progress rules
- [x] Create Rust workspace scaffold (EngineCore with Transport state machine, error types with C error codes, FFI opaque handles with 6 C ABI functions, backend stubs. Validated: cargo test --workspace passed, 29 tests, 0 allocations in hot path, clean build)
- [ ] Create Java SDK scaffold
- [ ] Add initial CI and formatting checks

## Phase 1 - engine core

- [ ] Implement engine state machine
- [ ] Implement transport basics
- [ ] Implement graph and routing model
- [ ] Add timing and clock primitives

## Phase 2 - Linux backend

- [ ] Implement PipeWire backend
- [ ] Implement ALSA fallback backend
- [ ] Add device enumeration and hot-plug handling

## Phase 3 - Java integration

- [ ] Define JNI boundary
- [ ] Add Java control API
- [ ] Add Java smoke tests

## Agent rule

Any future agent that starts work on an item must mark it `[-]` before editing and `[x]` when validated.