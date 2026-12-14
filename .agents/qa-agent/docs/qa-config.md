# qa-config

## Purpose
Owns the QA retry counter in `.agents/qa-agent/qa-config.yaml`: always read first, created if missing, reset on a new unit, +1 on fail, reset on pass, and a stop once the count is over the limit.

## Covers
SR5 (config read first, created if missing), SR6 (fail +1, stop when over the limit), SR7 (pass resets).

## When to use
- **load:** the first action of every qa-agent run
- **apply:** after the verdict

## Input
- **load:** the feature dir and unit from the QA hand-off
- **apply:** the verdict (PASS or FAIL), the failure count, the report path

## Output
`QA config: max_retries=<n>, loop_count=<n>, attempt=<n>, decision=<LOAD|RETRY|STOP|CONTINUE>`

## File
```yaml
max_retries: 3
loop_count: 0
current: {feature: null, unit: null}
history: []
```

## Edge cases
- Missing or empty file: created with the defaults.
- Corrupt file: backed up to `.bak` and recreated, keeping `max_retries` if it was readable.
- New unit: `loop_count` resets to 0.
- The user asks to reset QA: `loop_count` goes to 0 and the reset is logged.

## Location
`.agents/qa-agent/skills/qa-config/SKILL.md`

## Example
`max_retries` 3, US1 fails 4 times → RETRY, RETRY, RETRY, STOP (`loop_count` 1, 2, 3, 4). A PASS resets it to 0.
