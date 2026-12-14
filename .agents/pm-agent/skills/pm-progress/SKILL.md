---
name: pm-progress
description: This skill should be used by the pm-agent at the start of every /pm-agent run to find where to resume, and after every approval gate to record the result. It keeps pm-agent progress in .agents/pm-agent/state/progress.md so approval gates work across conversation turns, interprets the user's reply ("approve", "revise: ...", "stop") to the current gate, and decides the next action. Covers SR4/SR5 (summary + approval before every next step; resume across turns). Also applies when asked "where are we", "resume", "what's next", "continue", or for gate/approval status.
user-invocable: false
---

# pm-progress

Track pm-agent gates in `.agents/pm-agent/state/progress.md` and pick the next action from the user's reply.

## State file format

- `Awaiting:` one line naming the gate waiting for approval, e.g. `approve plan — 002-plan-storage`, or `none`.
- `## Part 1` table: `Feature | specify | clarify | plan | tasks | analyze`.
  - First row `(project) feature-plan` (only the specify column is used; others `-`).
  - Second row `(project) constitution` (same).
  - Then one row per feature in feature-plan order.
  - Values: `pending | awaiting-approval | approved | skipped`.
- `## Part 2` table: `Feature | Story | status`. Story is `Setup`, `Foundational`, `US1`, `US2`, … Values: `pending | awaiting-approval | approved | blocked`.
- `## Log`: one line per event: `- YYYY-MM-DD <gate> — <reply> — <notes>`.

## Gate order

Part 1: feature-plan → constitution (once) → for each feature in feature-plan order: specify → clarify → plan → tasks → analyze.
Part 2: for each feature in order, each story in extract-user-stories order. A feature's Part 2 rows open only after its `analyze` is approved.

The next gate is the first cell in this order that is not `approved` or `skipped`.

## Procedure

1. **Read.** Open the state file.
   - Missing and `feature-plan.md` exists: create it from the feature plan with every cell `pending` (feature-plan row `approved` since the plan exists, unless it was never approved — then `awaiting-approval`). Log `created`.
   - Missing and no feature plan: next action = `extract-features`. Stop here.
   - Reconcile with disk (see Edge cases) before going on.
2. **Interpret the reply** to the current `Awaiting` gate (skip if `Awaiting: none`):
   - `approve` / `yes` / `ok` / `continue` → set the cell `approved`; compute the next pending gate.
   - `revise: <notes>` or any other concrete feedback → keep `awaiting-approval`; next action = rerun the same step with the notes.
   - `stop` → change nothing; next action = `none`.
   - Unclear → change nothing; ask the user to reply `approve`, `revise: <notes>`, or `stop`.
3. **Write** the updated tables, `Awaiting:` line, and one log line.
4. **After a step runs**, set its cell to `awaiting-approval`, set `Awaiting:` to that gate, log it, then show the step summary and wait for the reply.

## Output

```
Current gate: <Awaiting value>
Reply interpreted as: approve | revise (<notes>) | stop | unclear | n/a
Next action: extract-features | run-speckit-step <step> <feature> | dispatch-user-story <feature> <story> | none | done
Remaining gates: <count of cells not approved/skipped>
```

Use `done` when every gate in both parts is approved or skipped.

## Edge cases

- **State and disk disagree** (e.g. `specs/<feature>/spec.md` exists but `specify` is `pending`, or `plan.md`/`tasks.md` exist with the cell `pending`): trust the files on disk, set the cell to `awaiting-approval` (or `approved` if a later step for that feature is already approved), and log `reconciled <feature> <step> from disk`.
- **New feature in feature-plan.md**: append its Part 1 row (all `pending`) in feature-plan order and log it. Add Part 2 rows when its user stories are extracted.
- **Part 2 requested before a feature's analyze is approved**: next action = `none`; list that feature's open Part 1 gates.
- **Story blocked** by a failing dependency: set `blocked`, log the reason, move to the next story only if it does not depend on the blocked one; otherwise next action = `none`.

## Example progress.md

```markdown
Awaiting: approve plan — 002-plan-storage

## Part 1
| Feature | specify | clarify | plan | tasks | analyze |
|---|---|---|---|---|---|
| (project) feature-plan | approved | - | - | - | - |
| (project) constitution | approved | - | - | - | - |
| 001-trip-search | approved | approved | approved | approved | approved |
| 002-plan-storage | approved | skipped | awaiting-approval | pending | pending |

## Part 2
| Feature | Story | status |
|---|---|---|
| 001-trip-search | Setup | approved |
| 001-trip-search | Foundational | awaiting-approval |
| 001-trip-search | US1 | pending |

## Log
- 2026-12-08 feature-plan — approve — 2 features
- 2026-12-08 constitution — approve —
- 2026-12-09 clarify 002-plan-storage — approve — no open questions, marked skipped
- 2026-12-09 plan 002-plan-storage — revise — "use SQLite, not JSON files"
```
