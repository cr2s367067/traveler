# Implementation Plan: Destination Research

**Branch**: `003-destination-research` | **Date**: 2026-12-14 | **Spec**: [spec.md](./spec.md)

**Input**: Feature specification from `/specs/003-destination-research/spec.md`

## Summary

Three research tools on `traveler-mcp`: `search_destinations`, `get_destination_details`, `get_route`. Travel data (destinations, origin defaults) is a curated JSON dataset in `data/travel.json`, loaded into PostgreSQL by a `traveler-import` binary (validate everything first, then replace both tables in one transaction, then clear `search:*` in Redis). Search reads PostgreSQL through a Redis read-through cache (`search:{hash}`, 10 min). Routes need no data: `core` computes great-circle distance × detour factor at an average speed per mode and labels the result an estimate.

## Technical Context

- **Language/Version**: Rust 1.99.1
- **Primary Dependencies**: existing only (sqlx 0.9, redis 1.8, serde, schemars, jsonschema, rmcp 3.13). No new crates.
- **Storage**: PostgreSQL 16 tables `destinations`, `origin_defaults`; Redis cache `search:{hash}`
- **Testing**: unit tests for route maths, query defaults and dataset validation; `#[sqlx::test]` for import, search and details; MCP tool tests through the in-process client (fresh database, dataset imported in the test)
- **Target Platform**: as 001/002
- **Project Type**: Rust workspace; extends `core` and `mcp` (new binary `traveler-import` in `mcp`)
- **Performance Goals**: repeated search < 50 ms (SC-002)
- **Constraints**: no external data or routing services (user decision); no invented values; travel data written only by the import job
- **Scale/Scope**: ~25 destinations, 4 origin defaults

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Principle | Check | Status |
|---|---|---|
| I. User's LLM reasons | Tools return data and arithmetic only | Pass |
| II. Writes only through MCP | Plans untouched; travel data written only by the import job (arch §6.3) | Pass |
| III. One schema | Tool input and output types derive schemars; dataset validated by the same serde types | Pass |
| IV. Layered boundaries | `mcp` tools and `traveler-import` call `core::travel`; only `core` touches PostgreSQL/Redis | Pass |
| V. PG truth / Redis cache | Search cache read-through with fallback; import (the only writer) clears `search:*` | Pass |
| VI. Facts, field-level errors | "No data" answers are explicit; routes labelled estimates with method; field errors on bad input | Pass |
| VII. Test-first | Test tasks precede each implementation | Pass |
| VIII. Clean code | `TravelRepository` (PG) + `TravelManager`; route maths pure functions | Pass |
| IX. Simple local infra | Compose one-shot `import` service before `server`; `make import` | Pass |

Re-check after design: **Pass**.

## Project Structure

### Documentation (this feature)

```text
specs/003-destination-research/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/mcp-research-tools.md
└── tasks.md
```

### Source Code (repository root)

```text
data/travel.json                    # curated dataset (destinations + origin defaults)
migrations/0002_travel.sql
crates/core/src/travel/
├── mod.rs
├── model.rs        # Destination, OriginDefault, Dataset, SearchQuery, SearchResult, RouteLeg
├── route.rs        # haversine, mode speeds, ISO durations
├── repo.rs         # PgTravelRepository (search, details, defaults, replace_all)
├── manager.rs      # TravelManager: defaults, search cache, details, route
└── import.rs       # load + validate dataset, replace in one transaction, clear search:*
crates/core/tests/travel_pg.rs
crates/mcp/src/tools/research.rs
crates/mcp/src/bin/traveler-import.rs
crates/mcp/tests/mcp_research.rs
```

## Complexity Tracking

None.
