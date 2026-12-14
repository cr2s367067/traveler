---
name: coding-agent
description: This skill should be used when the user types "/coding-agent ...", when pm-agent's dispatch-user-story invokes it with a "## Coding hand-off" block, or when asked to "run the coding agent", "use coding-agent", "implement this spec-kit unit", or "implement this user story with the coding agent". It runs the project's coding-agent system prompt inline in the main conversation.
argument-hint: "<## Coding hand-off block from pm-agent>"
---

Run inline in the main conversation. Do not delegate to the Agent tool: the coding agent must invoke the ponytail plugin skills and edit files in the user's session.

Input: `$ARGUMENTS` (pass it unchanged as the coding agent's input).

1. Read `.agents/coding-agent/prompt/system-prompt.md` and follow it as the active instructions.
2. Pass `$ARGUMENTS` to it unchanged as the coding agent's input.
3. If `$ARGUMENTS` is empty, ask the user for a "## Coding hand-off" block, or suggest `/pm-agent implement this project for me by /speckit-implement`, per the system prompt's # Input section.

Output: the `## Coding result` block defined in the system prompt's # Output section.
