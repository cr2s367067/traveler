# Quickstart: Plan Storage

1. `make up` — PostgreSQL and Redis healthy; the server applies `migrations/` at startup.
2. `make test` — starts `postgres` and `redis` if needed, then runs:
   - validation unit tests (all errors with paths, cross-field rules)
   - `plans_pg` repository tests (`#[sqlx::test]`, a fresh database each)
   - `mcp_plans` tool tests: save → get, invalid → errors, update → fresh read, list order and paging, Redis down → still works
3. `scripts/smoke-http.sh` — now also saves a small plan, reads it back, updates its title, and lists plans (4 + 3 = 7 tools).
4. Stop Redis (`docker compose stop redis`), call `get_plan` again — it still works. `docker compose start redis`.
