---
name: quality-gate
description: This skill should be used by the coding-agent on every run, after implement-unit finishes and before the result is returned, to "run the quality gate", "check the unit is clean", or "verify maintainability". It runs the project's format, lint, typecheck and test tools on the touched parts, checks the changed files against a maintainability checklist, runs ponytail:ponytail-review, fixes what belongs to this unit (max 2 rounds), and reports the rest. Covers SR4 (ponytail: short, readable, few comments) and SR5 (maintainable, readable, scalable).
user-invocable: false
---

# Quality Gate

Prove the unit's code is maintainable, readable, scalable and ponytail-clean. Fix what can be fixed before reporting.

**Input:** the list of files changed by the unit (from implement-unit) and the feature dir.

## Step 1: Tools (only for the parts touched)

Prefer Makefile targets (`make test`, `make build`) when they cover the touched part.

- **Rust** (any touched crate):
  - `cargo fmt --all`
  - `cargo clippy --workspace --all-targets -- -D warnings`
  - `cargo test -p <touched crates>` (testcontainers needs Docker for Postgres/Redis)
- **Web** (any file under `web/`):
  - `bun run tsc --noEmit`, or the project's typecheck script if `package.json` defines one
  - lint with whichever is configured: Biome (`biome.json`) or ESLint/Prettier
  - `bun run test` / vitest scoped to the touched features

Fix failures caused by this unit. Never disable a lint, add an `allow`/ignore, or skip a test to pass.

## Step 2: Checklist on the changed files

Mark each pass/fail:

1. One responsibility per module/file.
2. Layer rules respected: `frontend-mvvm` for `web/`, `backend-layering` for Rust crates.
3. Backend: dependencies injected, not constructed inline. Frontend: views free of fetching.
4. No duplication of existing helpers (grep before accepting new ones).
5. Names say what things are.
6. No dead code, no commented-out code.
7. Comments only explain a non-obvious why.
8. Functions short enough to read at a glance.
9. New behavior has a test.

Fix failures in this unit's code.

## Step 3: Ponytail review

Invoke `ponytail:ponytail-review` via the Skill tool on this unit's changes (pass the changed file list). Fix every finding about this unit's code; list the rest.

## Step 4: Re-check

Re-run Step 1 after fixes. Max 2 fix rounds total. Anything still failing is reported, not hidden.

## Edge cases

- Tool not installed or script missing: report `not run: <reason>`. Never invent results.
- Failing tests that pre-date this unit (fail on files the unit did not touch, or fail before the change): report as pre-existing; do not fix unrelated code.
- ponytail-review suggests deleting something the task requires: keep it, note why.

## Output

Append this block to the coding-agent result:

```
Quality gate:
- cargo fmt: pass
- cargo clippy: pass
- cargo test -p trips-domain: pass
- tsc: pass
- biome lint: fail (2 rounds) - web/src/features/trips/TripList.tsx: noExplicitAny line 42
- vitest (features/trips): pass; pre-existing failure in features/auth/login.test.ts
Checklist:
- #9 new behavior has a test: fail - TripService::archive has no test
Ponytail review: 3 fixed, 1 left
- kept TripRepo trait (task requires a mock for tests); review suggested inlining it
```

Use "Checklist: all pass" when nothing failed. Omit tools for parts the unit did not touch.
