# pm-agent usage

Works only in this project. The trigger skill is `.claude/skills/pm-agent/SKILL.md`. It reads `.agents/pm-agent/prompt/system-prompt.md` and runs in the main conversation.

## Commands
| You type | What happens |
|---|---|
| `/pm-agent` | Part 1: start, or resume from where it stopped |
| `/pm-agent approve` | Approve the last step and run the next one |
| `/pm-agent revise: <notes>` | Redo the last step with your notes |
| `/pm-agent stop` | Pause; nothing runs |
| `/pm-agent implement this project for me by /speckit-implement` | Part 2: build the project, one unit at a time |

You can also reply `approve`, `revise: …` or `stop` without the command while a gate is waiting.

## Part 1 gates
feature plan → constitution (once) → for each feature: specify → clarify → plan → tasks → analyze

## Part 2 gates
For each feature: Setup → Foundational → US1, US2… (by priority) → Polish. Each unit is sent to `/coding-agent` as a `## Coding hand-off` block.

## Files
- `.agents/pm-agent/state/feature-plan.md`: the approved features and their specify inputs
- `.agents/pm-agent/state/progress.md`: every gate's status, plus a log
- `specs/NNN-feature/`: spec-kit output

## Example
`/pm-agent`

Expected result: pm-agent reads `prd.md` and `architecture.md` and writes the feature plan (e.g. `001-mcp-server`, `002-plan-storage`, `003-site-viewer`). It shows the features table and open questions, then ends with "Reply **approve** to continue, **revise: <notes>** to redo this step, or **stop**."

## Coding agent
Connected: `/coding-agent`. See `.agents/coding-agent/docs/usage.md`.
