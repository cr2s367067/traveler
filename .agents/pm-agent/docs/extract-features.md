# extract-features

## Purpose
Turns `prd.md` and `architecture.md` into a traced list of spec-kit features, each with the exact text to pass to `/speckit-specify`.

## Covers
SR1 (read PRD and architecture), SR2 (convert requirements into spec-kit inputs, split into features).

## When to use
At the start of part 1, when `.agents/pm-agent/state/feature-plan.md` doesn't exist, or when the user asks to re-plan the features.

## Input
- PRD and architecture paths (default `prd.md` and `architecture.md` at the project root)
- Optional user feedback on an earlier feature plan

## Output
- Writes `.agents/pm-agent/state/feature-plan.md` with these sections: Features (# | name | priority | depends on | traced requirements), Specify inputs, Traceability, Open questions
- Returns a short summary for the feature-plan approval gate

## Edge cases
- Missing doc: asks for the path.
- Requirement that fits no feature: listed as out of scope, with a reason.
- PRD and architecture contradict each other: open question citing both sections.
- Feedback given: revises the plan and keeps numbering stable.

## Location
`.agents/pm-agent/skills/extract-features/SKILL.md`

## Example
Input: `prd.md`, `architecture.md`

Output: `001-mcp-server` (P1, traced to PRD §2 and arch §3) · `002-plan-storage` (P1, depends on 001, arch §5 and §6.1) · `003-site-viewer` (P2, PRD §3 and arch §6.2). Open questions: arch "Open points".
