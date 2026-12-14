# fail-report

## Purpose
Turns a failed trace matrix into a fail report for coding-agent (RETRY), or into a fail summary for the user (STOP).

## Covers
SR4 (fail report saying where to adjust, back to coding-agent), SR6 (fail summary to the user when the loop stops).

## When to use
On a qa-agent run with a FAIL verdict, after `qa-config` apply.

## Input
The trace matrix, the QA hand-off, the qa-config decision and attempt number, and the previous reports listed in the history.

## Output
- **RETRY:** `## QA fail report`, one item per failure (Req, Expected, Actual, Adjust at file:line, Fix), ending with a ready-to-paste `Revision notes:` line. Saved to `<feature>/qa/<unit>-attempt-<n>.md`.
- **STOP:** `## QA fail summary` for the user: the attempts, what still fails, the likely root cause and next steps. Saved to `<feature>/qa/<unit>-summary.md`.

## Edge cases
- Failure with no code to point at: "Adjust at: create <path from plan.md>".
- NOT VERIFIED (environment down): tells the reader how to bring it up (`make up`) instead of suggesting a code fix.
- Never invents requirements, and never edits code.

## Location
`.agents/qa-agent/skills/fail-report/SKILL.md`

## Example
2 items (S2: return 404 for an unknown plan at `routes/plans.rs:18`; T014: add the missing test in `plan_manager.rs`) → `Revision notes: 1) … 2) …`
