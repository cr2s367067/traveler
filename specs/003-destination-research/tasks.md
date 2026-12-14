# Tasks: Destination Research

**Input**: Design documents from `/specs/003-destination-research/`
**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/mcp-research-tools.md

**Tests**: required (constitution VII). Each test task is written and seen failing before its implementation.

## Format: `[ID] [P?] [Story] Description`

---

## Phase 1: Setup

- [x] T001 Write `migrations/0002_travel.sql` with `destinations` and `origin_defaults` per data-model.md
- [x] T002 [P] Write the curated dataset `data/travel.json` (about 25 destinations; 4 origin defaults US, JP, TW, EU, each with ≥ 3 likely ids) per data-model.md

**Checkpoint**: `make migrate` creates both tables.

---

## Phase 2: Foundational

- [x] T003 Write failing unit tests for dataset validation (unknown field, out-of-range values, unknown interest, likely id not in dataset, entry-named paths) in `crates/core/src/travel/model.rs`
- [x] T004 Implement `core::travel` model types (data-model.md `Destination`, `DestinationDetails`, `OriginDefault`, `Dataset`) and `Dataset::validate` in `crates/core/src/travel/model.rs`
- [x] T005 Write failing `#[sqlx::test]` tests for the import (empty → counts match; twice → same counts; removed entry removed; invalid file changes nothing) in `crates/core/tests/travel_pg.rs`
- [x] T006 Implement `PgTravelRepository::replace_all` in `crates/core/src/travel/repo.rs` and `travel::import` (load, validate, replace, clear `search:*`) in `crates/core/src/travel/import.rs`

**Checkpoint**: dataset validates; import is idempotent.

---

## Phase 3: User Story 1 - Search (P1) 🎯 MVP

- [x] T007 [P] [US1] Write failing unit tests for query resolution (TW defaults, EU member → EU, no defaults note, unknown interest note, case-insensitive interests) and cache key stability in `crates/core/src/travel/manager.rs`
- [x] T008 [P] [US1] Write failing tests `search_uses_origin_defaults`, `search_eu_member`, `search_no_defaults`, `search_no_match`, `search_invalid_input`, `search_each_origin_has_three` (SC-001) in `crates/mcp/tests/mcp_research.rs`
- [x] T009 [US1] Implement `PgTravelRepository::{defaults, search}` (research.md R4) and `TravelManager::search` with the Redis `search:{hash}` cache (R5) in `crates/core/src/travel/`
- [x] T010 [US1] Implement `search_destinations` per contract in `crates/mcp/src/tools/research.rs`; register in `crates/mcp/src/tools/mod.rs`; wire `TravelManager` in `crates/mcp/src/state.rs`
- [x] T011 [US1] Write and pass `#[sqlx::test]` cache tests in `crates/core/tests/travel_pg.rs`: repeat search < 50 ms from Redis (SC-002); import clears `search:*`; Redis down → search works

---

## Phase 4: User Story 2 - Details (P1)

- [x] T012 [P] [US2] Write failing tests `details_found`, `details_not_found` in `crates/mcp/tests/mcp_research.rs`
- [x] T013 [US2] Implement `PgTravelRepository::get`, `TravelManager::details` and the `get_destination_details` tool

---

## Phase 5: User Story 3 - Routes (P2)

- [x] T014 [P] [US3] Write failing unit tests for haversine (known pair, SC-003), per-mode minutes, ISO durations, flight overhead, zero leg, long-walk warning in `crates/core/src/travel/route.rs`
- [x] T015 [P] [US3] Write failing tests `route_walk_two_stops`, `route_invalid_input` (1 stop, 26 stops, bad mode, lat 120) in `crates/mcp/tests/mcp_research.rs`
- [x] T016 [US3] Implement `travel::route` and the `get_route` tool per contract

---

## Phase 6: User Story 4 - Import job (P2)

- [x] T017 [US4] Add the `traveler-import` binary in `crates/mcp/src/bin/traveler-import.rs` (Config + `--file`, default `data/travel.json`), `make import`, the Compose one-shot `import` service before `server`, Dockerfile copies both binaries and `data/` mount (research.md R7)

---

## Phase 7: Polish

- [x] T018 [P] Name the tools in `prompts/skills/discovery.md` (search_destinations), `prompts/skills/deep-dive.md` (get_destination_details) and `prompts/skills/itinerary.md` (get_route, say estimates are estimates)
- [x] T019 [P] Extend `scripts/smoke-http.sh` (10 tools; search, details, route) and README (tools, `make import`, data file)
- [x] T020 Run `make test`, `make up`, smoke, quickstart steps 1–3

## Dependencies

Setup → Foundational → US1 → (US2, US3 in any order) → US4 → Polish. US3 needs no data and can start after Foundational.
