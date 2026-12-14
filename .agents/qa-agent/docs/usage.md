# qa-agent usage

Works only in this project. The trigger skill is `.claude/skills/qa-agent/SKILL.md`. It reads `.agents/qa-agent/prompt/system-prompt.md` and runs in the main conversation.

## How it runs
- **Normally:** coding-agent calls `/qa-agent` after every unit with a `## QA hand-off` (its Coding hand-off followed by its Coding result).
- **By hand:** `/qa-agent` followed by a QA hand-off block.
- **Reset:** `/qa-agent reset` sets `loop_count` back to 0.

## The loop
```
pm-agent ──Coding hand-off──► coding-agent ──QA hand-off──► qa-agent
                                   ▲                           │
                                   └──── FAIL + fail report ───┤
pm-agent ◄──Coding result (QA: PASS / STOP)── coding-agent ◄───┘ PASS / STOP
```
- Every FAIL adds 1 to `loop_count`. When `loop_count` > `max_retries` (3), the loop stops and you get a fail summary.
- A PASS resets the count. A new unit starts at 0.

## Config
`.agents/qa-agent/qa-config.yaml`: change `max_retries` to allow more or fewer retries.

## Reports
`specs/NNN-name/qa/<unit>-attempt-<n>.md` (fail reports) and `<unit>-summary.md` (the stop summary).

## Example
`/qa-agent` with a QA hand-off for US1 where scenario 2 isn't implemented.

Expected result: `## QA result: FAIL`, attempt 1 of 4, retries left 3, with a fail report pointing to `crates/api/src/routes/plans.rs:18` and a `Revision notes:` line for coding-agent.
