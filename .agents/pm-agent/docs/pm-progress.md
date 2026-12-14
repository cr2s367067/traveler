# pm-progress

## Purpose
Keeps pm-agent's progress in a state file so approval gates work across conversation turns, and works out the next action from the user's reply.

## Covers
SR5 (continue only after approval) and resuming across turns, for both parts.

## When to use
At the start of every `/pm-agent` run, and after every gate.

## Input
- `.agents/pm-agent/state/progress.md` (created if missing)
- The user's reply to the current gate

## Output
`Current gate`, `Reply interpreted as`, `Next action` (`extract-features` | `run-speckit-step <step> <feature>` | `dispatch-user-story <feature> <unit>` | `none`/`done`), `Remaining gates`.

## Gate order
feature-plan → constitution (once) → for each feature: specify → clarify → plan → tasks → analyze. Part 2: each feature in order, each unit (Setup, Foundational, US1…, Polish) in order.

## Reply rules
- approve / yes / ok / continue: approved, move to the next gate
- revise: notes (or any feedback): redo the same step with the notes
- stop: pause
- Unclear reply: ask for approve / revise / stop

## Edge cases
- State file and files on disk disagree: trusts the files and logs the fix.
- New feature in the plan: adds pending rows.
- Part 2 requested before analyze is approved: next action is none, and it lists the open gates.

## Location
`.agents/pm-agent/skills/pm-progress/SKILL.md`

## Example
`Awaiting: approve clarify — 001-mcp-server`, reply "approve" → Next action: `run-speckit-step plan 001-mcp-server`.
