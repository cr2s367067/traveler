# coding-agent requirements

## Original requirement
> help me complete this coding agent
> 1. use the output as input from pm-agent (help me update the system prompt under pm-agent for output will be the input for coding agent)
> 2. base on the user story to complete the task
> 3. use https://github.com/dietrichgebert/ponytail 's skill to make sure the code quality is short and readable and less comment
> 4. for the code quality should follow with maintainable, readable, scalable
> 5. for the frontend pattern should use MVVM, backend use src with management, injection style or factory style for it, to make the folder structure clean and code easier to read

## Goal
coding-agent takes one `## Coding hand-off` block from pm-agent and produces tested, ponytail-clean code for that unit: MVVM on the frontend, managers with injection and a factory on the backend. It returns a `## Coding result` so pm-agent can report the unit and move on.

## Sub-requirements
| ID | Sub-requirement | Type | Covered by |
|---|---|---|---|
| SR1 | Take pm-agent's hand-off as input | input | implement-unit |
| SR2 | pm-agent's output is the coding agent's input | task | pm-agent system prompt `# Hand-off to coding-agent`, pm-agent `dispatch-user-story` `## CODING_AGENT` |
| SR3 | Complete the unit's tasks from the user story | task | implement-unit |
| SR4 | ponytail: short, readable, few comments | rule | implement-unit (ponytail mode), quality-gate (ponytail-review) |
| SR5 | Maintainable, readable, scalable | rule | quality-gate |
| SR6 | Frontend MVVM | rule | frontend-mvvm |
| SR7 | Backend `src/` with a manager layer, injection or factory style | rule | backend-layering |
| SR8 | Clean folder structure | rule | frontend-mvvm, backend-layering |
| SR9 | Report tasks done, files changed and test results to pm-agent | output | system prompt `# Output` |

## Selected versions (vote-validate, 3 judges, unanimous)
| SR | Selected | Chosen by |
|---|---|---|
| SR2 | pm-agent invokes `/coding-agent` inline with the hand-off block; only the `CODING_AGENT` section changes | vote (6 pts) |
| SR3 | Tests first, in tasks.md order; tick each `[x]` when its own check passes; run the independent test at the end | vote (3 pts) |
| SR4 | `/ponytail:ponytail` while coding, plus `/ponytail:ponytail-review` before reporting | vote (6 pts) |
| SR6 | `web/src/features/<f>/{model,viewmodel,view}`, with TanStack Query and openapi-fetch in the model | vote (6 pts) |
| SR7 | Crate `src/{managers,repositories,routes\|tools}`, `Arc<dyn Trait>` constructor injection, one `AppState::build` factory | vote (6 pts) |
| SR1, SR5, SR8, SR9 | Single version, validated 3/3 | validated |

## Decomposition
- **Inputs:** the hand-off block, the feature's spec-kit files, the constitution.
- **Decisions:** where each file belongs (frontend or backend tree); which check proves a task; whether to fix or report a quality finding.
- **Transformations:** task lines → tests → code → ticked tasks.
- **Outputs:** code, updated `tasks.md`, and a `## Coding result` block.
- **Failure modes:** invalid hand-off, a task contradicting the plan, a dependency on an unbuilt unit, environment down, quality checks still failing after 2 rounds.
