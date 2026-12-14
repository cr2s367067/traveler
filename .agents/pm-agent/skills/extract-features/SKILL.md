---
name: extract-features
description: This skill should be used by the pm-agent at the start of part 1 when .agents/pm-agent/state/feature-plan.md does not exist, or when the user asks to "re-plan features", "split the PRD into features", "redo the feature plan", or gives feedback on a previous feature plan. It reads the PRD and architecture docs (SR1) and converts their requirements into an approved, traced list of spec-kit features, each with the exact text to pass to /speckit-specify (SR2).
user-invocable: false
---

# Extract Features

Turn the PRD and architecture docs into a traced feature plan for spec-kit, then stop at the approval gate.

## Inputs

- PRD path (default: `prd.md` at project root)
- Architecture path (default: `architecture.md` at project root)
- Optional: user feedback on an existing `.agents/pm-agent/state/feature-plan.md`

Always read the files at runtime. Never rely on remembered or hard-coded content.

## Procedure

1. **Read both docs fully.** If either file is missing, stop and ask the user for its path. Do not continue with one doc.
2. **List requirements.** Extract every requirement as an ID plus a one-line statement and its source section, using the docs' own headings, e.g. `R07 — PRD §2 step 3`, `R15 — arch §6.1`. Cover all PRD sections (architecture diagram, service goal, service process and steps, view process) and all architecture sections (overview, tech stack, components incl. MCP tools, OpenAPI, DB schema, request/data flow incl. write path, read path, data ownership).
3. **Group into features.** Each feature is one independently deliverable user-facing capability or component (e.g. MCP server tools, plan storage/DB, site viewer). Do not produce one giant feature unless the project is truly tiny. Name each feature in short kebab-case.
4. **Order.** Sort by dependency first (a feature comes after what it depends on), then priority: P1 = MVP, P2 = important, P3 = nice to have.
5. **Write specify inputs.** For each feature, write the exact text for `/speckit-specify`:
   - What the feature is and why it exists
   - User-facing behaviour (who does what, what they see)
   - In scope / Out of scope
   - Traced requirement IDs
   No tech-stack or implementation decisions (those belong in `/speckit-plan`), except constraints the docs state explicitly; quote those as constraints with their source section.
6. **Open questions.** Put every architecture "Open points" item in Open questions. Do not guess an answer.
7. **Check traceability.** Every requirement maps to exactly one feature, or is listed as out of scope with a reason. Fix duplicates and gaps before writing output.

## Edge cases

- **Missing doc**: ask for the path; do nothing else.
- **Requirement fits nowhere**: mark it out of scope with a reason and flag it in the summary.
- **PRD vs architecture contradiction**: add an open question citing both sections (e.g. "PRD §3 says X; arch §6.2 says Y"). Do not pick a side.
- **User feedback given**: revise the existing plan instead of starting over. Keep feature numbers and names stable where possible; append new features rather than renumbering.

## Output

Write `.agents/pm-agent/state/feature-plan.md` (create the folder if needed) with exactly these sections:

```markdown
# Feature Plan

Sources: <prd path>, <architecture path>

## Features

| # | Feature name | Priority | Depends on | Traced requirements |
|---|--------------|----------|------------|---------------------|

## Specify inputs

### 1. <feature-name>

<exact /speckit-specify text>

## Traceability

| Requirement | Source | Feature |
|-------------|--------|---------|
| R01 | PRD §1 | 1 plan-storage |
| R09 | arch §2 | out of scope: <reason> |

## Open questions

- <question> (source: <section(s)>)
```

Example Features table (2 features):

| # | Feature name | Priority | Depends on | Traced requirements |
|---|--------------|----------|------------|---------------------|
| 1 | plan-storage | P1 | — | R03, R11, R15, R18 |
| 2 | site-viewer | P1 | 1 | R06, R07, R16 |

## Return to the approval gate

After writing the file, return a short summary only:

- Feature count
- The Features table
- Open questions (and any flagged out-of-scope requirements)

Wait for user approval or feedback. On feedback, rerun this skill in revise mode. Do not run `/speckit-specify` until the plan is approved.
