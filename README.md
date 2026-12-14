# Traveler

A local trip planner. Your own AI assistant (Claude Code, Claude Desktop) does the reasoning; the Traveler MCP server gives it the rules and planning skills to follow.

## What's here (features 001–004)
- `traveler-mcp`: a Rust MCP server with 10 tools:
  - `health_check`: confirms the connection and names the next tool to call.
  - `get_system_prompt`: the rules to follow. The assistant calls it first.
  - `get_skill(name)`: `discovery`, `deep-dive`, `itinerary` or `review`.
  - `save_plan(plan)`: validates and stores a finished plan; returns `plan_id` and a link (`SITE_URL/plans/<id>`). An invalid plan returns every field error at once.
  - `get_plan(plan_id)`, `update_plan(plan_id, changes)` (JSON Merge Patch), `list_plans(limit?, cursor?)`.
  - `search_destinations(origin, interests?, days?, budget?)`: up to 10 destinations from Traveler's data; missing values use defaults for US, JP, TW or EU origins.
  - `get_destination_details(id)`: logistics, daily costs, best months, seasonal notes, neighbourhoods.
  - `get_route(stops, mode)`: distance and time between stops, estimated from coordinates (not a timetable).
- Travel data is the curated file `data/travel.json` (approximate costs in USD). `make import` loads it (all-or-nothing, clears cached searches); `make up` runs the import before the server starts.
- Plans are stored in PostgreSQL (migrations in `migrations/`, applied on start) with a Redis read cache (10 min, cleared on update; Traveler keeps working if Redis is down).
- The site at http://127.0.0.1:5173 (`web/`: React + TypeScript + Vite on Bun, MapLibre with free OpenFreeMap tiles): `/` lists your plans, `/plans/<id>` shows a plan with summary cards, a map of numbered stops joined day by day, and a day-by-day timeline. It reads plans through the read-only API `traveler-api` (`/api/health`, `/api/plans`, `/api/plans/{id}`, `/api/openapi.json`); only the MCP tools can change plans.
- Prompts live as Markdown in `prompts/`. Edits are served within 5 seconds, with no restart.

## Run the stack (Docker Compose)
Needs Docker, GNU make, and the Rust toolchain from `rust-toolchain.toml`.

```bash
cp .env.example .env
make up                  # server, site, postgres:16, redis:7 (+ one-shot import); waits until all are healthy
scripts/smoke-http.sh    # calls every tool over http://127.0.0.1:8090/mcp
make migrate             # sqlx migrate run (needs: cargo install sqlx-cli --no-default-features --features postgres,rustls)
make down
```

Everything binds to `127.0.0.1` only. There is no sign-in: this is local-only.

| Command | Does |
|---|---|
| `make test` | fmt, clippy, all Rust tests, web lint/types/tests (needs Bun); also runs `scripts/smoke-http.sh` when the stack is up |
| `make build` | release build |
| `make up` / `make down` | start / stop the Compose stack |
| `make migrate` | apply `migrations/` to PostgreSQL |
| `make import` | load `data/travel.json` into PostgreSQL (safe to re-run) |
| `make api-dev` + `make web-dev` | site dev loop: API on 8091, Vite on 5173 proxying `/api` (stop the `site` container first) |

## Connect Claude Code over stdio

```bash
cargo build -p traveler-mcp --release
claude mcp add traveler -e PROMPTS_DIR="$PWD/prompts" -- "$PWD/target/release/traveler-mcp" --transport stdio
```

Then ask it to "plan a trip". It calls `get_system_prompt` first (it may call `health_check` before that).

To use the Compose server instead, point your client at `http://127.0.0.1:8090/mcp`.

## Config
Read from `.env` at the repo root, then the environment (which wins):

| Variable | Default | Meaning |
|---|---|---|
| `PROMPTS_DIR` | `./prompts` | folder with `system.md` and `skills/*.md` |
| `MCP_BIND` | `127.0.0.1:8090` | HTTP address for `--transport http` |
| `PROMPTS_POLL` | `false` | `1`/`true` polls for file changes (for Docker bind mounts) |
| `DATABASE_URL` | `postgres://traveler:traveler@127.0.0.1:5432/traveler` | PostgreSQL; migrations run on start |
| `REDIS_URL` | `redis://127.0.0.1:6379` | Plan read cache (optional at runtime) |
| `SITE_URL` | `http://127.0.0.1:5173` | Base of the plan links `save_plan` returns |
| `RUST_LOG` | — | log filter, e.g. `info` |

## Edit the prompts
Change any file in `prompts/` and save. The next tool call returns the new text. If a file becomes unreadable or empty, the last good version keeps being served and a warning is logged.
