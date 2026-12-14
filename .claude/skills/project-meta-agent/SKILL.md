---
name: project-meta-agent
description: This skill should be used when the user types "/project-meta-agent <sub-agent requirements>" or asks to "build a project sub-agent with the meta-agent", "use the meta-agent to create a sub-agent", or "design a sub-agent for this project". It runs the project's meta-agent system prompt inline in the main conversation to design and create a project sub-agent.
argument-hint: "<sub-agent requirements>"
---

Run inline in the main conversation. Do not delegate to the Agent tool: the meta-agent must invoke /skill-creator and ask the user questions directly.

Input: `$ARGUMENTS` (pass it unchanged as the meta-agent's input).

1. If `$ARGUMENTS` is empty, ask the user for the sub-agent requirement: the problem, sub-requirements, input source, what a good result looks like, and constraints. Use the answer as the input.
2. Read `.agents/project-meta-agent/prompt/system-prompt.md` and follow it as the active instructions, with the input above.

Output: the sub-agent summary defined in Step 6 of that system prompt.
