---
name: run-speckit-step
description: This skill should be used by the pm-agent (part 1) when pm-progress reports that the next action is a spec-kit step ("constitution", "specify", "clarify", "plan", "tasks", or "analyze") and the user has approved it, or when the user replies "revise: <notes>" for the current step. It runs exactly one spec-kit step for one feature via the matching /speckit-* skill, then produces the approval-gate report (summary, issues, what happens next) and stops for approval.
user-invocable: false
---

# Run One Spec-Kit Step

Run exactly ONE spec-kit step, report the result, and stop at the approval gate. Covers SR3 (run spec-kit steps in order to fill out all specs) and SR4/SR5 (summarize the result, state what happens next, continue only after approval).

## Inputs

- **Step**: one of `constitution | specify | clarify | plan | tasks | analyze`.
- **Feature**: number + name from `.agents/pm-agent/state/feature-plan.md` (not needed for `constitution`).
- **Revision notes** (optional): user notes from `revise: <notes>`; re-run the same step with them.

## Fixed Order

1. `constitution`: runs ONCE for the whole project, before any feature.
2. Per feature, in order: `specify` -> `clarify` -> `plan` -> `tasks` -> `analyze`.

Never run two steps in one turn. Never run `/speckit-implement` (nor checklist or converge).

## Preconditions

- If `.agents/pm-agent/state/feature-plan.md` is missing (and step is not `constitution`): stop, report "feature-plan.md not found; extract-features must run first", and end the turn.
- If the step is out of order (for example `plan` before `specify` for this feature, or any feature step while `.specify/memory/constitution.md` is still the blank template), do not run it; report the mismatch in Issues and name the correct next step.

## Procedure

### constitution
1. Read `prd.md` and `architecture.md` (at the project root). Extract project goals, tech constraints (stack, platforms, hosting), and quality bars (testing, performance, security, accessibility).
2. Build a principles argument: a short numbered list of principles, each one line with its rationale. Append revision notes if given.
3. Invoke the Skill tool with `speckit-constitution` and that argument.

### specify
1. Copy the feature's exact "Specify input" text from `feature-plan.md`. Append revision notes if given.
2. Invoke the Skill tool with `speckit-specify` and that text.
3. Record the created `specs/NNN-name` directory (from the skill output or `.specify/feature.json` `feature_directory`) in `feature-plan.md` as a `Specs dir: specs/NNN-name` line at the top of that feature's "Specify inputs" subsection. Other skills read the directory from there.

### clarify | plan | tasks | analyze
1. Make this feature the active one. Read `.specify/feature.json`; if `feature_directory` differs from this feature's `specs/NNN-name` directory, update only that key (keep all other keys). `.specify/scripts/bash/common.sh` resolves the active feature from `SPECIFY_FEATURE_DIRECTORY` or this key.
2. Invoke the Skill tool with `speckit-<step>`, passing:
   - revision notes, if any;
   - for `plan` only: the relevant `architecture.md` sections (tech stack, components, OpenAPI, DB schema) as guidance text.
3. `clarify` asks the user up to 5 questions itself; let it run, then report. `analyze` is read-only; do not edit files after it.

### Collect results
- Files created or changed (paths).
- Key decisions made by the step.
- Open issues and remaining `[NEEDS CLARIFICATION]` markers (grep the feature's spec/plan).
- For `analyze`: findings grouped by severity (CRITICAL, HIGH, MEDIUM, LOW).

## Edge Cases

- **Command error or prerequisite script fails**: report the error text in Issues; do not advance. Next stays the same step (recommend `revise` once the cause is fixed).
- **analyze reports CRITICAL issues**: recommend `revise` on the earlier step that owns the problem (spec -> `specify`/`clarify`, design -> `plan`, coverage -> `tasks`) and name it in Next.
- **Revision notes given**: re-run the same step with the notes; do not move to the next step.
- **After `analyze` with no CRITICAL issues**: Next is `specify` for the next feature in `feature-plan.md`, or "all features specified" if none remain.

## Output: Approval-Gate Report

Emit exactly this markdown, then end the turn (the pm-agent waits for the reply):

```markdown
## Step done: <step> — <feature>
- <3-6 bullets: what was produced, key decisions>
- Files: <paths created/changed>

## Issues
- <errors, [NEEDS CLARIFICATION] markers, analyze findings by severity>  (or "None")

## Next: <next step> — <feature>
- <2-4 bullets: what it will do and the inputs it will use>

Reply **approve** to continue, **revise: <notes>** to redo this step, or **stop**.
```

## Example

```markdown
## Step done: plan — 002-plan-storage
- Generated implementation plan for trip plan persistence (save, list, load, delete).
- Chose PostgreSQL `trip_plans` table with JSONB `itinerary` column, per architecture.md DB schema.
- Added REST contract: `GET/POST /api/plans`, `GET/DELETE /api/plans/{id}`.
- Constitution check passed (test-first, no new external services).
- Files: specs/002-plan-storage/plan.md, research.md, data-model.md, contracts/plans.openapi.yaml, quickstart.md

## Issues
- 1 [NEEDS CLARIFICATION] in plan.md: retention period for deleted plans (soft vs hard delete).

## Next: tasks — 002-plan-storage
- Run /speckit-tasks to turn plan.md into a dependency-ordered tasks.md.
- Inputs: plan.md, data-model.md, contracts/, quickstart.md in specs/002-plan-storage/.

Reply **approve** to continue, **revise: <notes>** to redo this step, or **stop**.
```
