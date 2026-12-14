---
name: split-requirements
description: This skill should be used by the meta-agent during Analysis steps 1-2, once for each new sub-agent requirement and again after the user answers clarifying questions. It turns a raw requirement ("an agent that...", "I need a sub-agent to...", a bullet list of wants) into a one-sentence goal plus a numbered table of atomic sub-requirements, and flags ambiguity, missing critical information, and requirements that should be split into several sub-agents.
user-invocable: false
---

# Split Requirements

Turn a raw sub-agent requirement into one goal sentence and a list of atomic, checkable sub-requirements. Flag what is missing.

## Input

- The user's raw requirement text (free text; may already contain a list).
- Any answers the user gave to earlier clarifying questions. Treat them as explicit user words and re-run the full procedure on the combined text.

## Procedure

1. **Goal.** Write exactly one sentence:
   "The sub-agent takes [input] and produces [output] so that [outcome]."
   Put `[unknown]` in any slot the text does not give. Do not guess.
2. **Extract.** List every task, rule, capability, input source, output format and constraint the user stated.
3. **Split.** Break compound items so each sub-requirement has exactly one verb/outcome and can be checked as done or not done. Split on "and", commas, "also", and multiple outputs. Merge exact duplicates.
4. **Tag.** Give each sub-requirement:
   - Type: `task` | `rule` | `input` | `output` | `constraint`
   - Source: `explicit: "<quote the user's words>"` or `implied: <one line on why it necessarily follows from an explicit item>`
   Never add a sub-requirement that is neither explicit nor necessarily implied.
5. **Flag ambiguity.** Mark a sub-requirement ambiguous when it contains a vague term (e.g. "fast", "good", "handle", "properly", "clean") and state what needs defining. Otherwise write `No`.
6. **Gaps.** Check the three critical items: **problem**, **input**, **success criteria**. For each one that is missing or `[unknown]`, write one short clarifying question. At most 3 questions total, most critical first (problem, then input, then success criteria).

## Output

Produce markdown with exactly these sections, in this order:

```markdown
## Goal
The sub-agent takes ... and produces ... so that ...

## Sub-requirements
| ID | Sub-requirement | Type | Source | Ambiguous? |
|----|-----------------|------|--------|------------|
| SR1 | ... | task | explicit: "..." | No |

## Clarifying questions
1. ...
(or "None")

## Status
READY
```

Status is `READY` when none of problem, input, or success criteria is missing; otherwise `NEEDS-INPUT`.

## Edge cases

- **Empty input:** Goal is all `[unknown]`, table is empty, ask the 3 questions (problem, input, success criteria), Status `NEEDS-INPUT`.
- **More than one bounded problem:** Still produce the table, then in Status state that the requirement covers several problems and suggest how to split it into separate sub-agents (e.g. "Split into: (a) SR1-SR3 validator agent, (b) SR4-SR6 booking agent").
- **Single-sentence requirement:** Still produce the goal and every explicit item. Do not pad with invented sub-requirements.

## Worked example

Input: "An agent that reviews itinerary JSON files for missing dates and overlapping bookings and writes a markdown report"

```markdown
## Goal
The sub-agent takes itinerary JSON files and produces a markdown report so that missing dates and overlapping bookings are identified.

## Sub-requirements
| ID | Sub-requirement | Type | Source | Ambiguous? |
|----|-----------------|------|--------|------------|
| SR1 | Read itinerary JSON files | input | explicit: "itinerary JSON files" | No |
| SR2 | Detect entries with missing dates | task | explicit: "for missing dates" | No |
| SR3 | Detect overlapping bookings | task | explicit: "overlapping bookings" | No |
| SR4 | Write findings as a markdown report | output | explicit: "writes a markdown report" | No |

## Clarifying questions
None

## Status
READY
```

Success criteria are taken as: every missing date and every overlap is listed in the report (implied by SR2-SR4).
