---
name: backend-layering
description: This skill should be used before creating or editing any file in the Rust workspace (crates/core, crates/travel-data, crates/api, crates/mcp, migrations/). It defines the canonical backend folder tree, the entry -> manager -> repository layering, constructor-based dependency injection with trait objects, the single AppState factory per binary, error handling per crate, and how to test each layer. Apply it when adding a route, MCP tool, manager, repository, cache, or model, or when "adding a backend feature", "wiring a new service", "creating a handler", or "refactoring Rust code". Covers SR7 (manager layer, injection/factory style) and SR8 (clean folder structure, backend part).
user-invocable: false
---

# Backend Layering

Keep every Rust crate readable and swappable: thin entry points, business rules in managers, I/O in repositories, wiring in one factory per binary.

## Canonical folder tree

```
Cargo.toml                  # workspace
migrations/                 # sqlx migrations
crates/
  core/src/
    lib.rs
    error.rs                # thiserror enum
    models/                 # plan schema types (serde + schemars); core owns the schema
    managers/               # business logic, e.g. plan_manager.rs
    repositories/           # traits in mod.rs; postgres_*.rs; redis cache impls
    cache/                  # cache keys, invalidation helpers
    prompts/                # prompt loader
  travel-data/src/
    lib.rs, error.rs
    managers/
    repositories/           # or clients/ for external sources
  api/src/
    main.rs
    state.rs                # AppState + factory
    routes/                 # thin axum handlers
    openapi.rs              # utoipa
  mcp/src/
    main.rs
    state.rs                # AppState + factory
    tools/                  # thin MCP tool handlers
```

Tests: unit tests next to code in `#[cfg(test)] mod tests`; integration tests in `crates/*/tests/`.

## Hard rules

- `api` and `mcp` never touch PostgreSQL, Redis, or prompt files directly. Only through `core` (or `travel-data`).
- `core` owns the plan schema. Do not redefine plan types in other crates.
- Writes happen only through MCP tools. `api` is read-only.
- Redis is only a cache. If it is down, fall back to PostgreSQL.

## Layers

`routes/` or `tools/` -> `managers/` -> `repositories/`

| Layer | Does | Never does |
|-------|------|------------|
| Entry (route / tool) | Parse input, call one manager method, map result/error | SQL, cache calls, business rules |
| Manager | Business rules, validation, cache-then-repo orchestration | Construct dependencies, write SQL |
| Repository / client | I/O only (SQL, Redis, HTTP) | Business decisions |

## Dependency injection

- Managers receive dependencies through `new(...)` as `Arc<dyn Trait>`.
- Never construct a repository, pool, or client inside a manager.
- Async traits: use whatever plan.md / Cargo.toml chose. If native async-fn-in-trait is used, note it is not object-safe for `dyn`; then use `#[async_trait]` for traits held as `Arc<dyn ...>`.

## Factory

- One place per binary wires everything: `AppState::build(config: &Config) -> anyhow::Result<AppState>` in `state.rs`.
- Order: pools/clients -> repositories -> managers.
- Handlers receive `State<AppState>` (axum) or the tool context (mcp).
- No other module builds concrete dependencies.

## Compact example

```rust
// core/src/repositories/mod.rs
#[async_trait]
pub trait PlanRepository: Send + Sync {
    async fn get(&self, id: PlanId) -> Result<Option<Plan>, CoreError>;
}
#[async_trait]
pub trait PlanCache: Send + Sync {
    async fn get(&self, id: PlanId) -> Option<Plan>; // Redis error -> None (miss)
    async fn put(&self, plan: &Plan);
}

// core/src/managers/plan_manager.rs
pub struct PlanManager { repo: Arc<dyn PlanRepository>, cache: Arc<dyn PlanCache> }

impl PlanManager {
    pub fn new(repo: Arc<dyn PlanRepository>, cache: Arc<dyn PlanCache>) -> Self {
        Self { repo, cache }
    }
    pub async fn get_plan(&self, id: PlanId) -> Result<Plan, CoreError> {
        if let Some(p) = self.cache.get(id).await { return Ok(p); }
        let plan = self.repo.get(id).await?.ok_or(CoreError::NotFound)?;
        self.cache.put(&plan).await;
        Ok(plan)
    }
}

// api/src/state.rs
#[derive(Clone)]
pub struct AppState { pub plans: Arc<PlanManager> }

impl AppState {
    pub async fn build(config: &Config) -> anyhow::Result<Self> {
        let pool = PgPool::connect(&config.database_url).await?;
        let redis = redis::Client::open(config.redis_url.as_str())?;
        let repo = Arc::new(PostgresPlanRepository::new(pool));
        let cache = Arc::new(RedisPlanCache::new(redis));
        Ok(Self { plans: Arc::new(PlanManager::new(repo, cache)) })
    }
}

// api/src/routes/plans.rs
pub async fn get_plan(State(s): State<AppState>, Path(id): Path<PlanId>)
    -> Result<Json<Plan>, ApiError> {
    Ok(Json(s.plans.get_plan(id).await?))
}
```

## Errors

- Each library crate has `error.rs` with a `thiserror` enum (`CoreError`, `TravelDataError`).
- Binaries (`api`, `mcp`) use `anyhow` for startup/wiring.
- Map domain errors to HTTP / MCP errors in exactly one function per binary (e.g. `impl IntoResponse for ApiError` with `From<CoreError>`). Handlers use `?`.

## Testing

- Managers: unit tests with fake in-memory repositories/caches implementing the traits (e.g. `HashMap` behind a `Mutex`). Include a test where the cache always misses.
- Repositories: integration tests in `crates/*/tests/` against real PostgreSQL/Redis via `testcontainers`.
- Handlers: no logic to test beyond mapping; cover via a few API-level tests if needed.

## Edge cases

- Task file path in tasks.md conflicts with this tree: follow this tree and note the mapping (`tasks.md path -> actual path`) in the task report.
- Trivial pure function: put it in the module that uses it. Do not create a new layer or file for it.
- Redis down: the cache impl logs via `tracing::warn!` and returns a miss / ignores the put; the manager falls back to the repository. Never propagate a cache error to the caller.
- New external source in travel-data: put it in `clients/` (or `repositories/`) behind a trait, inject into a manager.
