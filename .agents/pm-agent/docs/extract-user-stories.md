# extract-user-stories

## Purpose
Extracts the ordered work units (Setup, Foundational, each user story, Polish), with their tasks, from a feature's `tasks.md`, ready to hand to the coding agent.

## Covers
SR6 (grab the user stories from the tasks).

## When to use
In part 2, once per feature, after that feature's analyze gate is approved.

## Input
The feature's specs directory, e.g. `specs/002-plan-storage/`

## Output
- A table: Unit | Priority | Tasks | Open/total | Checkpoint
- One hand-off block per open unit: goal, independent test (from `spec.md`) and the exact task lines

## Format it reads
`- [ ] T012 [P] [US1] …` lines under phases such as `## Phase N: User Story k - Title (Priority: Pk)`, as defined in `.specify/templates/tasks-template.md`.

## Edge cases
- No `tasks.md`: stops.
- Task tagged for a story with no phase heading: attached to that story and flagged.
- Malformed lines: listed under "Unparsed lines".
- All tasks already `[x]`: unit marked done and skipped.

## Location
`.agents/pm-agent/skills/extract-user-stories/SKILL.md`

## Example
Input: `specs/001-mcp-server/`

Output: Setup (T001–T003, 3/3 open) → Foundational (T004–T009) → US1 "Create a plan via MCP" (P1, T010–T017) → US2 … → Polish.
