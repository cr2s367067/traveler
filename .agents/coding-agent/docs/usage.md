# coding-agent usage

Works only in this project. The trigger skill is `.claude/skills/coding-agent/SKILL.md`. It reads `.agents/coding-agent/prompt/system-prompt.md` and runs in the main conversation.

## How it runs
- **Normally:** through pm-agent. `/pm-agent implement this project for me by /speckit-implement` sends each unit as a `## Coding hand-off` block, then shows you the result for approval.
- **By hand:** `/coding-agent` followed by a hand-off block.

## Input
```
## Coding hand-off
- Feature dir: specs/NNN-name
- Unit: US1 - Save a trip plan (Priority: P1)
- Goal: …
- Independent test: …
- Revision notes: —
- Tasks:
  - [ ] T010 [P] [US1] …
```

## What it does
1. Validates the hand-off.
2. Builds the tasks tests-first in ponytail mode, following `frontend-mvvm` (`web/`) and `backend-layering` (Rust crates), and ticks each task in `tasks.md` as it passes.
3. Runs the quality gate (fmt, clippy, tests, tsc, lint, a checklist, ponytail-review) and fixes what it finds, in at most 2 rounds.
4. Sends a `## QA hand-off` to `/qa-agent`. On FAIL it fixes from the QA fail report and sends it again, until PASS or STOP (limit in `.agents/qa-agent/qa-config.yaml`).
5. Returns a `## Coding result` block, including the QA line.

## Example
`/coding-agent` with the US1 block above.

Expected result: a `## Coding result` block, for example: Tasks completed 4/4, files changed (`crates/core/src/managers/plan_manager.rs`, `web/src/features/plan-list/viewmodel/usePlanListViewModel.ts`, `tasks.md`), independent test pass, quality gate all pass, ponytail review 2 fixed / 0 left.
