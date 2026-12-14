# vote-validate

## Purpose
Validates the versions from `research-sub-requirements` with a blind vote by independent AI judges, so the approach chosen for each sub-requirement isn't one model's opinion.

## Covers
Meta-agent Analysis step 4 (validate by vote). The selected version per SR feeds steps 5-7: decompose, classify and define skills.

## When to use
Right after `research-sub-requirements` returns Status READY.

## Input
- The goal and SR table from `split-requirements`
- The `## Findings` table from `research-sub-requirements` (1-5 versions per SR, with Knowledge and Fit scores)

## Keep rule (per SR)
| Versions | What happens |
|---|---|
| 1 | No ranking. Judges check pass/fail; a majority fail makes it an open question |
| 2-3 | Vote keeps the top 1, which is selected |
| 4-5 | Vote keeps the top 3; the user picks 1 |

## Judges
- 5 judges if any SR has 4-5 versions, otherwise 3 (odd numbers avoid ties)
- Launched in parallel; one judge covers all SRs
- Blind: versions are relabelled and shuffled per judge, and research scores are hidden
- Each judge scores Knowledge and Fit (1-5) per version and ranks them

## Tally
Borda count per SR (rank 1 gets n-1 points … last gets 0). Tie-break: higher total Fit, then higher total Knowledge, then lower V-number.

## Output
Markdown with exactly these sections:
- `## Votes`: per SR, Version | Borda points | Avg Knowledge | Avg Fit | Kept?
- `## Selected`: SR | Selected version | Approach | Chosen by (vote, user or validated)
- `## Open questions`: at most 3, or "None"
- `## Status`: READY or NEEDS-INPUT

## Edge cases
- Missing Findings: stops and says `research-sub-requirements` must run first.
- A judge fails or returns unreadable output: re-run once, then tally with the remaining judges and note it.
- Every version of an SR fails: open question; a failed version is never picked.
- User answers "Other": their text becomes the selected approach, chosen by user.

## Location
`.agents/project-meta-agent/skills/vote-validate/SKILL.md`

## Example
SR2 has 5 versions, so 5 judges cover every SR in the run.
- SR1 (2 versions): V1 gets 4 Borda points, V2 gets 1 → V1 selected by vote
- SR2 (5 versions): V3 17, V4 13, V1 13 (V4 wins the tie on Fit) → top 3 offered → user picks V4
- Status: READY

Status is READY only when every SR has a selected version and Open questions is "None". A split vote (top two within 1 point with 5 judges, or tied with 3) is flagged as an open question.
