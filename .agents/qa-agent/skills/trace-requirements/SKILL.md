---
name: trace-requirements
description: This skill should be used by the qa-agent on every run, right after qa-config "load", to check that the coding-agent's completed code really meets the unit's requirements. It takes the "## QA hand-off" block (Coding hand-off + Coding result), traces each acceptance scenario, the independent test, each task and referenced FR-xxx to code (file:line) and a covering test, runs the tests, and returns a trace matrix with Verdict PASS, FAIL or INVALID. Covers "trace requirements", "requirements traceability", "does the code meet the spec", "verify the unit", "compare requirements with code".
user-invocable: false
---

# Trace Requirements

Verify a completed spec-kit unit against its requirements: trace every requirement to implementing code and a covering test, run them, and judge each one. Covers SR1 (coding-agent output + unit requirements as input) and SR3 (compare requirements with completed code).

## Input

The `## QA hand-off` block, made of two parts:

- `## Coding hand-off`: Feature dir, Unit, Goal, Independent test, Revision notes, Tasks.
- `## Coding result`: tasks completed / not completed, files changed, path mappings, independent test, quality gate, checklist, ponytail review, issues.

## Procedure

### 1. Validate input

Check that both parts are present and the Feature dir (e.g. `specs/NNN-name/`) exists with a `spec.md`. If anything is missing, stop and return:

```
Verdict: INVALID
Missing: <each missing part or path>
```

INVALID is not a FAIL; it means the hand-off must be resent.

### 2. Build the requirement list

From `<feature-dir>/spec.md` and the hand-off:

- **S1, S2, ...**: each numbered Given/When/Then item under "**Acceptance Scenarios**:" in the unit's `### User Story k - Title (Priority: Pk)` section.
- **IT**: the story's "**Independent Test**:" line (or the hand-off's Independent test).
- **T-IDs**: each task line from the hand-off, e.g. `- [x] T012 [P] [US1] ...`.
- **FR-xxx**: every functional requirement the story or its tasks reference.

Setup / Foundational / Polish units have no story: use the task lines and the phase checkpoint from `tasks.md` only.

### 3. Find evidence per requirement

- **Code**: locate the implementing code as `file:line`. Use the Coding result's files changed and path mappings first, then grep. Read the code and confirm it does what the requirement says; do not trust function or file names alone.
- **Test**: locate a test that exercises the behaviour (test name + file). Read its assertions to confirm it covers this requirement.

### 4. Run

- Rust: `cargo test -p <crate>` for each crate touched (`core`, `travel-data`, `api`, `mcp`; check the package names in each `Cargo.toml`).
- Web: `cd web && bun run test` (scope to touched feature files when possible).
- The independent test, as described in the IT line.

Record each command and a one-line result (e.g. `42 passed, 0 failed`). A test that fails: rerun once; if results differ, mark it flaky and report both.

### 5. Judge each requirement

- **PASS**: behaviour present and correct, covered by a passing test.
- **FAIL**: behaviour missing or wrong; no test for new behaviour; task marked `[x]` but not implemented; covering test failing.
- **NOT VERIFIED**: cannot run (env down, service unavailable). Counts as FAIL with reason "not verifiable" unless the user waives it.

### 6. Unit-level fails

Also FAIL the unit (add a row) if:

- A hand-off task is still `[ ]` without a stated blocked reason.
- The Coding result reports a quality-gate failure caused by this unit's changes.

## Edge cases

- **Ambiguous requirement**: judge against the most literal reading of spec.md, note the ambiguity in Evidence; do not FAIL on interpretation alone.
- **Out-of-scope changes**: code changed outside the unit's tasks gets a note under the matrix; not a FAIL unless it breaks a test.
- **Flaky test**: rerun once, report both results; a test that fails on either run is FAIL with "flaky" in Evidence.

## Output

```
## Trace matrix

| Req | Expected (short) | Code (file:line) | Test | Result | Evidence |
|-----|------------------|------------------|------|--------|----------|
| ... |

Verdict: PASS
Commands run:
- <command> -> <one-line result>
Notes:
- <ambiguities, out-of-scope changes, flaky reruns>
```

`Verdict: PASS` only when every row is PASS; otherwise `Verdict: FAIL (<n> failures)` where n counts FAIL and NOT VERIFIED rows.

## Example

```
## Trace matrix

| Req | Expected (short) | Code (file:line) | Test | Result | Evidence |
|-----|------------------|------------------|------|--------|----------|
| S1 | Valid trip saved, 201 returned | crates/api/src/routes/trips.rs:48 | create_trip_returns_201 (crates/api/tests/trips.rs) | PASS | handler persists via TripRepo::insert; test asserts 201 + body |
| S2 | Empty destination rejected with 400 | crates/api/src/routes/trips.rs:52 | none | FAIL | no validation of destination; no test for the error path |
| IT | Create trip in UI, appears in list | web/src/features/trips/TripForm.tsx:31 | TripForm.test.tsx "adds trip to list" | PASS | bun run test: 12 passed |

Verdict: FAIL (1 failures)
Commands run:
- cargo test -p api -> 18 passed, 0 failed
- cd web && bun run test -> 12 passed, 0 failed
```
