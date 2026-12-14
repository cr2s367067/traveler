# Research: Plan Storage

## R1. Validation that reports every error
- **Decision:** generate the JSON Schema for `PlanInput` with schemars (lengths, ranges, enum, patterns, `deny_unknown_fields`) and validate incoming JSON with the `jsonschema` crate, collecting all errors. Convert each error's instance pointer (`/days/2/stops/0/lat`) to `days[2].stops[0].lat`. Then run the rules JSON Schema can't express: `end_date >= start_date`, unique `days[].index`, `summary.travel_time` is an ISO 8601 duration. Only when there are no errors is the value deserialized into `PlanInput`.
- **Rationale:** serde stops at the first error; the spec needs all errors at once (FR-003, SC-002). Reusing the schemars schema keeps one schema (constitution III).
- **Alternatives:** `validator` crate (second source of rules); hand-written checks (duplicates the schema).

## R2. Storage
- **Decision:** sqlx 0.9 with runtime queries (`query_as`), not compile-time macros, so builds don't need a live database. `plans` as in architecture §5. Migrations in `migrations/`, embedded with `sqlx::migrate!` and run by `AppState::build`; `make migrate` stays for manual use.
- **Rationale:** idempotent startup migrations make `make up` enough; runtime queries keep `cargo build` offline.

## R3. Cache
- **Decision:** `redis` 1.8 `ConnectionManager`. `CachedPlanRepository<R: PlanRepository>` decorates the PostgreSQL repo: `get` reads `plan:{id}`, on miss reads PG and `SET EX 600`; `update` writes PG then `DEL plan:{id}`; `list` always goes to PG. Any Redis error logs `warn!` and falls through to PG. If Redis can't connect at startup, the server starts without cache.
- **Rationale:** constitution V; SC-006.

## R4. update_plan semantics
- **Decision:** RFC 7386 JSON Merge Patch (`json-patch::merge`) applied to the stored plan's input fields, then full validation. `id`, `schema_version`, `created_at`, `updated_at` in changes → error.
- **Alternatives:** RFC 6902 JSON Patch (harder for an assistant to write); full replacement (wastes tokens for small edits).

## R5. Paging
- **Decision:** keyset on `(updated_at DESC, id DESC)`. Cursor is an opaque string `<updated_at micros>.<id>`. Limit default 20, max 100.

## R6. Config
- **Decision:** add `DATABASE_URL` (default `postgres://traveler:traveler@127.0.0.1:5432/traveler`), `REDIS_URL` (default `redis://127.0.0.1:6379`), `SITE_URL` (default `http://127.0.0.1:5173`). Compose sets the container URLs (`postgres`, `redis` hosts).

## R7. Testing
- **Decision:** validation and merge are pure unit tests. Repository tests use `#[sqlx::test(migrations = "../../migrations")]`, which creates a throwaway database per test from `DATABASE_URL`. `make test` starts the Compose `postgres` and `redis` first (`docker compose up -d --wait postgres redis`).
