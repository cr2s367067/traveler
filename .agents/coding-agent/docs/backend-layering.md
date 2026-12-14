# backend-layering

## Purpose
Layering, dependency-injection and factory rules for every Rust crate, so backend code stays readable and swappable.

## Covers
SR7 (backend `src/` with a manager layer, injection and factory style), SR8 (clean folder structure, backend part).

## When to use
Before creating or editing any file in the Rust workspace (`crates/*`, `migrations/`).

## Input
The task line and the target path.

## Output
The correct crate, folder and layer for the code, following these rules:
- **Entry** (`routes/`, `tools/`): parses input, calls one manager method, maps the result.
- **Manager** (`managers/`): business rules; dependencies come in through `new(...)` as `Arc<dyn Trait>`.
- **Repository** (`repositories/`, `clients/`): I/O only.
- **Factory:** one `AppState::build(config)` in each binary's `state.rs` wires pools → repositories → managers.

## Folder tree
`crates/{core,travel-data,api,mcp}/src/…` plus `migrations/`. `api` and `mcp` reach PostgreSQL and Redis only through `core`.

## Edge cases
- Task path conflicts with the tree: uses the tree and notes the mapping.
- Trivial pure function: stays in the module that uses it.
- Redis down: the cache returns a miss and the manager falls back to PostgreSQL.

## Location
`.agents/coding-agent/skills/backend-layering/SKILL.md`

## Example
"Get plan by id" → `PlanRepository` trait + `PostgresPlanRepository` → `PlanManager::get_plan` (cache, then repository) → `AppState::build` wiring → `routes/plans.rs` handler.
