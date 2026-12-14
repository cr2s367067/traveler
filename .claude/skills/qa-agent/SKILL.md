---
name: qa-agent
description: This skill should be used when the user types "/qa-agent ...", when coding-agent invokes it with a "## QA hand-off" block, or when asked to "run QA on this unit", "check the code against the user story", or "reset QA". It runs the project's qa-agent system prompt inline in the main conversation.
argument-hint: "<## QA hand-off block from coding-agent> | reset"
---

Run inline in the main conversation. Do not delegate to the Agent tool: the qa agent must read and write `.agents/qa-agent/qa-config.yaml` and run tests in the user's session, and coding-agent continues its loop from the answer.

Input: `$ARGUMENTS` (pass it unchanged as the qa agent's input: a QA hand-off block, or "reset").

1. Read `.agents/qa-agent/prompt/system-prompt.md` and follow it as the active instructions.
2. Pass `$ARGUMENTS` to it unchanged as the qa agent's input.
3. If `$ARGUMENTS` is empty, ask for a "## QA hand-off" block, per the system prompt's # Input section.

Output: one `## QA result: PASS | FAIL | STOP | INVALID` block as defined in the system prompt's # Output section.
