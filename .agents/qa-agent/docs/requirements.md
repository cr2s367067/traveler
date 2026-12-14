# qa-agent requirements

## Original requirement
> help me complete the qa-agent
> 1. coding-agent's output will be the qa-agent's input (for coding agent help me update sytem prompt to trigger qa agnet when the output send to qa agnet)
> 2. for this agent will use current requirement from the user story then comparing the completed code, if its not compariable will return it base to coding-agent by generated the fail report, and let code agent know where should adjust
> 3. for qa-agent will need to intial, qa-config.yaml, in this yaml file will contain the loop count, when result from coding agent and requirement from pm agent, qa agent tested then fail, loop count will count +1, if loop count > 3 will stop entire loop then provide the fail summary to user, if pass will rest the count, when the steps is on qa part first file will need to check qa-config.yaml.
> 4. if all good will noify pm agent to next request

## Goal
qa-agent takes coding-agent's result together with the unit's requirements and checks them against each other. It sends a fail report back to coding-agent, stops after too many retries, or tells pm-agent the unit is done, so only code that meets the user story moves on.

## Sub-requirements
| ID | Sub-requirement | Type | Covered by |
|---|---|---|---|
| SR1 | Take coding-agent's output, plus the unit's requirements, as input | input | trace-requirements |
| SR2 | coding-agent sends its result to qa-agent | task | coding-agent system prompt (Analysis step 6, `QA` output line) |
| SR3 | Compare the user story's requirements with the completed code | task | trace-requirements |
| SR4 | Fail report saying where to adjust, back to coding-agent | output | fail-report |
| SR5 | `qa-config.yaml` with a loop count: created if missing, read first on every QA step | rule | qa-config |
| SR6 | Fail: +1; count > 3: stop and show the user a fail summary | rule | qa-config, fail-report |
| SR7 | Pass: reset the count | rule | qa-config |
| SR8 | All good: tell pm-agent to go on to the next request | output | system prompt `# Output` (`QA result: PASS`), pm-agent `dispatch-user-story` |

## Selected versions (vote-validate, 3 judges, unanimous)
| SR | Selected | Chosen by |
|---|---|---|
| SR2 | coding-agent runs the loop: send to QA, fix on FAIL, return to pm-agent on PASS or STOP | vote (6 pts) |
| SR3 | Trace matrix: each scenario, the independent test and each task line → code file:line plus a test; run them | vote (6 pts) |
| SR5 | `.agents/qa-agent/qa-config.yaml` (`max_retries`, `loop_count`, `current`, `history`) | vote (3 pts) |
| SR1, SR4, SR6, SR7, SR8 | Single version, validated 3/3 | validated |

## Decisions
- **Loop limit:** "> 3" with `max_retries: 3` means the loop stops on the 4th FAIL: up to 4 QA runs, 3 of them retries. Change `max_retries` in the YAML to adjust.
- **Count scope:** the count belongs to one unit and resets when a new unit arrives.
- **pm-agent gate:** "Notify pm-agent" is the `QA: PASS` line. pm-agent still asks for your approval before the next unit.

## Decomposition
- **Inputs:** the QA hand-off (Coding hand-off plus Coding result), `spec.md`, `tasks.md`, the code, `qa-config.yaml`.
- **Decisions:** PASS or FAIL for each requirement; RETRY or STOP.
- **Outputs:** `## QA result` with PASS, FAIL (plus a fail report), STOP (plus a fail summary) or INVALID.
- **Failure modes:** missing hand-off parts, environment down, corrupt config, ambiguous spec.
