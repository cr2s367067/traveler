---
description: "Task list for 001-mcp-prompts-skills"
---

# Tasks: MCP Prompts and Skills

**Input**: Design documents from `/specs/001-mcp-prompts-skills/`

**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/mcp-tools.md, quickstart.md

**Tests**: required. The constitution's principle VII (test-first) is non-negotiable, so in every phase the test tasks come first and must fail before the implementation task runs.

**Organization**: tasks are grouped by user story, so each story can be built and tested on its own.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: can run in parallel (different files, no dependency on an unfinished task)
- **[Story]**: US1–US4 from spec.md
- Paths follow plan.md: `crates/core`, `crates/mcp`, `prompts/`, and root infra files

---

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: workspace skeleton that compiles and runs an empty test suite

- [x] T001 Create the workspace `Cargo.toml` with members `crates/core` and `crates/mcp`, shared `[workspace.dependencies]` (rmcp pinned to the latest stable version per research.md R1, tokio, axum, notify, serde, schemars, thiserror, anyhow, tracing, tracing-subscriber, figment), and `rust-toolchain.toml`
- [x] T002 [P] Create the `crates/core/Cargo.toml` and `crates/core/src/lib.rs` library skeleton (package `traveler-core`)
- [x] T003 [P] Create the `crates/mcp/Cargo.toml` binary skeleton (package `traveler-mcp`, depends on `traveler-core`) with `crates/mcp/src/main.rs` printing the version
- [x] T004 [P] Create `prompts/system.md` and `prompts/skills/{discovery,deep-dive,itinerary,review}.md` placeholder files (one heading each), plus `migrations/.gitkeep` and `.env.example` (`PROMPTS_DIR`, `MCP_BIND=127.0.0.1:8090`, `PROMPTS_POLL`, `RUST_LOG`) per research.md R6
- [x] T005 Create the `Makefile` with targets `test` (`cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test`) and `build` (`cargo build --release`). `up`, `down` and `migrate` are added in US4.

**Checkpoint**: `make test` passes on an empty workspace.

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: the core prompt layer and the MCP server shell that every story uses

**⚠️ CRITICAL**: no user story work can begin until this phase is complete.

- [x] T006 [P] Write failing unit tests for `SkillName` parsing in `crates/core/src/prompts/skill.rs`:
  - each exact wire name parses
  - `Review`, `review ` and `../system` give `UnknownSkill`
  - `SkillName::ALL` keeps its order

  (data-model.md `SkillName`)
- [x] T007 [P] Implement `CoreError` (`PromptMissing`, `PromptUnreadable`, `UnknownSkill`) in `crates/core/src/error.rs` (data-model.md `CoreError`)
- [x] T008 Implement `SkillName`, `PromptKey` and `SkillName::ALL` with exact `FromStr` and the file path for each key in `crates/core/src/prompts/skill.rs`, so the T006 tests pass (data-model.md `SkillName`)
- [x] T009 [P] Write failing tests for `FsPromptStore` in `crates/core/tests/fs_store.rs` using a temp `prompts/` folder: `system.md` and `skills/<name>.md` are read as Markdown text from the prompts folder (never from the database); a missing file returns `PromptMissing` with its path; invalid UTF-8 returns `PromptUnreadable` (data-model.md `CoreError`)
- [x] T010 Define the `PromptStore` trait (`#[async_trait]`, `Send + Sync`) and `FsPromptStore { root }`, which reads the system prompt and skills as `.md` files from the `prompts/` folder (`PROMPTS_DIR`), never the database; a missing file maps to `PromptMissing` and I/O or UTF-8 errors map to `PromptUnreadable`, in `crates/core/src/prompts/store.rs`, so the T009 tests pass (data-model.md Traits)
- [x] T011 Write failing unit tests for `PromptManager::load` in `crates/core/src/prompts/manager.rs`, using an in-memory `FakePromptStore` (test module):
  - all 5 docs are loaded
  - any missing doc returns `PromptMissing` with its path
- [x] T012 Implement `PromptManager::load(store: Arc<dyn PromptStore>)` holding `Arc<RwLock<PromptSnapshot>>`, with `system()` and `skill(&str)` returning `Arc<str>`, in `crates/core/src/prompts/manager.rs`, so the T011 tests pass (data-model.md `PromptDoc`, `PromptSnapshot`)
- [x] T013 [P] Write failing tests for config in `crates/mcp/src/config.rs` (test module): with no environment set, the defaults are `PROMPTS_DIR=./prompts`, `MCP_BIND=127.0.0.1:8090` and `PROMPTS_POLL=false`; values in a `.env` file at the repository root are loaded; process environment variables override `.env`
- [x] T014 Implement figment config that loads the `.env` file at the repository root, then process environment variables (`PROMPTS_DIR`, `MCP_BIND`, `PROMPTS_POLL`), in `crates/mcp/src/config.rs`, so the T013 tests pass (research.md R6)
- [x] T015 Implement `AppState::build(config) -> anyhow::Result<AppState>` wiring `FsPromptStore` → `PromptManager` in `crates/mcp/src/state.rs`
- [x] T016 Create `TravelerMcp { prompts: Arc<PromptManager> }` with an empty `#[tool_router]` and `#[tool_handler(name = "traveler")]` in `crates/mcp/src/tools/mod.rs`. Wire `main.rs` with tracing init, `AppState::build`, and serving over stdio by default.
- [x] T017 Create the integration test harness `crates/mcp/tests/common/mod.rs`. It starts `TravelerMcp` on a temp `prompts/` copy and connects an rmcp client over `tokio::io::duplex` (research.md R7).

**Checkpoint**: the server starts over stdio with zero tools, and a missing prompt file makes startup fail with its path named.

---

## Phase 3: User Story 1 - Assistant connects and loads the rules first (Priority: P1) 🎯 MVP

**Goal**: an assistant connects with no sign-in, confirms the connection with `health_check`, sees instructions saying to call `get_system_prompt` first, and gets the full system prompt.

**Independent Test**: connect the in-process client, call `health_check` and get `ok`, check `instructions` and the `get_system_prompt` description contain the call-first text, then call it and compare to `prompts/system.md`.

### Tests for User Story 1 ⚠️

- [x] T018 [P] [US1] Write a failing test `instructions_say_call_first` in `crates/mcp/tests/mcp_prompts.rs`: initialize, then the `instructions` contain the exact sentence from contracts/mcp-tools.md "Server info"
- [x] T019 [P] [US1] Write failing tests `get_system_prompt_listed_with_call_first_description` and `get_system_prompt_returns_file` in `crates/mcp/tests/mcp_prompts.rs`, per contracts/mcp-tools.md "Tool: get_system_prompt"
- [x] T020 [P] [US1] Write a failing test `health_check_returns_ok` in `crates/mcp/tests/mcp_prompts.rs`: right after connecting, and before any other call, `health_check` returns `isError: false` with `status` `ok`, the server name and version, all 4 skills listed, `next_tool` = `get_system_prompt`, and the exact `next_step` sentence (contracts/mcp-tools.md "Tool: health_check", spec FR-014, FR-015, SC-001, SC-005)

### Implementation for User Story 1

- [x] T021 [US1] Set `instructions` on `#[tool_handler]` to the contract sentence in `crates/mcp/src/tools/mod.rs`
- [x] T022 [US1] Implement the `get_system_prompt` tool (empty input, returns `PromptManager::system()` as one text item, with the contract description) in `crates/mcp/src/tools/prompts.rs`
- [x] T023 [US1] Implement the `health_check` tool (empty input, reads only the in-memory `PromptManager` state, returns the contract JSON, including `next_tool` and `next_step`) in `crates/mcp/src/tools/health.rs` and register it on the `TravelerMcp` router, so the T020 test passes
- [x] T024 [US1] Write the initial `prompts/system.md` from the architecture's draft rules 1–10, adding the reply-language rule (spec FR-013: reply in the user's writing language; use the traveler's language setting only for defaults and the saved plan)
- [x] T025 [US1] Add a test `system_prompt_has_language_rule` in `crates/mcp/tests/mcp_prompts.rs`, asserting the served system prompt contains the FR-013 rule

**Checkpoint**: US1 tests pass. Claude Code connected over stdio calls `get_system_prompt` first.

---

## Phase 4: User Story 2 - Assistant loads a planning skill by name (Priority: P1)

**Goal**: `get_skill` returns each of the 4 skills. Any other name returns an error listing the valid names.

**Independent Test**: call `get_skill` for all 4 names and compare to the files, then call it with `bogus` and `../system` and expect `isError: true` with the 4 names.

### Tests for User Story 2 ⚠️

- [x] T026 [P] [US2] Write a failing test `get_skill_each_name` in `crates/mcp/tests/mcp_prompts.rs` (all 4 names, content equals the file)
- [x] T027 [P] [US2] Write a failing test `get_skill_unknown_lists_valid` in `crates/mcp/tests/mcp_prompts.rs` (`bogus`, `Review`, `../system`, which give `isError: true` and the exact contract message)
- [x] T028 [P] [US2] Write failing unit tests for `PromptManager::skill` with an unknown name in `crates/core/src/prompts/manager.rs` (returns `UnknownSkill` with `valid` = `SkillName::ALL`)

### Implementation for User Story 2

- [x] T029 [US2] Implement the `get_skill` tool with a schemars input struct `{ name: String }`, mapping `UnknownSkill` to an `isError: true` text result, in `crates/mcp/src/tools/prompts.rs` (contracts/mcp-tools.md "Tool: get_skill", research.md R5)
- [x] T030 [P] [US2] Write `prompts/skills/discovery.md`: the questions to ask before planning (length, interests, pace, budget, companions, origin)
- [x] T031 [P] [US2] Write `prompts/skills/deep-dive.md`: neighbourhoods, seasonality, crowds, local food, lesser-known stops
- [x] T032 [P] [US2] Write `prompts/skills/itinerary.md`: sensible routing, pacing and transport; don't overpack a day
- [x] T033 [P] [US2] Write `prompts/skills/review.md`: find missing information, impossible timings and over-packed days, and fix them before saving (spec FR-010)
- [x] T034 [US2] Add a test `review_skill_covers_checks` in `crates/mcp/tests/mcp_prompts.rs`, asserting `review.md` mentions missing information, impossible timings and over-packed days

**Checkpoint**: US1 and US2 both pass on their own.

---

## Phase 5: User Story 3 - Maintainer changes the rules without a rebuild (Priority: P2)

**Goal**: a saved prompt edit is served within 5 seconds with no restart. If a read fails, the last good content keeps being served.

**Independent Test**: start on a temp `prompts/`, edit `skills/review.md`, and poll `get_skill("review")` until it changes (at most 5 seconds). Then delete the file and check the old text is still served.

### Tests for User Story 3 ⚠️

- [x] T035 [P] [US3] Write failing unit tests `reload_replaces_doc` and `keeps_last_good_on_read_error` for `PromptManager::reload(PromptKey)` in `crates/core/src/prompts/manager.rs` (FakePromptStore with toggled failures)
- [x] T036 [P] [US3] Write a failing integration test `reload_within_5s` in `crates/core/tests/watch.rs`: temp dir, edit a file, then poll `skill("review")` for up to 5 seconds

### Implementation for User Story 3

- [x] T037 [US3] Implement `PromptManager::reload(PromptKey)`: replace the doc on success; on failure keep the old doc and `tracing::warn!` (data-model.md `PromptSnapshot` lifecycle)
- [x] T038 [US3] Implement `watch::spawn(root, manager, poll: bool)` in `crates/core/src/watch.rs`: a notify recommended watcher, or `PollWatcher` when `poll` is set, with a 300 ms debounce, mapping file paths to `PromptKey` and ignoring files outside the 5 known paths (research.md R3)
- [x] T039 [US3] Start the watcher from `AppState::build` using `PROMPTS_POLL`, in `crates/mcp/src/state.rs`

**Checkpoint**: editing any prompt file shows up in the next call within 5 seconds.

---

## Phase 6: User Story 4 - Developer runs the whole stack locally (Priority: P2)

**Goal**: one command each to start, stop, migrate, test and build. The MCP server is reachable over localhost HTTP.

**Independent Test**: `make up`, then `docker compose ps` shows everything healthy, then `scripts/smoke-http.sh` passes, then `make migrate` succeeds, then `make down`.

### Tests for User Story 4 ⚠️

- [x] T040 [P] [US4] Write `scripts/smoke-http.sh`. It runs initialize, `health_check`, `tools/list`, `get_system_prompt`, `get_skill review` and `get_skill bogus` against `http://127.0.0.1:8090/mcp` with curl, exits non-zero on any mismatch, and takes an optional skill name argument (quickstart.md step 3).
- [x] T041 [P] [US4] Write a failing test `http_transport_binds_localhost` in `crates/mcp/tests/http.rs`: start with `--transport http` on an ephemeral `127.0.0.1` port, then a client connects, `health_check` returns `ok`, and it lists 3 tools

### Implementation for User Story 4

- [x] T042 [US4] Add `--transport stdio|http` parsing to `crates/mcp/src/main.rs`. HTTP nests rmcp `StreamableHttpService` at `/mcp` in an axum router and binds `MCP_BIND` (research.md R2).
- [x] T043 [P] [US4] Create `docker/server.Dockerfile`: multi-stage cargo build, slim runtime, `CMD ["traveler-mcp","--transport","http"]` with `MCP_BIND=0.0.0.0:8090`
- [x] T044 [US4] Create `docker-compose.yml` with services:
  - `server`: ports `127.0.0.1:8090:8090`, `./prompts:/app/prompts:ro`, `PROMPTS_POLL=1`
  - `postgres:16` and `redis:7`, with health checks
- [x] T045 [US4] Add the `up` (`docker compose up -d --build --wait`), `down` and `migrate` (`sqlx migrate run`) targets to the `Makefile`, and make `test` run `scripts/smoke-http.sh` when the stack is up

**Checkpoint**: quickstart.md steps 2–4 and 6 succeed.

---

## Phase 7: Polish & Cross-Cutting Concerns

- [x] T046 [P] Add a `README.md` section on running the stack and connecting Claude Code over stdio (quickstart.md step 5)
- [x] T047 [P] Add a check that no LLM client crates are dependencies, with a comment in the workspace `Cargo.toml` (spec FR-012)
- [x] T048 Run `make test` and the quickstart.md validation end to end. Fix any fmt or clippy findings.

---

## Dependencies & Execution Order

- **Setup (T001–T005)** → **Foundational (T006–T017)** → the user stories.
- **US1 (T018–T025)** and **US2 (T026–T034)** depend only on Foundational and can run in parallel.
- **US3 (T035–T039)** depends on Foundational. It doesn't need US1 or US2 to be complete, but its integration check reuses `get_skill` once US2 is done.
- **US4 (T040–T045)** depends on Foundational. Its smoke script expects the US1 and US2 tools.
- **Polish** comes after all the stories.
- **Within each story:** tests first, then the implementation, then the checkpoint.

## Parallel Example: User Story 2

```text
T026, T027, T028 together (separate test files/modules)
then T029
then T030, T031, T032, T033 together (separate .md files)
then T034
```

## Implementation Strategy

1. **MVP:** Setup → Foundational → US1. Stop and check that Claude Code calls `get_system_prompt` first.
2. **Add US2:** the four skills, which makes the planning method usable.
3. **Add US3:** hot reload, for fast rule iteration.
4. **Add US4:** the Compose stack, so later features have PostgreSQL and Redis running.
5. **Polish.**
