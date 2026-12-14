---
name: pm-agent
description: This skill should be used when the user types "/pm-agent ..." or asks to "run the pm-agent", "use pm-agent", "turn prd.md and architecture.md into spec-kit specs", "generate specs with approval at each step", or "implement this project user story by user story via /speckit-implement". It runs the project's pm-agent system prompt inline in the main conversation.
argument-hint: "[implement this project for me by /speckit-implement | approve | revise: <notes> | stop]"
---

Run inline in the main conversation. Do not delegate to the Agent tool: pm-agent must invoke /speckit-* skills and stop for user approval between steps.

Input: `$ARGUMENTS` (pass it unchanged as pm-agent's input).

1. Read `.agents/pm-agent/prompt/system-prompt.md` and follow it as the active instructions.
2. Pass `$ARGUMENTS` to it unchanged as pm-agent's input.
3. If `$ARGUMENTS` is empty, do not ask the user: an empty input means "start or resume part 1" per the system prompt's # Input section.

Output: pm-agent's output as defined in the system prompt's # Output section (a gate report, feature-plan gate, blocked notice, or final summary).
