# Copilot Instructions

This file provides quick links to agent instructions and specialized skills for working on the Audio Engine project.

## Start here

Read the main agent instructions: [AGENTS.md](../../AGENTS.md)

This covers:
- Project layout and dependencies
- Working rules and hand-off protocol
- Real-time safety constraints (CRITICAL)
- Architecture patterns and common tasks

## Specialized skills

Use these skills for specific tasks:

### [Real-Time Safety Check](.github/skills/realtime-safety-check/SKILL.md)
Validate that code preserves real-time audio thread safety.
- Audit for forbidden patterns (allocations, locks, I/O)
- Review before committing engine-core changes
- Pattern library for safe vs. unsafe code

### [FFI Boundary](.github/skills/ffi-boundary/SKILL.md)
Template for extending the Rust-Java boundary.
- Opaque handle patterns
- Error code mapping
- Threading rules (no audio thread calls from Java)
- Step-by-step template for new FFI functions

### [Test Structure](.github/skills/test-structure/SKILL.md)
Standard patterns for testing each crate layer.
- Unit test patterns for engine-core
- Integration test patterns for backends
- FFI boundary tests
- Java SDK tests

### [Roadmap Sync](.github/skills/roadmap-sync/SKILL.md)
Protocol for tracking work items and hand-offs.
- How to mark work as in-progress / completed / blocked
- Hand-off format between agents
- Validation checklist before marking complete
- How to document blockers and dependencies

## Quick commands

```bash
# Build everything
cargo build

# Run all tests
cargo test --workspace

# Check with lint
cargo check --all-targets

# Format code
cargo fmt --all

# Specific test suite
cargo test -p engine-core
cargo test -p engine-ffi
cargo test -p engine-backend-pipewire
```

## Essential documents

- **Architecture**: [docs/01-architecture-overview.md](../../docs/01-architecture-overview.md)
- **Real-time constraints**: [docs/03-realtime-constraints.md](../../docs/03-realtime-constraints.md)
- **FFI contract**: [docs/02-ffi-contract.md](../../docs/02-ffi-contract.md)
- **Roadmap**: [docs/07-roadmap.md](../../docs/07-roadmap.md)
- **Testing strategy**: [docs/06-testing-and-benchmarks.md](../../docs/06-testing-and-benchmarks.md)

## Project status

Current phase: **Phase 0 - Repository Foundation**

See [docs/07-roadmap.md](../../docs/07-roadmap.md) for the full roadmap and phase checklist.
