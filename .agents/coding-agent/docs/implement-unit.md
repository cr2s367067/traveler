# implement-unit

## Purpose
Implements one work unit from pm-agent's hand-off, tests first, ticking each task in `tasks.md` as its check passes.

## Covers
SR1 (take the hand-off as input), SR3 (complete the unit's tasks from the user story), SR4 (loads ponytail mode while coding).

## When to use
On every coding-agent run, right after the `## Coding hand-off` block is received.

## Input
The `## Coding hand-off` block: Feature dir, Unit, Goal, Independent test, Revision notes, Tasks (exact lines with IDs).

## Output
A working list: completed IDs, not-completed IDs with reasons, files changed, independent test result, issues.

## Edge cases
- Invalid hand-off (missing dir, unit, tasks, or unknown IDs): stops without writing code.
- Task contradicts the plan, or is impossible: stops on that task and reports it.
- Depends on another unit's unbuilt work: reports it as blocked.
- Environment down: reports it, suggests `make up`, never fakes results.

## Location
`.agents/coding-agent/skills/implement-unit/SKILL.md`

## Example
Hand-off for US1 with T010–T013 → Completed T010–T012; T013 failed `tsc` (generated client missing a type); independent test passed.
