<!--
Sync Impact Report
- Version change: template (unversioned) → 1.0.0
- Modified principles: template placeholders 1–5 → I–IX (initial adoption)
- Added sections: Core Principles I–IX, Additional Constraints, Development Workflow, Governance
- Removed sections: none
- Templates: plan-template.md "Constitution Check" reads this file at runtime; no template edits needed
- Follow-up TODOs: map provider (MapLibre vs Mapbox) and frontend router/linter are undecided (architecture.md open points 4–5)
-->

# Traveler Constitution

## Core Principles

### I. The User's LLM Does the Reasoning

Traveler supplies tools, data, prompts and skills over MCP. It MUST NOT call an LLM itself.
All planning and reasoning happen in the user's own ChatGPT or Claude, on the user's credits.

Rationale: PRD §1. This keeps the server's cost and complexity low.

### II. Writes Only Through MCP

Plans MUST be created and changed only by MCP tools (`save_plan`, `update_plan`).
The REST API and the site MUST be read-only.

Rationale: architecture §1 and §3. One write path means one place to validate.

### III. One Schema, One Validation Path

The `core` crate owns the plan schema and its validation. MCP tool schemas and the OpenAPI spec
MUST be generated from it (schemars) and never duplicated by hand.

Rationale: architecture §3. MCP and REST can't drift apart.

### IV. Layered Boundaries

- `mcp` and `api` MUST NOT access PostgreSQL, Redis or the prompt files directly. They go through `core`.
- `web` MUST talk only to `api`.

Rationale: architecture §3 Rules. These boundaries keep each crate swappable and testable.

### V. PostgreSQL Is the Source of Truth, Redis Is Only a Cache

- Every cached read MUST fall back to PostgreSQL when Redis is empty or down.
- Every write MUST invalidate the cache keys it affects.
- Redis MUST NOT hold data that exists nowhere else.

Rationale: architecture §2.

### VI. Facts From Tools, Not Invention

- Tools MUST return real data or state plainly that they have none. They MUST NOT fabricate prices, times or routes.
- Validation errors MUST be field-level, so the assistant can fix the named fields and resubmit.

Rationale: PRD §2 and the draft system prompt in architecture §3.

### VII. Test-First (NON-NEGOTIABLE)

- Tests MUST be written and seen failing before the implementation.
- Backend: `cargo test`, with testcontainers for PostgreSQL and Redis.
- Frontend: Vitest and React Testing Library.
- Every user story MUST have an independent test, and a story isn't done until its acceptance scenarios pass.

### VIII. Clean, Small, Readable Code

- **Frontend:** MVVM, with model, viewmodel and view folders per feature. Views do no fetching.
- **Backend:** each crate is split into managers (business rules), repositories (I/O) and entry points (routes or tools).
- **Dependencies:** passed in through constructors and wired by one factory.
- **Size and comments:** functions stay short, and comments explain only a non-obvious why.
- **No speculation:** no abstractions, options or layers nobody asked for (YAGNI).

Rationale: maintainable, readable code that scales by feature.

### IX. Simple Local Infrastructure

- **Stack:** one Docker Compose stack (Rust server, Vite dev server, PostgreSQL, Redis).
- **Commands:** a Makefile provides `up`, `down`, `migrate`, `test` and `build`.
- **Prompts and skills:** Markdown files in `prompts/`, versioned by git and reloaded without a rebuild.

Rationale: architecture §1 and §2.

## Additional Constraints

**Backend (Rust):**
- tokio, axum, rmcp, sqlx, redis, serde
- schemars, utoipa
- thiserror (libraries) and anyhow (binaries), tracing

**Frontend (TypeScript):**
- React, Vite, Bun
- TanStack Query, openapi-fetch generated from the OpenAPI spec
- Tailwind CSS
- Map: MapLibre GL or Mapbox GL, still undecided

**Other constraints:**
- **Database:** PostgreSQL, with SQL migrations run by sqlx-cli or `make migrate`.
- **Deployment:** local only, with no authentication for now (architecture §1). Adding authentication requires amending this constitution.

## Development Workflow

- **Spec-kit flow:** each feature goes specify → clarify → plan → tasks → analyze → implement, and the user approves every step before the next one starts.
- **Quality gate:** before a unit is done, `cargo fmt`, `clippy -D warnings`, the tests, `tsc` and lint must all pass.
- **QA:** each user story is checked against its acceptance scenarios before the next unit starts. Failures go back to the implementer with the exact place to fix.
- **Commands:** use the Makefile targets, not ad hoc commands, so the work is reproducible.

## Governance

- **Authority:** this constitution supersedes all other practices.
- **Constitution Check:** every `plan.md` must pass it. Any exception goes in the plan's Complexity Tracking, with its reason.
- **Amendments:** made through `/speckit-constitution`, with a Sync Impact Report and a semantic version bump:
  - **MAJOR:** a principle removed or redefined
  - **MINOR:** a principle or section added, or guidance materially expanded
  - **PATCH:** wording only
- **Reviews:** code reviews and QA verify compliance with these principles.

**Version**: 1.0.0 | **Ratified**: 2026-12-09 | **Last Amended**: 2026-12-09
