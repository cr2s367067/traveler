# trace-requirements

## Purpose
Checks that the completed code meets the unit's requirements, by tracing each requirement to code and a test and then running them.

## Covers
SR1 (take coding-agent's output plus the unit's requirements as input), SR3 (compare the requirements with the completed code).

## When to use
On every qa-agent run, after `qa-config` load.

## Input
The `## QA hand-off` block: the `## Coding hand-off` followed by the `## Coding result`.

## Output
- A `## Trace matrix` table: Req | Expected | Code (file:line) | Test | Result | Evidence
- `Verdict: PASS` or `Verdict: FAIL (<n> failures)`
- `Commands run:` the commands it ran

## What it checks
- Each acceptance scenario of the story (S1…), the independent test (IT), each task line (T-IDs) and the FR-xxx items it references
- Setup, Foundational and Polish units: their task lines and checkpoint
- The unit fails on: missing or wrong behaviour, new behaviour with no test, a task ticked but not implemented, a failing test, an unticked task with no reason, or a quality-gate failure caused by this unit

## Edge cases
- Hand-off incomplete: verdict INVALID (doesn't count as a fail).
- Can't run because the environment is down: NOT VERIFIED, which counts as a fail.
- Ambiguous spec: judged on the most literal reading, and noted.
- Flaky test: rerun once, and both results reported.

## Location
`.agents/qa-agent/skills/trace-requirements/SKILL.md`

## Example
S1 PASS (`plan_manager.rs:42`, `get_plan_returns_cached`) · S2 FAIL (no 404 for an unknown id) · IT PASS → `Verdict: FAIL (1 failure)`.
