# Tasks: Plan Storage

**Input**: Design documents from `/specs/002-plan-storage/`
**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/mcp-plan-tools.md

**Tests**: required (constitution VII). Each test task is written and seen failing before its implementation.

## Format: `[ID] [P?] [Story] Description`

---

## Phase 1: Setup

- [x] T001 Add workspace deps sqlx 0.9 (postgres, runtime-tokio, chrono, uuid, json, migrate), redis 1.8 (tokio-comp, connection-manager), jsonschema 0.66, json-patch 6, uuid 1 (v4, serde), chrono 0.4 (serde) to `Cargo.toml`, and use them from `crates/core/Cargo.toml`
- [x] T002 [P] Write `migrations/0001_plans.sql` (pgcrypto, `plans` table per data-model.md, index on `(updated_at DESC, id DESC)`); remove `migrations/.gitkeep`
- [x] T003 [P] Add `DATABASE_URL`, `REDIS_URL`, `SITE_URL` to `.env.example`, `docker-compose.yml` server env (container hosts `postgres`/`redis`, `depends_on` healthy), and make `test` in `Makefile` start `postgres` and `redis` first (research.md R6, R7)

**Checkpoint**: `make test` still passes; `make migrate` creates `plans`.

---

## Phase 2: Foundational

- [x] T004 [P] Write failing unit tests in `crates/core/src/plans/validate.rs`: a valid full plan passes; a plan with 3 mistakes returns 3 errors with paths `title`, `days[0].stops[0].lat`, `days[0].stops[1].type`; missing required field names its path; unknown field rejected; end before start → `end_date`; duplicate day index → `days[1].index`; bad `travel_time` → `summary.travel_time`; 31 days / 41 stops rejected; empty `days` allowed (data-model.md, spec FR-002, FR-003)
- [x] T005 Implement `PlanInput`, `Summary`, `Cost`, `Day`, `Stop`, `StopType`, `Plan`, `PlanSummary`, `PlanPage` with serde + schemars constraints in `crates/core/src/plans/model.rs` (data-model.md)
- [x] T006 Implement `validate(&Value) -> Result<PlanInput, Vec<FieldError>>` in `crates/core/src/plans/validate.rs` (schema from schemars, compiled once; pointer → dotted path; cross-field rules), so T004 passes (research.md R1)
- [x] T007 Add `PlanNotFound`, `InvalidPlan`, `Storage` to `CoreError` in `crates/core/src/error.rs`
- [x] T008 Write failing `#[sqlx::test]` tests in `crates/core/tests/plans_pg.rs` for `PgPlanRepository`: insert → get round-trip; get unknown → None; update changes data and moves `updated_at`; list orders by `updated_at` desc and pages without repeats or gaps
- [x] T009 Implement the `PlanRepository` trait in `crates/core/src/plans/repo.rs` and `PgPlanRepository` in `crates/core/src/plans/pg.rs` (runtime sqlx queries, keyset cursor), so T008 passes (research.md R2, R5)

**Checkpoint**: validation and repository tests pass against Compose PostgreSQL.

---

## Phase 3: User Story 1 - Save a valid plan and get a link (P1) 🎯 MVP

**Independent Test**: `save_plan` with a valid plan returns an id and `<SITE_URL>/plans/<id>`, and `get_plan` returns identical content.

- [x] T010 [P] [US1] Write failing tests `save_plan_returns_id_and_url` and `save_twice_two_ids` in `crates/mcp/tests/mcp_plans.rs`, extending `crates/mcp/tests/common/mod.rs` to build `AppState` against Compose PostgreSQL/Redis
- [x] T011 [US1] Implement `PlanManager::save` and `url` in `crates/core/src/plans/manager.rs`
- [x] T012 [US1] Extend `Config` (`DATABASE_URL`, `REDIS_URL`, `SITE_URL` with defaults, test for defaults) in `crates/mcp/src/config.rs`, and wire PgPool + embedded migrations + `PlanManager` in `AppState::build` in `crates/mcp/src/state.rs`
- [x] T013 [US1] Implement the `save_plan` tool (input `{plan}` with the PlanInput schema but lenient deserialisation; contract result) in `crates/mcp/src/tools/plans.rs`, register its router in `crates/mcp/src/tools/mod.rs`, and update `tools/list` counts in existing tests and `scripts/smoke-http.sh`

**Checkpoint**: save works end to end over MCP.

---

## Phase 4: User Story 2 - Fix an invalid plan from field-level errors (P1)

**Independent Test**: save a plan with 3 mistakes → `isError`, 3 errors with paths, nothing stored; fix them → save succeeds.

- [x] T014 [P] [US2] Write failing tests `save_invalid_lists_every_error`, `fix_and_resubmit_succeeds`, `wrong_shape_names_path` in `crates/mcp/tests/mcp_plans.rs` (contract "Error bodies")
- [x] T015 [US2] Map `CoreError::InvalidPlan` to the `invalid_plan` error body in `crates/mcp/src/tools/plans.rs`, and confirm the description text from the contract (spec FR-012)

---

## Phase 5: User Story 3 - Load and revise a saved plan (P2)

**Independent Test**: save, get (cached), update title, get → new title and later `updated_at`; Redis stopped → still works.

- [x] T016 [P] [US3] Write failing unit tests for `PlanManager::update` merge rules (field replace, `null` clears, list replaced whole, `id`/timestamps in changes rejected, invalid result → InvalidPlan and nothing stored) with a fake repository in `crates/core/src/plans/manager.rs`
- [x] T017 [P] [US3] Write failing tests in `crates/core/tests/plans_pg.rs` for `CachedPlanRepository`: second get served from Redis in under 50 ms (SC-004); update deletes `plan:{id}`; Redis URL pointing nowhere → reads and writes still work
- [x] T018 [P] [US3] Write failing tests `get_plan_returns_saved`, `update_then_get_is_fresh`, `unknown_id_not_found` (also malformed id) in `crates/mcp/tests/mcp_plans.rs`
- [x] T019 [US3] Implement `CachedPlanRepository` in `crates/core/src/plans/cache.rs` (research.md R3) and use it in `AppState::build`
- [x] T020 [US3] Implement `PlanManager::get` and `update` (json-patch merge, then `validate`) in `crates/core/src/plans/manager.rs`
- [x] T021 [US3] Implement the `get_plan` and `update_plan` tools with the not_found body in `crates/mcp/src/tools/plans.rs`

---

## Phase 6: User Story 4 - List saved plans (P3)

**Independent Test**: save 3, update the oldest, list → it is first; page size 2 → next_cursor leads to the rest.

- [x] T022 [P] [US4] Write failing tests `list_newest_first`, `list_pages_without_gaps`, `list_empty`, `bad_cursor` in `crates/mcp/tests/mcp_plans.rs` (each test uses its own fresh database or filters by its own ids)
- [x] T023 [US4] Implement `PlanManager::list` and the `list_plans` tool in `crates/core/src/plans/manager.rs` and `crates/mcp/src/tools/plans.rs`

---

## Phase 7: Polish

- [x] T024 [P] Extend `scripts/smoke-http.sh` with save → get → update → list and 7 tools; update README tools list
- [x] T025 Add the `update_plan`/`save_plan` usage rule (fix errors and resubmit) check to `prompts/system.md` rule 8 if missing, and run `make test`, `make up`, smoke, quickstart steps 1–4

---

## Dependencies

Setup → Foundational → US1 → US2 → US3 → US4 → Polish. US2 needs US1's tool; US3 and US4 need US1.
