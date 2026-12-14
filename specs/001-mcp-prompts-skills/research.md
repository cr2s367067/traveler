# Research: MCP Prompts and Skills

## R1. MCP SDK and server shape
- **Decision:** rmcp, the official Rust MCP SDK, at the latest stable version on crates.io when T001 runs, pinned exactly in `Cargo.toml`. The server handler uses `#[tool_router]` on the tools impl and `#[tool_handler(name = "traveler", instructions = "...")]` on `ServerHandler`.
- **Rationale:** the architecture names it, and its macros generate tool schemas with schemars (constitution III). The `instructions` field covers FR-003.
- **Alternatives considered:** hand-rolled JSON-RPC, which is far more code; `mcp-sdk-rs` and other community crates, which are less maintained.

## R2. Transports
- **Decision:** one binary, `traveler-mcp`, with `--transport stdio` (the default, for Claude Desktop and Claude Code) or `--transport http`. HTTP uses rmcp's `StreamableHttpService` nested in an axum router at `/mcp`, bound to `127.0.0.1:8090`.
- **Rationale:** clarification Q1 says local only, over stdio and localhost. Port 8090 avoids the API's planned 8080.
- **Inside Docker:** the container binds `0.0.0.0:8090`, and Compose publishes it only as `127.0.0.1:8090:8090`, so the host sees localhost only.
- **Alternatives considered:** SSE transport (deprecated in favour of streamable HTTP); stdio only (Compose couldn't serve it).

## R3. Prompt loading and reload
- **Decision:**
  - At startup, `PromptManager` loads all 5 files into an `Arc<RwLock<PromptSnapshot>>`. A missing file fails startup with its path named (FR-008).
  - A `notify` recommended watcher on `prompts/` debounces events by 300 ms, then reloads only the changed file. If the read fails, it logs a warning and keeps the old text.
  - Reads clone an `Arc<str>`, so they never block on I/O.
- **Rationale:** meets the 5-second target (SC-003) with a wide margin.
- **Alternatives considered:**
  - Reading the file on every request: simple, but it can't satisfy "keep the last good content".
  - Polling every 2 seconds: kept as a fallback, because Docker bind mounts on macOS can miss inotify events. `PROMPTS_POLL=1` switches the watcher to notify's `PollWatcher`.

## R4. Skill names
- **Decision:** a `SkillName` enum (`Discovery`, `DeepDive`, `Itinerary`, `Review`) with `FromStr`, mapping the exact strings `discovery`, `deep-dive`, `itinerary` and `review`. Anything else, including other cases, spaces and paths, returns `CoreError::UnknownSkill { valid: [...] }`.
- **Rationale:** clarification Q2 says a fixed list. Building file paths only from enum variants makes path traversal impossible (FR-005).
- **Alternatives considered:** reading the directory listing, rejected by Q2.

## R5. Tool error shape
- **Decision:** an unknown skill returns a tool result with `is_error: true` and the text `Unknown skill "<name>". Valid skills: discovery, deep-dive, itinerary, review.`, not a protocol error.
- **Rationale:** the assistant reads tool errors and can retry on its own (constitution VI). Protocol errors are often hidden from the model.

## R6. Config
- **Decision:** figment, reading environment variables and an optional `.env`: `PROMPTS_DIR` (default `./prompts`), `MCP_BIND` (default `127.0.0.1:8090`), `PROMPTS_POLL` (default off), `RUST_LOG`.
- **Alternatives considered:** dotenvy alone has no typed config.

## R7. Testing approach
- **Decision:**
  - **Unit tests:** `PromptManager` with an in-memory `FakePromptStore` covers load, missing file, reload, last-good and the unknown skill.
  - **Watcher test:** a temp directory, an edit, then polling `get` for up to 5 seconds.
  - **Integration tests:** rmcp client and server over `tokio::io::duplex`, checking instructions, `tools/list` and both tools.
  - **Smoke test:** `make test` also runs `scripts/smoke-http.sh` against Compose when the stack is up.
- **Rationale:** constitution VII. The tests are fast and need no containers for this feature.

## R8. Local infrastructure
- **Decision:**
  - **Compose services:** `server` (multi-stage Rust image running `traveler-mcp --transport http`), `postgres:16`, `redis:7`, plus health checks.
  - **Makefile targets:** `up`, `down`, `migrate` (`sqlx migrate run`, which no-ops with an empty `migrations/`), `test` (`cargo fmt --check && cargo clippy -- -D warnings && cargo test`), `build`.
- **Rationale:** architecture §2 environment and constitution IX. Starting PostgreSQL and Redis now means later features won't change the stack shape.
