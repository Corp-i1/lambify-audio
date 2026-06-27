# Audio Engine

High-performance, Rust-based audio engine with a Java-facing API.

## v1 focus

- Linux-first playback and routing
- Real-time safe Rust core
- Thin Java control API
- PipeWire primary backend with ALSA fallback

## Repository layout

- `crates/engine-core` - real-time graph, transport, routing, timing
- `crates/engine-ffi` - C ABI and JNI-oriented bridge layer
- `crates/backends/pipewire` - Linux backend for PipeWire
- `crates/backends/alsa` - Linux fallback backend
- `bindings/java-sdk` - Java API surface
- `docs` - architecture, roadmap, and implementation rules

## Status tracking

Progress is tracked in `docs/07-roadmap.md` using:

- `[ ]` not started
- `[-]` in progress
- `[x]` completed
- `[!]` blocked

Future AI agents must update the roadmap before and after working on items.