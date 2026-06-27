# Architecture Overview

## Layers

1. Rust engine core
2. Rust backend adapters
3. FFI boundary
4. Java API

## Responsibilities

- `engine-core` owns transport, routing, timing, and graph execution.
- Backend crates own device enumeration and stream I/O.
- `engine-ffi` owns a narrow stable boundary for Java integration.
- Java owns orchestration, configuration, and app-level lifecycle.

## Design principles

- Keep the real-time path allocation-free.
- Keep callbacks off the audio thread.
- Keep buffer ownership explicit.
- Prefer deterministic state machines over implicit background behavior.