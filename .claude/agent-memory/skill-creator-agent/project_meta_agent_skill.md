---
name: project-meta-agent-skill
description: Project skill .claude/skills/meta-agent runs .agents/project-meta-agent/prompt/system-prompt.md inline; shadows the global ~/.claude/skills/meta-agent
metadata:
  type: project
---

Created project-level `.claude/skills/meta-agent/SKILL.md` (2026-12-09). It loads `.agents/project-meta-agent/prompt/system-prompt.md` inline instead of launching meta-agent-creator.

**Why:** the meta-agent must call /skill-creator and ask the user questions, which a subagent cannot do. User explicitly said not to touch the global `~/.claude/skills/meta-agent`.

**How to apply:** keep the SKILL.md thin (pointer to the system prompt, no copy). Do not create another `meta-agent` skill or command; edit behavior in the system prompt file.
