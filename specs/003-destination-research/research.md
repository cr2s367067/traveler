# Research: Destination Research

## R1 Data source
- Decision: curated `data/travel.json` in the repo, imported by `traveler-import` (user decision 2026-12-14).
- Rationale: no API keys, works offline, reviewable data. Costs are approximate and labelled so.
- Alternatives: external places/routing APIs (rejected by the user for now).

## R2 Route estimates
- Decision: haversine distance × detour factor; time = distance / mode speed (+ 2 h airport time for flights); rounded up to whole minutes; output ISO 8601 duration and minutes; `estimate: true` plus a `method` sentence.
- Rationale: honest, deterministic, testable; constitution VI satisfied by labelling.
- Alternatives: OSRM container (heavy, needs map extracts).

## R3 Import semantics
- Decision: parse + validate the whole file (serde with `deny_unknown_fields`, then range/reference checks with entry-named errors); then in one transaction `DELETE` both tables and `INSERT` all rows; after commit `SCAN MATCH search:*` + `DEL`.
- Rationale: idempotent, removes stale entries, all-or-nothing.

## R4 Search ranking
- Decision: filter `budget_level <= budget` and `days_min <= days`; if interests given, require overlap; order by overlap count desc, then "in origin's likely list" first, then name; limit 10.
- Rationale: simple SQL, predictable.

## R5 Search cache key
- Decision: `search:` + hex of a 64-bit FNV-1a hash of the normalised query JSON (origin, sorted interests, days, budget). Value: the full JSON answer. TTL 600 s.
- Rationale: stable across processes and Rust versions (std `DefaultHasher` is not guaranteed stable); no new crate.

## R6 EU origins
- Decision: a fixed list of the 27 EU member codes maps to the `EU` defaults row.

## R7 Compose
- Decision: one-shot `import` service (same image, `command: traveler-import`, mounts `./data`), `server` depends on it with `service_completed_successfully`. `make import` runs the binary locally.
