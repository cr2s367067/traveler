# pm-agent requirements

## Original requirement
> name: pm-agent
> this agent will focus on two part, one is convert all requirement base on prd and architecture, then use https://github.github.io/spec-kit/index.html speckit to process all information to fill out all the specs, for each steps should provide the summary and what you gonna do then return for me to check and approve, then move to next steps for the speckit
>
> for second part, should grab the user stroy from the task, then pass to coding agent (i haven't created will let you know when im done, just note it here) to trigger the development, and this entire development will trigger by /speckit-implement when i use "/pm-agent implement this project for me by /speckit-implement"

## Goal
pm-agent takes `prd.md` and `architecture.md` and drives spec-kit, one approved step at a time, to fill in every spec. Then, on `/pm-agent implement … by /speckit-implement`, it hands each user story in `tasks.md` to the coding agent, so the project is built from approved specs.

## Sub-requirements
| ID | Sub-requirement | Type | Covered by |
|---|---|---|---|
| SR1 | Read `prd.md` and `architecture.md` | input | extract-features |
| SR2 | Convert their requirements into spec-kit inputs | task | extract-features |
| SR3 | Run spec-kit steps in order to fill out all specs | task | run-speckit-step |
| SR4 | Before each step: summarize the last result and what it will do next | rule | run-speckit-step, dispatch-user-story |
| SR5 | Move to the next step only after user approval | rule | pm-progress |
| SR6 | Extract the user stories from `tasks.md` | task | extract-user-stories |
| SR7 | Pass each user story to the coding agent to start development | task | dispatch-user-story |
| SR8 | Part 2 starts on `/pm-agent implement this project for me by /speckit-implement` | input | system prompt routing, trigger skill |
| SR9 | Coding agent doesn't exist yet: leave a marked placeholder | constraint | dispatch-user-story (`CODING_AGENT` section) |

## Selected versions (vote-validate, 5 judges, unanimous)
| SR | Selected | Chosen by |
|---|---|---|
| SR2 | Split into features; user approves the feature list; switch the active feature via `.specify/feature.json` | vote (10 pts) |
| SR3 | Full cycle: constitution (once) → specify → clarify → plan → tasks → analyze | user, from top 3 (15 pts) |
| SR4/5 | Summarize, end the turn and wait for approve / revise / stop; state in `.agents/pm-agent/state/progress.md` | vote (5 pts) |
| SR7 | `CODING_AGENT` placeholder; fallback `/speckit-implement` with a task filter, one unit at a time | vote (10 pts) |
| SR1, SR6, SR8, SR9 | Single version, validated 5/5 | validated |

## Decomposition
- **Inputs:** PRD, architecture, user replies at gates, the trigger text.
- **Decisions:** which part to run; which gate comes next; how to read a reply (approve / revise / stop).
- **Transformations:** docs → feature plan → specs per feature → user stories → code.
- **Outputs:** one approval-gate report per step; specs under `specs/NNN-name/`; code via `/speckit-implement`.
- **Failure modes:** missing docs, spec-kit errors, CRITICAL findings from analyze, unfinished tasks after implement, part 2 requested before specs are approved.

## Coding agent
Connected on 2026-12-09: `/coding-agent` (`.agents/coding-agent/`). The hand-off format is in the system prompt's `# Hand-off to coding-agent` section, and the call is in the `## CODING_AGENT` section of `.agents/pm-agent/skills/dispatch-user-story/SKILL.md`.
