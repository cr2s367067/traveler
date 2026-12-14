# Implementation Plan: MCP Prompts and Skills

**Branch**: `001-mcp-prompts-skills` | **Date**: 2026-12-09 | **Spec**: [spec.md](./spec.md)

**Input**: Feature specification from `/specs/001-mcp-prompts-skills/spec.md`

## Summary

This feature sets up the Rust workspace and the MCP server that local desktop assistants connect to without authentication, over stdio and localhost-only streamable HTTP. It exposes three tools:
- `health_check`: after connecting, the assistant calls it to confirm the connection works and Traveler is ready (an event check instead of a time limit, because the server is local only).
- `get_system_prompt`: the server `instructions` say to call it first.
- `get_skill(name)`: covers a fixed list of four skills.

The prompt content lives in `prompts/` and is held in memory by a `core` prompt manager. A `notify` watcher reloads it within 5 seconds, and the last good content is kept whenever a read fails. Docker Compose and a Makefile provide `up`, `down`, `migrate`, `test` and `build`.

## Technical Context

- **Language/Version**: Rust stable (edition 2021), MSRV pinned in `rust-toolchain.toml`
- **Primary Dependencies**: rmcp (with `server`, `transport-io`, `transport-streamable-http-server` features), tokio, axum, notify, serde, schemars, thiserror, anyhow, tracing and tracing-subscriber, figment
- **Storage**: Markdown files in `prompts/`, held in memory. No database tables in this feature, though PostgreSQL and Redis containers start for later features.
- **Testing**: `cargo test`. Unit tests use the prompt manager with a fake store. Integration tests drive the MCP server through an in-process rmcp client over a duplex stream.
- **Target Platform**: Linux container (Docker Compose) and the developer's machine (macOS/Linux) for stdio
- **Project Type**: Rust workspace with library crates (`core`) and binary crates (`mcp`)
- **Performance Goals**: no latency target (local only). Connection success is confirmed by the `health_check` tool (SC-001). Prompt reads are served from memory.
- **Constraints**:
  - HTTP binds to `127.0.0.1` only.
  - No LLM calls.
  - Reloads land within 5 seconds of a save.
  - The server must not start if a required prompt file is missing.
- **Scale/Scope**: one local user, 5 prompt files, 3 tools

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Principle | Check | Status |
|---|---|---|
| I. User's LLM reasons | The server only returns file text and makes no LLM calls (FR-012) | Pass |
| II. Writes only through MCP | No writes in this feature | Pass (not applicable) |
| III. One schema | Tool input schemas are derived with schemars from Rust types | Pass |
| IV. Layered boundaries | `mcp` reads prompts only through `core::PromptManager` and never touches files | Pass |
| V. PostgreSQL truth / Redis cache | Not used by this feature | Pass (not applicable) |
| VI. Facts, field-level errors | An unknown skill gets an error that lists the valid names | Pass |
| VII. Test-first | Tasks put the tests before each implementation; every story has an independent test | Pass |
| VIII. Clean code | `PromptStore` trait (repository) → `PromptManager` (manager) → `TravelerMcp` (entry); one `AppState::build` factory | Pass |
| IX. Simple local infra | Compose plus Makefile targets; `prompts/` is mounted, not baked into the image | Pass |

Re-check after design: **Pass**. There are no violations, so Complexity Tracking is empty.

## Project Structure

### Documentation (this feature)

```text
specs/001-mcp-prompts-skills/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
│   └── mcp-tools.md
└── tasks.md             # /speckit-tasks
```

### Source Code (repository root)

```text
Cargo.toml                    # workspace: crates/core, crates/mcp
rust-toolchain.toml
crates/
├── core/
│   ├── Cargo.toml
│   └── src/
│       ├── lib.rs
│       ├── error.rs                  # CoreError (thiserror)
│       ├── prompts/
│       │   ├── mod.rs
│       │   ├── skill.rs              # SkillName enum (fixed 4), parse
│       │   ├── store.rs              # PromptStore trait + FsPromptStore
│       │   └── manager.rs            # PromptManager: in-memory snapshot, reload, last-good
│       └── watch.rs                  # notify watcher → PromptManager::reload
└── mcp/
    ├── Cargo.toml
    ├── src/
    │   ├── main.rs                   # parse --transport stdio|http, init tracing, run
    │   ├── config.rs                 # figment: PROMPTS_DIR, MCP_BIND (127.0.0.1:8090)
    │   ├── state.rs                  # AppState::build(config) -> anyhow::Result<AppState>
    │   └── tools/
    │       ├── mod.rs                # TravelerMcp: #[tool_router] + #[tool_handler(instructions)]
    │       ├── health.rs             # health_check
    │       └── prompts.rs            # get_system_prompt, get_skill
    └── tests/
        └── mcp_prompts.rs            # in-process rmcp client: list tools, instructions, calls
prompts/
├── system.md
└── skills/{discovery,deep-dive,itinerary,review}.md
docker/
└── server.Dockerfile
docker-compose.yml                    # server, postgres, redis; prompts/ mounted read-only
Makefile                              # up, down, migrate, test, build
migrations/                           # empty for now (.gitkeep)
.env.example
```

**Structure Decision**: this is the Rust workspace from the architecture, using only the crates this feature needs (`core` and `mcp`). `api`, `travel-data` and `web/` are added by later features. Layering follows `backend-layering`:
- **Repository:** the `PromptStore` trait does the file I/O.
- **Manager:** `PromptManager` holds the in-memory state and the rules.
- **Entry:** the tools in `crates/mcp/src/tools/`.

Wiring happens in `AppState::build`.

## Complexity Tracking

No violations.
