# Tasks: Plan Viewer Site

**Input**: Design documents from `/specs/004-plan-viewer-site/`
**Prerequisites**: plan.md, spec.md, research.md, contracts/rest-api.md

**Tests**: required (constitution VII). Each test task is written and seen failing before its implementation.

## Format: `[ID] [P?] [Story] Description`

---

## Phase 1: Setup

- [x] T001 Add `crates/api` (package `traveler-api`, binary) to the workspace with deps traveler-core, axum, tokio, serde_json, tower-http (fs), tracing; dev-deps tower (util), sqlx, http-body-util
- [x] T002 [P] Scaffold `web/` (Bun + Vite + React + TS, react-router, maplibre-gl, vitest, jsdom, @testing-library/react, @biomejs/biome) with `bun run check` (biome + tsc) and `bun run test`; Vite proxy `/api` → 8091
- [x] T003 Extend `make test` with `cd web && bun install --frozen-lockfile && bun run check && bun run test`; add `make api-dev`, `make web-dev`

**Checkpoint**: `make test` passes with empty API and web test suites.

---

## Phase 2: User Story 4 - Read-only API (P1)

- [x] T004 [US4] Write failing tests in `crates/api/tests/api.rs`: health ok; list newest first + cursor paging + bad cursor 400 + limit 0/101 400; plan by id 200, unknown/malformed 404; POST/PUT/PATCH/DELETE 405 (SC-004); openapi `components.schemas.Plan` equals `plan` schema of `save_plan` input (SC-005); update via `PlanManager` then GET is fresh
- [x] T005 [US4] Implement `crates/api/src/{lib.rs,routes.rs,openapi.rs,main.rs}` (config from env: DATABASE_URL, REDIS_URL, API_BIND default 127.0.0.1:8091, WEB_DIR optional; static files + SPA fallback when WEB_DIR set)

**Checkpoint**: API answers per contracts/rest-api.md.

---

## Phase 3: User Story 1 - Plan viewer (P1) 🎯 MVP

- [x] T006 [P] [US1] Write failing unit tests for `web/src/format.ts` (`formatDuration` PT6H30M → "6 h 30 min", `formatCost`, `formatDates`, `dayColour` cycles 6 colours) and `numberStops` (global numbering across days)
- [x] T007 [P] [US1] Write failing tests `web/src/pages/PlanPage.test.tsx`: header facts; 3 cards; timeline lists every stop in order with number/type/notes; day chip filters timeline and the props given to the mocked `PlanMap`
- [x] T008 [US1] Implement `types.ts`, `api.ts`, `format.ts`, `components/{SummaryCards,Timeline,DayChips}.tsx`, `pages/PlanPage.tsx`, `App.tsx` routes, `styles.css` from the design tokens
- [x] T009 [US1] Implement `components/PlanMap.tsx` (MapLibre, OpenFreeMap liberty, per-day line + numbered circles, fitBounds, tile-failure message)

---

## Phase 4: User Story 2 - States (P1)

- [x] T010 [P] [US2] Write failing tests: not found (404) state with link to `/`; plan without summary/days renders "not given"; network error shows retry that refetches
- [x] T011 [US2] Implement `components/States.tsx` and wire loading/not-found/error states in `PlanPage`

---

## Phase 5: User Story 3 - My plans (P2)

- [x] T012 [P] [US3] Write failing tests `web/src/pages/PlansPage.test.tsx`: list newest first with links; "Load more" appends next page and hides at the end; empty state
- [x] T013 [US3] Implement `pages/PlansPage.tsx`

---

## Phase 6: Polish

- [x] T014 Add `docker/site.Dockerfile` and Compose service `site` (127.0.0.1:5173, WEB_DIR, healthcheck `/api/health`, depends on postgres/redis healthy); `.dockerignore` keeps `web/` sources but not `web/node_modules`
- [x] T015 [P] README (site, API, dev loop) and `scripts/smoke-http.sh` check of `/api/health` and the saved plan via `/api/plans/{id}` and the page HTML at `/plans/{id}`
- [x] T016 Run `make test`, `make up`, smoke, quickstart 1–3; open the saved plan in a browser and check map, cards, timeline at desktop and 390 px

## Dependencies

Setup → US4 (API) → US1 → US2 → US3 → Polish. Web tests stub `fetch`, so US1–US3 can be built before the API is up.
