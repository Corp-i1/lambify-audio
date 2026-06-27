# Roadmap Sync Skill

**Purpose**: Enforce roadmap tracking protocol and help agents stay synchronized with project progress.

**When to use this skill:**
- Starting work on a new feature or task
- Completing a task and validating it
- Discovering blockers or dependencies
- Hand-off to another agent (update progress)
- Before closing a PR or checking in code

## The roadmap tracking protocol

From [AGENTS.md](../../AGENTS.md):

The roadmap in [docs/07-roadmap.md](../../docs/07-roadmap.md) is the source of truth. Every item has a status:

- `[ ]` **not started** - No work yet
- `[-]` **in progress** - Work has begun; add implementation note
- `[x]` **completed** - Work is done; add validation proof  
- `[!]` **blocked** - Work cannot proceed; record blocker and required action

## Before starting work

**1. Find your item**

Read the full roadmap in [docs/07-roadmap.md](../../docs/07-roadmap.md) and locate the exact item you're working on.

```
## Phase 1 - engine core

- [ ] Implement engine state machine     ← Your item
- [ ] Implement transport basics
```

**2. Check status**

Verify the item is `[ ]` (not started). If it's already `[-]` or `[x]`, ask the previous agent before proceeding.

**3. Mark as in-progress**

Change `[ ]` to `[-]` and add a brief note of what you're implementing:

```markdown
- [-] Implement engine state machine (setting up State enum and transition rules)
```

**4. Start implementation**

Now write code, add tests, and validate. Document your progress in the roadmap note as you go.

## During work

**Update the note periodically** as your understanding evolves:

```markdown
- [-] Implement engine state machine (State enum → transition rules → tests for all paths)
```

This helps the next agent understand what has been attempted.

## Completing work

**1. Validate thoroughly**

Before marking as complete, ensure:
- Code compiles: `cargo build`
- Tests pass: `cargo test --workspace`
- Real-time safety is preserved (see [Real-Time Safety Check Skill](.../realtime-safety-check/SKILL.md))
- No new warnings

**2. Add proof**

Change `[-]` to `[x]` and add a proof of validation:

```markdown
- [x] Implement engine state machine (State enum, 5 transitions, 100% test coverage. Validated: cargo test --lib -p engine-core passed, 0 allocations in hot path)
```

**3. Reference commits/PRs**

If applicable, link to the commit or PR:

```markdown
- [x] Implement engine state machine (#42, commit abc123)
```

## Handling blockers

If you discover a blocker (missing dependency, architectural question, etc.):

**1. Change status to blocked**

```markdown
- [!] Implement engine state machine (BLOCKED: FFI boundary not designed yet)
```

**2. Record the action required**

```markdown
- [!] Implement engine state machine (BLOCKED: Waiting for FFI boundary design. Action: Review docs/02-ffi-contract.md or ask previous agent for clarification.)
```

**3. Leave a note for the next agent**

This becomes actionable work for whoever picks it up.

## Hand-off format

At the end of each work session, provide this format (in PR description or commit message):

```
## Hand-off summary

**Completed:**
- [x] Item 1 (validation proof)

**In-progress:**
- [-] Item 2 (progress note)

**Blockers:**
- [!] Item 3 (blocker description + next action)

**Validation:**
```
cargo test --workspace
# output or link to CI
```
```

Example:

```
## Hand-off summary

**Completed:**
- [x] Implement transport basics (Test suite: all 15 tests pass, 0 allocations in hot path)

**In-progress:**
- [-] Implement graph and routing model (State machine designed, now building routing logic)

**Blockers:**
None

**Validation:**
```
$ cargo test --workspace
running 45 tests
...
test result: ok
```
```

## Roadmap structure

The phases are:

1. **Phase 0** - Repository foundation (docs, workspace scaffold, CI) — CURRENT
2. **Phase 1** - Engine core (state machine, transport, graph, timing)
3. **Phase 2** - Linux backends (PipeWire, ALSA, device enumeration)
4. **Phase 3** - Java integration (JNI boundary, Java API, smoke tests)

Each phase builds on the previous. Don't start Phase 1 work until Phase 0 is `[x]`.

## Common patterns

### Pattern: Starting a new task

```markdown
## Before (what you see)
- [ ] Implement graph and routing model

## After (what you write)
- [-] Implement graph and routing model (setting up Graph struct, designing Route type, planning traversal algorithm)
```

Then work on it and update as you learn.

### Pattern: Discovering a dependency

```markdown
- [-] Implement graph routing (need to understand FFI handle ownership first)
    - Action: Review docs/02-ffi-contract.md and ask about Handle lifecycle
```

### Pattern: Completing and hand-off

```markdown
## Before (in-progress)
- [-] Implement graph routing (Graph struct + 3 route types, test coverage for cycles)

## After (completed with proof)
- [x] Implement graph routing (Graph struct with traverse(), 12 tests covering acyclic/cyclic cases, 0 allocations in hot path. Validated: cargo test -p engine-core passed)
```

## Validation checklist

Before marking work complete, ensure:

- [ ] Code compiles without warnings
- [ ] All tests pass: `cargo test --workspace`
- [ ] Real-time safety reviewed (no allocations/locks/I/O in audio path)
- [ ] Proof of validation is documented in roadmap
- [ ] No open TODOs or FIXMEs left unfixed
- [ ] Commit message or PR references the roadmap item
- [ ] Next task is identified for next agent

## Reference

- [docs/07-roadmap.md](../../docs/07-roadmap.md) - Full roadmap (always the source of truth)
- [AGENTS.md](../../AGENTS.md) - Full agent instructions
- [docs/08-release-criteria.md](../../docs/08-release-criteria.md) - What "complete" means for each phase
