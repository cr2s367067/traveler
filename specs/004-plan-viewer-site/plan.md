# Implementation Plan: Plan Viewer Site

**Branch**: `004-plan-viewer-site` | **Date**: 2026-12-14 | **Spec**: [spec.md](./spec.md)

**Input**: Feature specification from `/specs/004-plan-viewer-site/spec.md`

## Summary

A new `crates/api` binary (`traveler-api`, axum) serves a read-only REST API under `/api` (health, plan list, plan by id, OpenAPI document generated from the `core` schemars types) and, in Compose, the built site from `web/dist` with SPA fallback, on `127.0.0.1:5173` (the `SITE_URL` default). The API reads through `core::PlanManager` with the same `CachedPlanRepository` as MCP. `web/` is React + TypeScript + Vite on Bun, React Router for `/` and `/plans/:id`, MapLibre GL with OpenFreeMap tiles, Biome for lint/format, Vitest + Testing Library for tests. In development, Vite on 5173 proxies `/api` to the API on 8091.

## Technical Context

- **Language/Version**: Rust 1.99.1; TypeScript 5, Bun 1.3
- **Primary Dependencies**: axum 0.8, tower-http (static files) — Rust; react, react-dom, react-router, maplibre-gl, vite, @vitejs/plugin-react, vitest, @testing-library/react, jsdom, @biomejs/biome — web
- **Storage**: none new (reads `plans` via `core`)
- **Testing**: API integration tests with `#[sqlx::test]` and `tower::ServiceExt::oneshot`; web component tests in jsdom with the map component mocked (no WebGL in jsdom); `make test` runs both
- **Target Platform**: local browser; Compose service `site`
- **Project Type**: web app (Rust API + React SPA)
- **Performance Goals**: plan view drawn < 2 s locally (SC-001)
- **Constraints**: read-only API; site talks only to API; localhost only; no keys for tiles
- **Scale/Scope**: one user; plans up to 30 × 40 stops

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Principle | Check | Status |
|---|---|---|
| I. User's LLM reasons | No LLM calls | Pass |
| II. Writes only through MCP | API has GET routes only; other methods 405 (tested) | Pass |
| III. One schema | OpenAPI components come from `core::plans::schema_for::<Plan>()` etc.; web types mirror them (checked by a test comparing to `save_plan`'s schema) | Pass |
| IV. Layered boundaries | `api` → `core::PlanManager`; `web` → `/api` only | Pass |
| V. PG truth / Redis cache | Same `CachedPlanRepository` (read-through, invalidated by `update_plan`) | Pass |
| VI. Facts | Missing data shown as "not given", never filled in | Pass |
| VII. Test-first | Test tasks precede implementation | Pass |
| VIII. Clean code | Small components: PlanView, SummaryCards, PlanMap, Timeline, DayChips, PlanList | Pass |
| IX. Simple local infra | One more Compose service; `make web-dev` for local dev | Pass |

Re-check after design: **Pass**.

## Project Structure

### Documentation (this feature)

```text
specs/004-plan-viewer-site/
├── plan.md
├── research.md
├── quickstart.md
├── contracts/rest-api.md
└── tasks.md
```

### Source Code (repository root)

```text
crates/api/
├── Cargo.toml
├── src/{main.rs, lib.rs, routes.rs, openapi.rs}
└── tests/api.rs
docker/site.Dockerfile          # bun build web → rust build api → runtime
web/
├── package.json, bun.lock, biome.json, tsconfig.json, vite.config.ts, index.html
└── src/
    ├── main.tsx, App.tsx, api.ts, types.ts, format.ts, styles.css
    ├── pages/{PlanPage,PlansPage}.tsx
    ├── components/{SummaryCards,Timeline,DayChips,PlanMap,States}.tsx
    └── **/*.test.tsx
```

## Complexity Tracking

None.
