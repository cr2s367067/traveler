# meta-agent usage

## Command
`/project-meta-agent {sub-agent requirements}`

Trigger skill: `.claude/skills/project-meta-agent/SKILL.md` (project-level). It reads `.agents/project-meta-agent/prompt/system-prompt.md` and follows it in the main conversation.

## Input
A plain-language requirement for the new sub-agent: the problem it solves, sub-requirements, where its input comes from, what a good result looks like, and constraints. If the problem, the input or the success criteria are unclear, the meta-agent asks up to 3 questions.

## What it creates
```
.agents/{name}/
├── docs/      requirements.md, usage.md, one {skill}.md per skill
├── prompt/    system-prompt.md
└── skills/    one folder per skill (made with /skill-creator)
.claude/skills/{name}/SKILL.md   trigger skill → /{name}
```

## Example
`/project-meta-agent An agent that reviews itinerary JSON files for missing dates, overlapping bookings and budget overruns, and returns a markdown report of the issues.`

Expected result: `.agents/itinerary-reviewer/` with skills such as `check-date-overlaps` and `check-budget`, their docs, a system prompt, and `/itinerary-reviewer {file}` available as a command.
