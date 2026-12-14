# split-requirements

## Purpose
Turns a raw sub-agent requirement into a one-sentence goal and a numbered list of atomic, checkable sub-requirements, and flags what is missing before anything is built.

## Covers
Meta-agent Analysis step 1 (state the goal) and step 2 (list the sub-requirements), plus the `# Input` rule to ask up to 3 clarifying questions.

## When to use
Once per new requirement, at the start of Analysis. Run it again after the user answers its clarifying questions.

## Input
- The user's raw requirement text (free text, may already contain a list)
- Answers to earlier clarifying questions, if any

## Output
Markdown with exactly these sections:
- `## Goal`: "The sub-agent takes [input] and produces [output] so that [outcome]." (`[unknown]` for missing slots)
- `## Sub-requirements`: table of ID (SR1, SR2…) | Sub-requirement | Type (task, rule, input, output, constraint) | Source (explicit quote, or implied with reason) | Ambiguous?
- `## Clarifying questions`: at most 3, most critical first, or "None"
- `## Status`: READY or NEEDS-INPUT

## Edge cases
- Empty input: NEEDS-INPUT, asking about the problem, the input and the success criteria.
- More than one bounded problem: says so in Status and suggests splitting into separate sub-agents.
- Very short requirement: lists only the stated items and never invents new ones.

## Location
`.agents/project-meta-agent/skills/split-requirements/SKILL.md`

## Example
Input: "An agent that reviews itinerary JSON files for missing dates and overlapping bookings and writes a markdown report"

Output (short):
- Goal: The sub-agent takes an itinerary JSON file and produces a markdown issue report so that booking errors are caught before travel.
- SR1 read an itinerary JSON file (input, explicit) · SR2 detect missing dates (task, explicit) · SR3 detect overlapping bookings (task, explicit) · SR4 write a markdown report (output, explicit)
- Clarifying questions: None
- Status: READY
