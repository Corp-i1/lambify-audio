# Release Criteria

## v1 ship gates

- Playback works on supported Linux setups.
- Routing changes do not interrupt audio.
- Java API can create, start, stop, and destroy the engine.
- Validation is documented for every completed task.

## Quality gates

- No audio-thread allocations.
- No unbounded blocking in the real-time path.
- Reproducible tests for the critical path.