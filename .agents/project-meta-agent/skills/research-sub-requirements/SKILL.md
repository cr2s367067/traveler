---
name: research-sub-requirements
description: This skill should be used by the meta-agent in Analysis step 3, right after the split-requirements skill returns Status READY. For each sub-requirement (SR1, SR2...) it searches the project codebase, library docs and the web for up to 5 different ways to satisfy it, and scores each version for Knowledge and Requirement fit, so the vote-validate skill can pick between evidence-backed options instead of guesses.
user-invocable: false
---

# Research Sub-requirements

For each sub-requirement from split-requirements, find up to 5 genuinely different versions (approaches) that satisfy it, back each with evidence, and score each one.

## Input

- The `## Goal` section and the `## Sub-requirements` table (IDs SR1, SR2...) produced by split-requirements.
- The project root path.

If the SR table is empty or missing, stop and output only: "No sub-requirements found. Run split-requirements first." Do not research the raw request directly.

## Procedure

Process each SR in order. Pure constraints that need no research (for example "output must be markdown", "must not modify input files") get one version, V1, with "no research needed" as the approach and scores 5/5.

Keep searches proportionate: a few targeted searches per SR, not exhaustive research.

1. **Codebase first.** Search the project root with Grep, Glob and Read for existing code, scripts, skills (in `.claude/skills/` and `.agents/*/skills/`), data formats, schemas or conventions that already satisfy or constrain this SR. Reusing existing code is always one of the versions when it exists. Record exact `file:line` evidence.
2. **Library/API docs.** If the SR involves a library, framework, API or CLI, look it up with Context7: call `resolve-library-id`, then `query-docs` with a narrow query. Do not rely on memory for API details.
3. **Web.** Only if steps 1-2 leave the SR without a reliable version, use WebSearch (standard mode; load it via ToolSearch first if it is deferred). Never include the user's private project details, file contents, names or emails in queries; use generic technical terms only.
4. **Build the versions.** Write 1 to 5 versions, V1…V5. Each must be a genuinely different approach (different method, tool, library, or reuse vs. new), not a rewording. Do not pad: if only one sound approach exists, give one version. Per version: approach in 1-3 sentences (include any risk in a few words), evidence (`file:line`, doc reference, or URL), tools/permissions needed.
5. **Score each version**, 1-5:
   - **Knowledge**: how well-evidenced and correct it is. 5 = confirmed by project code or official docs; 3 = one secondary source or an indirect project pattern; 1 = plausible but unverified.
   - **Requirement fit**: how fully it meets the SR and its constraints. 5 = fully, with no conflicts; 3 = mostly, with a gap or trade-off; 1 = only partly.
6. **No version found.** Say so plainly ("No reliable answer found") and turn the SR into an open question. Do not invent a version.

## Edge cases

- **SR out of scope for a single sub-agent** (needs multiple independent agents, long-running services, human approval loops, or access the agent cannot have): flag it in Open questions and suggest splitting or descoping.
- **Conflicting sources:** prefer project code, then official docs, then other web sources, and note the conflict in the Evidence cell (for example "project uses v1 API (src/api.py:12); docs show v2 - conflict"). Conflicting approaches can be separate versions.

## Output

Output markdown with exactly these four sections, in this order. Findings has one row per version.

```markdown
## Findings
| SR | Version | Approach | Evidence | Tools needed | Knowledge | Fit |
|----|---------|----------|----------|--------------|-----------|-----|
| SR1 | V1 | ... | ... | ... | 1-5 | 1-5 |
| SR1 | V2 | ... | ... | ... | 1-5 | 1-5 |

## Reuse
- `<path>` - what to reuse and for which SR
(or "None")

## Open questions
1. SRn: <question the user or meta-agent must resolve>
(max 3, or "None")

## Status
READY
```

Status rules:
- `READY`: every SR has at least one version; Open questions may contain only non-blocking items.
- `NEEDS-INPUT`: at least one SR is blocked by an open question (no version found, out of scope, or an unresolved conflict that changes the design).

If more than 3 open questions arise, keep the 3 most design-blocking and set Status to `NEEDS-INPUT`.

## Worked example

Input SRs: SR1 read itinerary JSON; SR2 detect overlapping bookings; SR3 write markdown report.

```markdown
## Findings
| SR | Version | Approach | Evidence | Tools needed | Knowledge | Fit |
|----|---------|----------|----------|--------------|-----------|-----|
| SR1 | V1 | Load with Python stdlib `json`; no existing itinerary loader found in the project. | Codebase search: no "itinerary" loader; Python docs: json.load | Read, Bash(python:*) | 5 | 5 |
| SR1 | V2 | Read the file with the Read tool and parse in-model, no script. Risk: large files. | Claude Code Read tool | Read | 4 | 3 |
| SR2 | V1 | Sort bookings by start time, flag any start before the previous end; `datetime.fromisoformat`. Risk: mixed time zones. | Python docs: datetime.fromisoformat | Bash(python:*) | 5 | 4 |
| SR2 | V2 | Pairwise compare all bookings (O(n²)); simplest, fine for small itineraries. | - (standard algorithm) | Bash(python:*) | 4 | 4 |
| SR2 | V3 | Normalise all times to UTC with `zoneinfo`, then sort-and-sweep. Handles time zones. | Python docs: zoneinfo | Bash(python:*) | 5 | 5 |
| SR3 | V1 | no research needed (output format constraint). | - | Write | 5 | 5 |

## Reuse
None

## Open questions
None

## Status
READY
```

(Always cite real `file:line` evidence found in the current project; never cite a path you did not open.)
