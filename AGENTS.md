# Agent Instructions

These instructions apply to all future AI coding agents working in this repository.

## Quick reference

- **Roadmap**: [docs/07-roadmap.md](docs/07-roadmap.md) - All planned work tracked here
- **Architecture**: [docs/01-architecture-overview.md](docs/01-architecture-overview.md) - Layer responsibilities
- **Real-time rules**: [docs/03-realtime-constraints.md](docs/03-realtime-constraints.md) - Audio thread constraints
- **FFI contract**: [docs/02-ffi-contract.md](docs/02-ffi-contract.md) - Rust ↔ Java boundary
- **Build**: `cargo build` from repo root (workspace covers all crates)
- **Test**: `cargo test --workspace` (validates all crates)

## Project layout

```
crates/
  engine-core/       ← Transport, routing, timing, graph (real-time safe)
  engine-ffi/        ← Opaque handles, C ABI, stable boundary
  backends/
    pipewire/        ← Primary Linux backend
    alsa/            ← Fallback backend
bindings/
  java-sdk/          ← Java control API (under construction)
docs/                ← Architecture and rules (9 documents)
```

## Working rules

1. **Roadmap tracking** - Always mark your work item first:
   - Start: `[ ]` → `[-]` (add brief implementation note)
   - Complete: `[-]` → `[x]` (add validation proof)
   - Blocked: `[-]` → `[!]` (record blocker + next action)
   - Never leave work in `[-]` or skip tracked items

2. **Update repository docs instead of chat** - When discovering patterns or conventions, update the nearest doc

3. **Small, validated changes** - Test immediately, link roadmap items to commits/PRs

## Hand-off format

Every agent pass ends with:
- **Completed**: List with `[x]` validation
- **In-progress**: Current item with `[-]` note
- **Blockers**: List with `[!]` status and required action
- **Validation**: Test command output or proof

## Real-time safety (CRITICAL)

The audio thread must remain deterministic and safe. Violations break the engine.

**Forbidden on the audio thread:**
- Heap allocation (use pre-allocated pools)
- Blocking I/O or locks with unbounded waits
- Heavy logging or Java callbacks
- Dynamic code paths

**Required:**
- Preallocated internal state
- Explicit underrun reporting
- No side effects in buffer processing

**Boundaries to preserve:**
- Keep backend I/O off the audio thread
- Keep callbacks off the audio thread (marshal to safe thread)
- Keep Java integration at FFI layer only
- Make ownership explicit for every handle

## Architecture patterns

- **Layers are strict**: Engine core → Backends → FFI → Java (no shortcuts)
- **Opaque handles**: C ABI uses `#[repr(C)] pub struct Handle { _private: [u8; 0] }` pattern
- **Error handling**: Return structured codes; map to Java exceptions at FFI edge
- **Testing**: Preserve unit tests in each crate, add integration tests in `tests/` directory if needed
- **Determinism**: Avoid `HashMap`, `Vec` growth, or time-dependent logic in audio path

## Common tasks

| Task | Location | Pattern |
|------|----------|---------|
| Add error type | `crates/engine-core/src/error.rs` | Use `thiserror` derive, workspace dependency |
| Add transport method | `crates/engine-core/src/transport.rs` | Allocation-free, deterministic only |
| Extend FFI | `crates/engine-ffi/src/lib.rs` | Opaque handle wrapper, C-compatible signature |
| Add backend method | `crates/backends/{pipewire,alsa}/src/lib.rs` | Backend owns I/O, callbacks marshal off audio thread |
| Test | All crates | `cargo test --workspace` validates all |

## Phase 0 checklist (current)

- [x] Create repository docs and progress rules
- [-] Create Rust workspace scaffold (in progress)
- [ ] Create Java SDK scaffold
- [ ] Add initial CI and formatting checks

## Before starting work

1. Read the phase checklist in [docs/07-roadmap.md](docs/07-roadmap.md)
2. Find your item and verify it's not already `[-]` or `[x]`
3. Check [docs/08-release-criteria.md](docs/08-release-criteria.md) for validation expectations
4. Review [docs/09-developer-guide.md](docs/09-developer-guide.md) for local workflow
5. Mark your item `[-]` with implementation note