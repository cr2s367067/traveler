# dispatch-user-story

## Purpose
Hands one unit (Setup, Foundational, a user story or Polish) to the coding agent for development, then writes the approval-gate report.

## Covers
SR7 (pass each user story to the coding agent), SR9 (single connection point to the coding agent), SR4 (summary before the next unit).

## When to use
In part 2, when `pm-progress` returns `dispatch-user-story <feature> <unit>` and the user has approved.

## Input
- The feature's specs directory
- The unit's hand-off block from `extract-user-stories`

## Output
Approval-gate report: `## Unit done` (tasks X/Y, files changed, checkpoint result), `## Issues`, `## Next`, and the reply line. pm-agent then ends its turn.

## Coding agent
The `## CODING_AGENT` section of the skill connects pm-agent to `/coding-agent`. It sends a `## Coding hand-off` block (feature dir, unit, goal, independent test, revision notes, task lines) and maps the returned `## Coding result` into the report. Only if `.claude/skills/coding-agent/SKILL.md` is missing does it fall back to `/speckit-implement` with a task filter for just this unit.

## Edge cases
- Tasks still unchecked after the run: listed under Issues, with a recommendation to revise.
- speckit-implement pre-checks fail: shows their message and doesn't force the run.
- Foundational not done: no user story starts.
- Never dispatches more than one unit per approval.

## Location
`.agents/pm-agent/skills/dispatch-user-story/SKILL.md`

## Example
Input: `001-mcp-server`, US1

Output: "Unit done: US1 — 001-mcp-server" (8/8 tasks, checkpoint passed), Issues: None, "Next: US2 — 001-mcp-server", then the reply line.
