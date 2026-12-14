# Implementation Plan: Plan Storage

**Branch**: `002-plan-storage` | **Date**: 2026-12-14 | **Spec**: [spec.md](./spec.md)

**Input**: Feature specification from `/specs/002-plan-storage/spec.md`

## Summary

The assistant saves, loads, revises and lists trip plans through four new MCP tools on the existing `traveler-mcp` server. `core` owns the plan schema (serde + schemars). The JSON Schema generated from those types is the one validation source: incoming plans are checked against it with the `jsonschema` crate so every error comes back at once with a field path, then a few cross-field rules run (end ≥ start, unique day index, ISO 8601 duration). Plans live in PostgreSQL (`plans.data` JSONB, with title/origin/dates copied to columns). A Redis read-through cache (`plan:{id}`, 10 min) sits in front of reads, is deleted on update, and is skipped when Redis is down.

## Technical Context

- **Language/Version**: Rust 1.99.1 (from 001)
- **Primary Dependencies**: existing (rmcp 3.13, tokio, serde, schemars 1.2, figment) plus sqlx 0.9 (postgres, runtime-tokio, chrono, uuid, json, migrate), redis 1.8 (tokio-comp, connection-manager), jsonschema 0.66, json-patch 6 (merge patch), uuid 1, chrono 0.4
- **Storage**: PostgreSQL 16 (`plans`), Redis 7 cache
- **Testing**: unit tests for validation and merge (no services); `#[sqlx::test]` integration tests for the repository (fresh database per test); MCP integration tests through the in-process client with a real PostgreSQL and Redis from Compose
- **Target Platform**: as 001 (Compose + local stdio)
- **Project Type**: Rust workspace, extends `core` and `mcp`
- **Performance Goals**: cached plan read < 50 ms locally (SC-004)
- **Constraints**: no LLM calls; writes only via `save_plan`/`update_plan`; Redis never the only copy; stack local only
- **Scale/Scope**: one user, hundreds of plans, max plan 30 × 40 stops

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Principle | Check | Status |
|---|---|---|
| I. User's LLM reasons | Tools validate and store; no LLM calls | Pass |
| II. Writes only through MCP | Only `save_plan` and `update_plan` write; `PlanManager` exposes no other write path | Pass |
| III. One schema | `PlanInput` types → schemars JSON Schema → used for MCP tool schemas, validation, and later OpenAPI | Pass |
| IV. Layered boundaries | `mcp` calls `core::PlanManager`; only `core` touches PostgreSQL and Redis | Pass |
| V. PG truth / Redis cache | Cache is read-through, deleted on update, errors fall back to PostgreSQL | Pass |
| VI. Facts, field-level errors | Validation returns every error with a path and reason | Pass |
| VII. Test-first | Each task pair writes the failing test first; each story has an independent test | Pass |
| VIII. Clean code | `PlanRepository` trait (PG) + `CachedPlanRepository` decorator → `PlanManager` → tools; wired in `AppState::build` | Pass |
| IX. Simple local infra | Uses the Compose PostgreSQL/Redis; migrations in `migrations/`, applied at startup and by `make migrate` | Pass |

Re-check after design: **Pass**.

## Project Structure

### Documentation (this feature)

```text
specs/002-plan-storage/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
│   └── mcp-plan-tools.md
└── tasks.md
```

### Source Code (repository root)

```text
migrations/
└── 0001_plans.sql                     # pgcrypto + plans table + updated_at index
crates/core/src/
├── error.rs                           # + PlanNotFound, InvalidPlan(Vec<FieldError>), Storage
└── plans/
    ├── mod.rs
    ├── model.rs                       # PlanInput, Day, Stop, StopType, Summary, Cost, Plan, PlanSummary, PlanPage, Cursor
    ├── validate.rs                    # schema check (jsonschema) + cross-field rules → Vec<FieldError>
    ├── repo.rs                        # PlanRepository trait
    ├── pg.rs                          # PgPlanRepository (sqlx)
    ├── cache.rs                       # CachedPlanRepository<R> (redis, read-through, delete on update)
    └── manager.rs                     # PlanManager: save, get, update (merge patch), list
crates/core/tests/
└── plans_pg.rs                        # #[sqlx::test] repository + cache tests
crates/mcp/src/
├── config.rs                          # + DATABASE_URL, REDIS_URL, SITE_URL
├── state.rs                           # + PgPool, migrations, redis, PlanManager
└── tools/plans.rs                     # save_plan, get_plan, update_plan, list_plans
crates/mcp/tests/
└── mcp_plans.rs                       # tool-level tests through the in-process client
```

**Structure Decision**: extend the 001 crates. `travel-data` and `api` come with features 003 and 004.

## Complexity Tracking

No violations.
