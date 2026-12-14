# quality-gate

## Purpose
After a unit is implemented, proves the code is maintainable, readable, scalable and ponytail-clean, and fixes what it can before reporting.

## Covers
SR4 (ponytail review), SR5 (maintainable, readable, scalable).

## When to use
On every coding-agent run, after `implement-unit` and before the result is returned.

## Input
The files changed by the unit, and the feature dir.

## Output
- **Quality gate:** pass or fail per tool (cargo fmt, clippy `-D warnings`, cargo test; tsc, Biome or ESLint, Vitest), for the touched parts only
- **Checklist:** only the failures, or "all pass"
- **Ponytail review:** N fixed, M left

## Checklist
One responsibility per file · layer rules respected · dependencies injected, views free of fetching · no duplicated helpers · clear names · no dead or commented-out code · comments only explain a non-obvious why · short functions · new behavior has a test.

## Edge cases
- Tool missing: reports "not run: <reason>".
- Failures from before this unit: reported as pre-existing, not fixed.
- Review suggests removing something a task requires: kept, with the reason noted.
- Never disables a lint, adds an allow, or skips a test; at most 2 fix rounds.

## Location
`.agents/coding-agent/skills/quality-gate/SKILL.md`

## Example
Quality gate: fmt pass, clippy pass, cargo test pass, Biome fail (`noExplicitAny`). Checklist: "#9 new behavior has a test" fails. Ponytail review: 3 fixed, 1 left (trait kept for test fakes).
