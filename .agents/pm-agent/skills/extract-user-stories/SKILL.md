---
name: extract-user-stories
description: This skill should be used by the pm-agent in part 2, once per feature after the feature's analyze gate is approved, to "extract user stories", "split tasks.md into stories", or "list the units to dispatch". It parses the feature's tasks.md (plus spec.md story text) into an ordered list of units (Setup, Foundational, each User Story by priority, Polish) with their exact task lines, producing the hand-off payload for dispatch-user-story. Covers SR6.
user-invocable: false
---

# Extract User Stories

Turn one feature's `tasks.md` into ordered, dispatchable units. Read only; never edit `tasks.md` or `spec.md`.

## Input

The feature's specs directory (e.g. `specs/002-plan-storage/`), taken from `feature-plan.md` / `progress.md`. Call it `<dir>`.

## tasks.md format (from `.specify/templates/tasks-template.md`)

- Task line: `- [ ] T012 [P] [US1] Description with file path` — `[x]` = done, `[P]` = parallelizable, `[USk]` = story tag. `[P]` and `[USk]` are optional.
- Phase headings (`##`):
  - `## Phase 1: Setup (Shared Infrastructure)`
  - `## Phase 2: Foundational (Blocking Prerequisites)`
  - `## Phase N: User Story k - Title (Priority: Pk)` (may end with `🎯 MVP`)
  - `## Phase N: Polish & Cross-Cutting Concerns`
- Inside a story phase: optional `**Goal**:` / `**Independent Test**:` lines, sub-headings (`### Tests for User Story k`, `### Implementation for User Story k`), and a `**Checkpoint**:` line.
- Stop parsing at the first `##` heading that is not a phase (e.g. `## Dependencies & Execution Order`).

## Procedure

1. Read `<dir>/tasks.md`. If missing, stop and report: `tasks not generated for <dir>`.
2. Walk phase headings in file order and create one unit per phase: Setup, Foundational, each User Story (record k, title, priority Pk, checkpoint text), Polish. `###` sub-headings do not start new units.
3. For each unit, collect task lines: ID, description, `[P]` flag, done/undone. Untagged tasks belong to the phase they sit in. Keep the exact original line text.
4. If `<dir>/spec.md` exists, for each story find `### User Story k - Title (Priority: Pk)` (match by number, else by title) and take its goal (the story paragraph) and its `**Independent Test**:` text. Prefer tasks.md `**Goal**:` / `**Independent Test**:` lines when filled in; use spec.md otherwise. Write `—` if neither has it.
5. Order: Setup → Foundational → stories by priority (P1, P2, …; ties by story number) → Polish.
6. A unit whose tasks are all `[x]` is marked `done` in the table and gets no `###` block.

## Edge cases

- Task tagged `[USk]` with no `User Story k` phase heading: create or attach to unit `User Story k` (priority unknown, ordered after known priorities), and flag `no phase heading`.
- Task tagged `[USk]` sitting inside a different story's phase: attach to story k and flag it.
- A line starting with `- [` that does not match the task pattern (missing ID, bad checkbox): list it under `## Unparsed lines` with its line number. Never drop it silently.
- No User Story phases at all: treat each non-Setup phase as one unit (keep Setup first) and flag `no user-story phases; units are raw phases`.
- Phase with zero tasks: list it with `0/0` and flag it.

## Output (markdown)

```
## User stories: <dir>

| Unit | Priority | Tasks (IDs) | Open/total | Checkpoint |
|------|----------|-------------|------------|------------|
| ...  | ...      | T001–T003   | 2/3        | ...        |

### <Unit>
**Goal**: ...
**Independent Test**: ...
**Tasks**:
<exact task lines, open and done, in file order>

## Flags
- ...

## Unparsed lines
- L57: ...
```

Write one `### <Unit>` block per open unit, in dispatch order. Each block is the hand-off payload for `dispatch-user-story`. Omit `## Flags` / `## Unparsed lines` when empty. Use `—` for Priority and Checkpoint on Setup/Foundational/Polish when absent.

## Example

tasks.md excerpt:

```
## Phase 1: Setup (Shared Infrastructure)
- [x] T001 Create project structure per implementation plan
- [ ] T002 [P] Configure linting in .eslintrc.json

## Phase 3: User Story 1 - Save a trip plan (Priority: P1) 🎯 MVP
**Goal**: User can save a plan and reopen it later
**Independent Test**: Save a plan, reload the app, plan is listed
- [ ] T010 [P] [US1] Create Plan model in src/models/plan.ts
- [ ] T011 [US1] Implement PlanStore in src/services/planStore.ts
**Checkpoint**: Plans persist across reloads
```

Output:

```
## User stories: specs/002-plan-storage/

| Unit | Priority | Tasks (IDs) | Open/total | Checkpoint |
|------|----------|-------------|------------|------------|
| Setup | — | T001, T002 | 1/2 | — |
| User Story 1 - Save a trip plan | P1 | T010, T011 | 2/2 | Plans persist across reloads |

### Setup
**Goal**: —
**Independent Test**: —
**Tasks**:
- [x] T001 Create project structure per implementation plan
- [ ] T002 [P] Configure linting in .eslintrc.json

### User Story 1 - Save a trip plan
**Goal**: User can save a plan and reopen it later
**Independent Test**: Save a plan, reload the app, plan is listed
**Tasks**:
- [ ] T010 [P] [US1] Create Plan model in src/models/plan.ts
- [ ] T011 [US1] Implement PlanStore in src/services/planStore.ts
```
