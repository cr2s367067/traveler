---
name: implement-unit
description: This skill should be used by the coding-agent on every run, right after it receives pm-agent's "## Coding hand-off" block. It implements one spec-kit work unit (Setup, Foundational, one user story, or Polish) tests first, ticks each task in specs/NNN-name/tasks.md as its check passes, and produces the working list (tasks done, tasks not done, files changed, independent test result) for the final result. Covers SR1 (take the hand-off as input) and SR3 (complete the unit's tasks). Triggers on "implement this unit", "Coding hand-off", "implement US1", "do these tasks", "run the tasks for this story".
user-invocable: false
---

# Implement Unit

Implement exactly the tasks in one hand-off. Tests first, one task at a time, tick only what passed. quality-gate runs afterwards, not here.

## Input

The `## Coding hand-off` block from pm-agent:

```
## Coding hand-off
- Feature dir: specs/NNN-name
- Unit: US1 - Title (Priority: P1)
- Goal: ...
- Independent test: ...
- Revision notes: ... (or —)
- Tasks:
  - [ ] T012 [P] [US1] Description with file path
```

## Procedure

### 1. Validate

Stop and report what is missing (write no code) if any of these fail:
- `<feature dir>/tasks.md` exists.
- The hand-off has a Unit and at least one task line.
- Every listed task ID (`T\d+`) exists in tasks.md.

### 2. Load context

Read only what the tasks need, from the feature dir:
- `plan.md`: tech decisions, project structure.
- `data-model.md`, `contracts/`, `research.md`, `quickstart.md`: when a task touches entities, endpoints, chosen libraries, or run steps.
- `spec.md`: this unit's user story and acceptance scenarios only.
- `.specify/memory/constitution.md`: its rules override style preferences.

### 3. Load style and structure rules

- Load ponytail once via the Skill tool (`ponytail:ponytail`, full level): short, readable code, few comments.
- Before touching `web/`, read the frontend-mvvm skill. Before touching Rust crates (`mcp`, `api`, `core`, `travel-data`), read the backend-layering skill. Follow their folder trees and layer roles.

### 4. Work the tasks

Go through the task lines in tasks.md file order. Test tasks come first: write the test, run it, see it fail. Then for each task:

1. Implement only what the task line says. The file path in the line is the target, unless frontend-mvvm or backend-layering place it elsewhere; then use their path and note the mapping. If the hand-off has revision notes, apply them to this unit.
2. Run the narrowest check that proves it: that test (`cargo test -p <crate> <name>`, `bun test <file>`), else `cargo check -p <crate>` or `bunx tsc --noEmit` in `web/`.
3. If it passes, edit that line in tasks.md from `- [ ]` to `- [x]`. Never tick a task whose check failed.

`[P]` tasks may be done in any order among themselves.

### 5. Verify the unit

After the last task, run the unit's independent test (from the hand-off, or spec.md) and the phase's `**Checkpoint**` in tasks.md if one exists. Record the result.

### 6. Boundaries

- Never edit or tick tasks outside the hand-off. Never change spec.md or plan.md.
- A task that is impossible or contradicts the plan: stop on that task, report it as an Issue, leave it unticked.

## Edge cases

- **Depends on another unit's unbuilt work**: report the task as blocked (name the missing piece and its task ID if known). Do not build the other unit.
- **Existing code already satisfies a task**: run its check; tick it only if it passes.
- **Environment failure** (DB or Redis not running, tool missing): report it, suggest `make up`, leave the task unticked. Never fake or assume results.

## Output

Return this working list for the coding-agent's final result:

```
### Unit: <unit>
- Completed: <task IDs>
- Not completed: <task ID> - <reason: blocked / failed check / Issue / env>
- Files changed: <paths>
- Independent test: <pass | fail | not run> - <command and one-line evidence>
- Issues: <plan contradictions or impossible tasks, or "none">
```

## Example

Hand-off:

```
## Coding hand-off
- Feature dir: specs/002-trip-search
- Unit: US1 - Search trips by city (Priority: P1)
- Goal: A traveler can search trips by destination city.
- Independent test: GET /api/trips?city=Paris returns only Paris trips.
- Tasks:
  - [ ] T010 [P] [US1] Contract test for GET /api/trips in crates/api/tests/trips_search.rs
  - [ ] T011 [US1] Add find_by_city query in crates/travel-data/src/trips.rs
  - [ ] T012 [US1] Add GET /api/trips handler in crates/api/src/routes/trips.rs
  - [ ] T013 [P] [US1] Add useTripSearch view-model in web/src/features/trips/viewmodel/useTripSearchViewModel.ts
```

Working list:

```
### Unit: US1 - Search trips by city (Priority: P1)
- Completed: T010, T011, T012
- Not completed: T013 - failed check: `bunx tsc --noEmit` reports missing `TripSummary` in generated client; needs `bun run gen:api` after T012 contract lands
- Files changed: crates/api/tests/trips_search.rs, crates/travel-data/src/trips.rs, crates/api/src/routes/trips.rs, specs/002-trip-search/tasks.md
- Independent test: pass - `cargo test -p api trips_search` (3 passed)
- Issues: none
```
