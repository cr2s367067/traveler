---
name: fail-report
description: This skill should be used by the qa-agent when a unit's trace matrix verdict is FAIL, right after qa-config "apply". On a RETRY decision it turns the failed rows into an actionable "## QA fail report" for coding-agent (where to adjust, what to fix, plus a ready-to-paste "Revision notes:" line). On a STOP decision it writes a "## QA fail summary" for the user. Covers SR4 (fail report back to coding-agent) and SR6 (stop and summarise to the user). Trigger on "write the fail report", "QA failed", "send fixes back to coding-agent", "retries exhausted", "fail summary".
user-invocable: false
---

# Fail Report

Turn a FAIL trace matrix into a fix list for coding-agent (RETRY) or a fail summary for the user (STOP).

## Inputs

- Trace matrix from `trace-requirements` (Req | Expected | Code file:line | Test | Result | Evidence), Verdict FAIL.
- QA hand-off: feature dir, unit (story/phase), task lines.
- qa-config decision: `RETRY` (attempt n, retries left) or `STOP` (loop_count > max_retries).
- STOP only: previous report paths from qa-config history.

`<unit-slug>`: lowercase, hyphenated unit name (e.g. `us2-booking-search`).

## Rules

- Report only rows whose Result is FAIL or NOT VERIFIED. Never invent requirements or add scope.
- One item per row, each field one line (Fix: max two sentences). No code dumps.
- Never edit code. Only write files under `<feature dir>/qa/`.
- Edge cases:
  - FAIL row with no file:line (feature missing): `Adjust at: create <path expected by plan.md>`.
  - NOT VERIFIED (env down): `Fix:` states how to bring the env up (`make up`, then re-run QA), not a code change.

## RETRY procedure

1. For each FAIL / NOT VERIFIED row, write:
   - `Req`: ID(s), e.g. `S2 / T014 / IT / FR-003`
   - `Expected`: one line from spec/task
   - `Actual`: what the code does or what failed, with evidence (test output line or file:line)
   - `Adjust at`: file:line, or file/function to create
   - `Fix`: one or two concrete sentences
2. Order by dependency: fixes others rely on first (models before services before endpoints; env items first).
3. End with one `Revision notes:` line: a numbered list summarising every item (`1) ... 2) ...`). Coding-agent pastes it into the "Revision notes" field of its `## Coding hand-off` and re-implements only that.
4. Save to `<feature dir>/qa/<unit-slug>-attempt-<n>.md` (create `qa/` if needed) and return the same content inline.

Format:

```markdown
## QA fail report
Unit: <unit> | Feature: <feature dir> | Attempt: <n> (retries left: <k>)

### 1. <Req>
- Expected: ...
- Actual: ...
- Adjust at: ...
- Fix: ...

Revision notes: 1) ... 2) ...
```

## STOP procedure

Write and return `## QA fail summary`, saved to `<feature dir>/qa/<unit-slug>-summary.md`:

1. Unit and feature; attempts made.
2. Attempts table: `Attempt | Failures | Report path` (from qa-config history plus this run).
3. Still failing now: `Req | Expected | Actual | Adjust at`.
4. Likely root cause, one or two lines (e.g. spec ambiguity, missing dependency, env issue, same fix regressing each attempt).
5. Suggested next steps, pick what applies:
   - revise the spec/task via pm-agent
   - fix manually
   - raise `max_retries` in `.agents/qa-agent/qa-config.yaml`
   - reset QA for this unit
   - bring the env up (`make up`) if rows are NOT VERIFIED

Do not hand anything to coding-agent after STOP.

## Example (RETRY, 2 items)

```markdown
## QA fail report
Unit: US1 - Save a trip plan | Feature: specs/001-trip-plans | Attempt: 1 (retries left: 3)

### 1. S2 / T014 / FR-003
- Expected: GET /plans/{id} for an unknown id returns 404.
- Actual: `get_unknown_plan_returns_404` FAILED: got 500; `PlanManager::get_plan` unwraps `None` at crates/core/src/managers/plan_manager.rs:37.
- Adjust at: crates/core/src/managers/plan_manager.rs:37, crates/api/src/routes/plans.rs:18
- Fix: Return `CoreError::NotFound` from `get_plan` and map it to 404 in the handler.

### 2. T015
- Expected: Saving a plan invalidates its Redis cache entry.
- Actual: No invalidation in `PlanManager::save_plan`; no test covers it.
- Adjust at: crates/core/src/managers/plan_manager.rs (save_plan)
- Fix: Delete the plan's cache key after the repository write, and add a test with the fake cache.

Revision notes: 1) plan_manager.rs:37 return CoreError::NotFound for a missing plan and map it to 404 in routes/plans.rs:18 (S2, T014, FR-003). 2) Invalidate the plan cache key in PlanManager::save_plan and add a test (T015).
```
