# Research: Plan Viewer Site

## R1 Serving
- Decision: `traveler-api` serves `/api/*` and, when `WEB_DIR` is set, static files with `index.html` fallback (tower-http `ServeDir` + `ServeFile`). Compose binds `127.0.0.1:5173`. Dev: Vite 5173 with proxy `/api` → `127.0.0.1:8091`.
- Rationale: one local address matches `SITE_URL`; no CORS.

## R2 Map
- Decision: maplibre-gl with OpenFreeMap `https://tiles.openfreemap.org/styles/liberty` (free, no key). GeoJSON source per day: points (numbered circle + symbol layers) and a LineString.
- Alternatives: Leaflet (raster only), Google/Mapbox (keys).

## R3 OpenAPI
- Decision: build an OpenAPI 3.1 JSON in `openapi.rs` with paths written once and components from `schema_for::<Plan>()`, `schema_for::<PlanPage>()` (schemars, inlined). 3.1 uses JSON Schema 2020-12, so the schemas drop in unchanged.
- Alternatives: utoipa (second schema source; violates III).

## R4 Web tests
- Decision: Vitest + jsdom + Testing Library; `PlanMap` mocked in page tests; `fetch` stubbed. Pure helpers (`formatDuration`, `dayColour`, stop numbering) unit tested.

## R5 Lint/format
- Decision: Biome (`biome check`) in `bun run check`; `tsc --noEmit` for types.
