# run-speckit-step

## Purpose
Runs exactly one spec-kit step for one feature, then writes the approval-gate report: what the step did and what comes next.

## Covers
SR3 (run spec-kit steps in order), SR4 (summary plus next-step plan before continuing).

## When to use
In part 1, when `pm-progress` returns `run-speckit-step <step> <feature>` and the user has approved.

## Input
- Step: `constitution` | `specify` | `clarify` | `plan` | `tasks` | `analyze`
- Feature number and name from `feature-plan.md` (not needed for constitution)
- Optional revision notes

## Output
Approval-gate report: `## Step done`, `## Issues`, `## Next`, and the reply line (approve / revise: notes / stop). pm-agent then ends its turn.

## Order
constitution runs once for the whole project, then specify → clarify → plan → tasks → analyze for each feature. It switches the active feature in `.specify/feature.json` before clarify, plan, tasks and analyze. It never runs implement.

## Edge cases
- spec-kit error: reported under Issues, and the step doesn't advance.
- CRITICAL finding from analyze: recommends revising the earlier step it names.
- Revision notes given: re-runs the same step with them.
- No `feature-plan.md`: stops and says `extract-features` must run first.

## Location
`.agents/pm-agent/skills/run-speckit-step/SKILL.md`

## Example
Input: `plan`, `002-plan-storage`

Output: "Step done: plan — 002-plan-storage" (plan.md, data-model.md, contracts/ created), Issues: None, "Next: tasks — 002-plan-storage", then the reply line.
