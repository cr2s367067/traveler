---
name: vote-validate
description: This skill should be used by the meta-agent in Analysis step 4, right after the research-sub-requirements skill returns Status READY. It validates the candidate versions (V1...V5) found for each sub-requirement with a blind vote by 3 or 5 independent AI judges, tallies the result with a Borda count, and keeps the top version (or the top 3 for the user to pick from), so the chosen approach per SR is not one model's opinion. Applies when the meta-agent needs to "vote on versions", "validate research findings", "pick the best approach per SR", "run judges", "rank candidate approaches" or "get a second opinion" before designing a skill or sub-agent.
user-invocable: false
---

# Vote Validate

Select one approach per sub-requirement (SR) by a blind vote of independent judges over the versions produced by research-sub-requirements.

## Input

- The `## Goal` section and the `## Sub-requirements` table (SR1, SR2...) from split-requirements.
- The `## Findings` table from research-sub-requirements: per SR, 1-5 versions (V1...V5), each with approach, evidence, tools, Knowledge score (1-5) and Requirement-fit score (1-5).

If the Findings table is missing or empty, stop and output only: "No Findings found. Run research-sub-requirements first."

## Keep rule

Apply per SR, by its number of versions n:

| n | Judges do | Kept | Selected by |
|---|-----------|------|-------------|
| 1 | Pass/fail validity check only, no ranking | The version, if a majority passes it | `validated` |
| 2-3 | Score and rank | Top 1 by Borda | `vote` |
| 4-5 | Score and rank | Top 3 finalists by Borda | `user` (picks 1 of the 3) |

If a majority of judges fails an n = 1 version, the SR becomes an open question. Never select a version that failed validity.

## Step 1: Launch the judges

- **Number:** 5 judges if any SR has 4-5 versions, otherwise 3.
- **One call per judge, covering all SRs.** Send all judge calls in ONE message as parallel Agent tool calls with `subagent_type: general-purpose`.
- **Blind:** for each judge, relabel the versions of every SR as A, B, C... in a different random order per judge. Record the letter-to-V mapping per judge and SR before sending. Do NOT include the research skill's Knowledge/Fit scores or the V-numbers.

Judge prompt template (fill per judge):

```
You are an independent judge. Work alone. Do not use any tools. Judge only from
the text below; do not invent evidence. If evidence is missing or weak, score it low.

## Goal
<goal>

## Sub-requirements
<SR table>

## Candidates
### SR1 (<n> versions)
- A: approach: ... | evidence: ... | tools: ...
- B: ...
### SR2 ...

## Task
For each SR with 2+ candidates, score every candidate:
- Knowledge 1-5: how well-evidenced and technically correct it is.
- Fit 1-5: how fully it meets the SR and its constraints.
Then rank all candidates best to worst (no ties) and give a one-line reason per candidate.
For each SR with exactly 1 candidate, answer pass or fail (is it a valid, workable
way to meet the SR?) with a one-line reason.

## Output format (exactly this, one block per SR, nothing else)
### SR<k>
| Candidate | Knowledge | Fit | Rank | Reason |
|-----------|-----------|-----|------|--------|
| A | 4 | 5 | 1 | ... |
| B | 3 | 3 | 2 | ... |

For a 1-candidate SR:
### SR<k>
| Candidate | Verdict | Reason |
|-----------|---------|--------|
| A | pass | ... |
```

## Step 2: Check judge output

- If a judge call fails, or its output cannot be parsed (missing SR block, missing candidate, duplicate or missing rank, score outside 1-5), re-run that judge once with the same prompt.
- If it fails again, drop that judge and tally with the remaining judges. Note the dropped judge in `## Votes`.
- If fewer than 2 judges remain, stop and report Status NEEDS-INPUT with the failure as an open question.

## Step 3: Tally (done by the meta-agent, not a judge)

Per SR:

1. Map each judge's letters back to V-numbers using the recorded mapping.
2. **Borda count:** with n versions, rank 1 gets n-1 points, rank 2 gets n-2, ..., last gets 0. Sum over judges.
3. **Tie-break:** higher total Fit, then higher total Knowledge, then lower V-number.
4. Report average Knowledge and average Fit per version across judges (one decimal).
5. For n = 1: count pass vs fail; majority pass keeps the version.
6. Apply the keep rule.
7. **Split vote:** flag the SR as an open question if the top two are within 1 Borda point with 5 judges (or tied before tie-break with 3 judges). Still keep the tally result; the flag tells the user the choice is weak.

## Step 4: User pick (n = 4-5 only)

After tallying all SRs, ask with AskUserQuestion: one question per such SR, max 4 questions per call; use several calls if needed.

- Question: "SR<k>: <SR text> - which approach?"
- Options: one per finalist, vote winner first.
  - label: `V<k>: <short approach>`; add ` (Recommended)` to the winner.
  - description: `<points> Borda pts, avg Knowledge <x>, avg Fit <y>. <judges' main reason>`
- If the user picks "Other", record their text as the selected approach, Chosen by `user`.

## Output

Markdown, exactly these sections:

```
## Votes
### SR1 (n=2, 3 judges)
| Version | Borda points | Avg Knowledge | Avg Fit | Kept? |
|---------|--------------|---------------|---------|-------|
| V1 | 3 | 4.3 | 4.7 | yes |
| V2 | 0 | 3.0 | 3.3 | no |
(for n = 1, put "pass 3/3" in the Borda points column)
(note dropped judges here)

## Selected
| SR | Selected version | Approach | Chosen by |
|----|------------------|----------|-----------|
| SR1 | V1 | ... | vote |

## Open questions
- (max 3) SRs with no valid version, or a split vote. Or "None".

## Status
READY
```

Status is `READY` when every SR has a selected version and Open questions is "None"; otherwise `NEEDS-INPUT`.

## Worked example

Goal: build a skill that summarizes CSV files. SR1 has 2 versions, SR2 has 5, so 5 judges are used for all SRs (any SR with 4-5 versions sets the count).

**SR1 "parse the CSV"** (V1 pandas, V2 stdlib csv). Shown as A/B in random order per judge. Each rank 1 = 1 point. Four judges rank V1 first, one ranks V2 first: V1 = 4, V2 = 1. Top 1 kept: V1, Chosen by `vote`.

(With only 3 judges, as when no SR had 4-5 versions: e.g. V1 = 2, V2 = 1, V1 wins the same way.)

**SR2 "summarize columns"** (V1-V5). Rank 1 = 4 points ... rank 5 = 0. Totals: V3 = 17, V1 = 13, V4 = 13, V2 = 5, V5 = 2. V1 and V4 tie at 13; V4 has higher total Fit, so the order is V3, V4, V1. Top 3 kept; AskUserQuestion offers:

- `V3: pandas describe() + LLM prose (Recommended)` - 17 Borda pts, avg Knowledge 4.4, avg Fit 4.6. Best evidence, uses existing pandas dependency.
- `V4: ...` - 13 Borda pts, ...
- `V1: ...` - 13 Borda pts, ...

The user picks V4. Selected: SR1 V1 (vote), SR2 V4 (user). V3 and V4 are 4 points apart, so no split flag. Open questions: None. Status: READY.
