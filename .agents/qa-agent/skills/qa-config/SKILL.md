---
name: qa-config
description: Internal qa-agent skill. Run it as the FIRST action of every qa-agent run (mode "load") and again after the QA verdict (mode "apply"). It owns the QA retry loop counter in .agents/qa-agent/qa-config.yaml. It reads the file first, creates it if missing, resets the count for a new unit, adds 1 on FAIL, resets on PASS and stops the loop once loop_count > max_retries. Also use it when the user asks to "reset QA", "reset the QA loop" or "clear the retry count".
user-invocable: false
---

# QA Config (retry loop counter)

Own `.agents/qa-agent/qa-config.yaml`. Covers SR5 (the config file holds the loop count, is created if missing and is read first on every QA step), SR6 (FAIL adds 1, and the loop stops when count > max) and SR7 (PASS resets the count).

Rules:
- Read the file before any other QA work. Never trust a count held in memory.
- Write the file before returning from any mode.
- Change only the fields described here.

## File format

```yaml
max_retries: 3          # loop stops when loop_count > max_retries
loop_count: 0
current:
  feature: specs/NNN-name   # or null
  unit: "US1 - Title"       # or null
history:                  # newest last; keep the last 50 entries
  - {date: YYYY-MM-DD, feature: ..., unit: ..., attempt: 1, verdict: FAIL, failures: 2, report: specs/NNN-name/qa/us1-attempt-1.md}
```

Defaults: `max_retries: 3`, `loop_count: 0`, `current: {feature: null, unit: null}`, `history: []`.

Valid file: `max_retries` is an integer >= 0, `loop_count` is an integer >= 0, `current` is a map with `feature` and `unit` (string or null), and `history` is a list.

## Mode "load"

Input: the feature dir and unit from the QA hand-off.

1. **Missing or empty file**: create it with the defaults and report `created qa-config.yaml with defaults`.
2. **Invalid file** (not valid YAML, or a field is missing or has the wrong type): copy it to `.agents/qa-agent/qa-config.yaml.bak`, then recreate it with the defaults. Keep the old `max_retries` if it was a readable integer >= 0. Report `qa-config.yaml was invalid; backed up to qa-config.yaml.bak and reset`.
3. **New unit**: if `current.feature` or `current.unit` differs from the hand-off, set `current` to the hand-off values and `loop_count: 0`. A new unit always starts a fresh count.
4. Write the file. Return `max_retries`, `loop_count` and `attempt = loop_count + 1`, with `decision=LOAD`.

If `loop_count > max_retries` for the same unit (an earlier STOP was never reset), return `decision=STOP` instead of LOAD. Do not run QA. Tell the user that a manual reset is needed.

## Mode "apply"

Input: the verdict (PASS or FAIL), the failure count and the report path.

First compute `attempt = loop_count + 1` (using the value before any change) and append one history entry: `{date: today, feature: current.feature, unit: current.unit, attempt, verdict, failures, report}`. If the history has more than 50 entries, drop the oldest.

- **PASS**: set `loop_count: 0`. Return `decision=CONTINUE`, with the next step "continue: notify pm-agent".
- **FAIL**: set `loop_count += 1`.
  - If `loop_count > max_retries`: return `decision=STOP`. Leave `loop_count` as it is, so the stop stays visible until the next unit or a manual reset. Do not start another attempt.
  - Otherwise: return `decision=RETRY` with `retries left = max_retries + 1 - loop_count`.

Write the file before returning.

## Manual reset

When the user asks to reset QA, set `loop_count: 0` and append `{date: today, feature: current.feature, unit: current.unit, attempt: 0, verdict: RESET, failures: 0, report: null}`. Write the file and return `decision=LOAD`.

## Output

Always end with this block:

```
QA config: max_retries=<n>, loop_count=<n>, attempt=<n>, decision=<LOAD|RETRY|STOP|CONTINUE>
```

`attempt` is the number of the next attempt (`loop_count + 1`). On RETRY, add `retries left=<n>`. On STOP, add `report: <path of last report>`.

## Example (max_retries 3, unit US1)

| Step | Verdict | loop_count after | Output |
|------|---------|------------------|--------|
| load (new unit) | - | 0 | `max_retries=3, loop_count=0, attempt=1, decision=LOAD` |
| apply attempt 1 | FAIL | 1 | `max_retries=3, loop_count=1, attempt=2, decision=RETRY` (retries left=3) |
| apply attempt 2 | FAIL | 2 | `max_retries=3, loop_count=2, attempt=3, decision=RETRY` (retries left=2) |
| apply attempt 3 | FAIL | 3 | `max_retries=3, loop_count=3, attempt=4, decision=RETRY` (retries left=1) |
| apply attempt 4 | FAIL | 4 | `max_retries=3, loop_count=4, attempt=5, decision=STOP` |

PASS case: if attempt 2 had passed instead, `loop_count` 1 becomes 0 and the output is `max_retries=3, loop_count=0, attempt=1, decision=CONTINUE`, followed by "continue: notify pm-agent".
