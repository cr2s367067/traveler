---
name: dispatch-user-story
description: Internal pm-agent skill. This skill should be used in pm-agent part 2 when pm-progress's next action is "dispatch-user-story <feature> <unit>" and the user has approved it. It hands exactly one unit (Setup, Foundational, a user story such as US1, or Polish) from extract-user-stories to the coding agent (/coding-agent, via a "## Coding hand-off" block; /speckit-implement with a task filter only if the coding agent is missing), then produces the approval-gate report. Covers SR7 (pass each user story to the coding agent) and SR9 (single connection point to the coding agent).
user-invocable: false
---

# dispatch-user-story

Develop ONE unit of a feature, then stop at the approval gate.

## Inputs

- `<feature>`: the feature specs dir (e.g. `specs/001-mcp-server`), containing `tasks.md`.
- `<unit>`: Setup, Foundational, `US<n>`, or Polish.
- The unit's hand-off block from extract-user-stories: goal, independent test, and the exact task lines with IDs (e.g. `- [ ] T012 [US1] ...`).

## Pre-checks (refuse rather than force)

1. Dispatch only the single approved unit. Never chain into another unit in the same turn.
2. If `<unit>` is a user story or Polish, read `<feature>/tasks.md` and confirm every Foundational task is `[x]`. If not, do not start; report "Foundational not done" with the unchecked IDs in `## Issues` and set `## Next:` to Foundational.
3. If all of the unit's tasks are already `[x]`, skip execution and go straight to the report.

## CODING_AGENT

Coding agent: `/coding-agent` (`.claude/skills/coding-agent/`, prompt `.agents/coding-agent/prompt/system-prompt.md`). This section is the single place that connects pm-agent to it.

1. Build the hand-off block from the unit's extract-user-stories block, exactly in this format (it is the coding agent's input):
   ```
   ## Coding hand-off
   - Feature dir: <feature>
   - Unit: <unit title, e.g. US1 - Save a trip plan (Priority: P1)>
   - Goal: <goal or —>
   - Independent test: <independent test or —>
   - Revision notes: <notes from "revise: …", or —>
   - Tasks:
     <exact task lines with IDs, one per line>
   ```
2. Invoke `/coding-agent` via the Skill tool with that block as the argument. It runs inline, implements the unit tests-first, ticks tasks in `tasks.md`, and runs its quality gate. It then loops with `/qa-agent` (retry limit in `.agents/qa-agent/qa-config.yaml`) until QA says PASS or STOP.
3. It returns a `## Coding result` block (tasks completed, tasks not completed, files changed, independent test, quality gate, ponytail review, QA, issues). Re-read `<feature>/tasks.md` to confirm the ticked IDs, then map the result into the report below. Quality gate, ponytail review and the QA line go under `Tests / checkpoint`; everything not passing goes under `## Issues`.
4. **QA: PASS** is the signal that the unit is done. Report it, and set `## Next:` to the next unit.
   **QA: STOP** means the retry limit was reached. Put the QA fail summary under `## Issues`, have `pm-progress` mark the unit `blocked`, keep `## Next:` on this unit, and recommend one of: `revise: <notes>` (another attempt with your guidance, after resetting QA), fixing the spec or task, or `stop`.

### Fallback: /speckit-implement (only if `.claude/skills/coding-agent/SKILL.md` is missing)

1. Point the active feature at this feature: in `.specify/feature.json`, set `"feature_directory"` to `<feature>`. Keep all other keys unchanged.
2. Invoke `/speckit-implement` via the Skill tool with a task-filter argument:
   `Only execute <unit> tasks <T0xx–T0yy> (<comma-separated IDs>). Stop after this unit's checkpoint; do not start other phases.`
3. If its pre-execution checks fail (e.g. incomplete checklists), do not override or answer "yes" to proceed on the user's behalf. Surface its message verbatim in `## Issues`, recommend how to fix, and still emit the report.
4. After it returns, re-read `<feature>/tasks.md` and record which of the unit's task IDs are now `[x]`. Collect files changed (from its output, or `git status --short`) and the checkpoint / independent-test result.

## Output: approval-gate report

```
## Unit done: <unit> — <feature>
- Tasks completed: X/Y (<IDs>)
- Files changed: <list>
- Tests / checkpoint: <pass | fail | not run> — <one line>
- QA: <PASS | STOP> — attempt <n>; report: <path or —>

## Issues
<unchecked task IDs, errors, failed pre-checks, QA fail summary — or "None">

## Next: <next unit> — <feature>

Reply **approve** to continue, **revise: <notes>** to redo this unit, or **stop**.
```

- If any unit task is still `[ ]`, list each in `## Issues` and recommend **revise**; `## Next:` stays this unit.
- After printing the report, pm-agent ends its turn and waits for the user.

## Example

```
## Unit done: US1 — 001-mcp-server
- Tasks completed: 5/6 (T012, T013, T014, T015, T016)
- Files changed: crates/mcp/src/tools/search.rs, crates/core/src/managers/search_manager.rs, crates/core/src/managers/search_manager_test.rs
- Tests / checkpoint: fail — empty_query_returns_error errored; quality gate: clippy pass, tests fail; ponytail review: 2 fixed, 0 left

## Issues
- T017 [US1] Add empty-query validation in crates/core/src/managers/search_manager.rs — still unchecked
- Recommend **revise**: finish T017 and rerun the US1 independent test.

## Next: US1 — 001-mcp-server

Reply **approve** to continue, **revise: <notes>** to redo this unit, or **stop**.
```
