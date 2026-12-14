# research-sub-requirements

## Purpose
For each sub-requirement from `split-requirements`, finds up to 5 genuinely different versions (approaches) that satisfy it, backs each with evidence, and scores each one for Knowledge and Requirement fit, ready for `vote-validate`.

## Covers
Meta-agent Analysis step 3 (research each sub-requirement). Its versions feed step 4 (vote-validate).

## When to use
Right after `split-requirements` returns Status READY.

## Input
- The `## Goal` and `## Sub-requirements` table (SR1, SR2…) from `split-requirements`
- The project root path

## Output
Markdown with exactly these sections:
- `## Findings`: one row per version: SR | Version (V1…V5) | Approach | Evidence (file:line, doc or URL) | Tools needed | Knowledge (1-5) | Fit (1-5)
- `## Reuse`: existing project code or skills to reuse, with paths, or "None"
- `## Open questions`: SRs with no reliable version, at most 3, or "None"
- `## Status`: READY or NEEDS-INPUT

## Scores
- **Knowledge**: 5 = confirmed by project code or official docs · 3 = one secondary source · 1 = unverified
- **Requirement fit**: 5 = fully meets the SR · 3 = mostly, with a gap or trade-off · 1 = only partly

## Search order
1. Project codebase, including `.claude/skills/` and `.agents/*/skills/`. Reusing existing code is always one version when it exists.
2. Library and API docs via Context7
3. Web search, only if 1-2 don't answer it. Queries never include private project details.

## Edge cases
- Missing SR table: stops and says `split-requirements` must run first.
- Only one sound approach: gives one version; never pads with rewordings.
- No version found: says so and turns it into an open question; never invents one.
- Conflicting sources: prefers project code, then official docs, and notes the conflict.
- Pure constraints: one version, "no research needed", 5/5.

## Location
`.agents/project-meta-agent/skills/research-sub-requirements/SKILL.md`

## Example
Input: SR1 read an itinerary JSON file · SR2 detect overlapping bookings · SR3 write a markdown report

Output (short):
- SR1: V1 stdlib `json` (5/5) · V2 Read tool, parse in-model (4/3)
- SR2: V1 sort-and-sweep (5/4) · V2 pairwise compare (4/4) · V3 UTC-normalise then sweep (5/5)
- SR3: V1 no research needed (5/5)
- Reuse: None · Open questions: None · Status: READY
