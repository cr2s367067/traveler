# Contract: Read-only REST API

Base: `http://127.0.0.1:5173/api` (Compose) or `http://127.0.0.1:8091/api` (dev). JSON only. Any method other than GET/HEAD → 405.

| Method | Path | 200 | Errors |
|---|---|---|---|
| GET | `/api/health` | `{"status":"ok"}` | 503 `{"status":"unavailable"}` when PostgreSQL is unreachable |
| GET | `/api/plans?limit=&cursor=` | `PlanPage` `{items: [PlanSummary], next_cursor}` (same as `list_plans`) | 400 `{"error":"invalid_cursor","message"}`; 400 `{"error":"invalid_input",...}` for limit outside 1–100 |
| GET | `/api/plans/{id}` | `Plan` (same as `get_plan`) | 404 `{"error":"not_found","message":"No plan with id \"x\"."}` |
| GET | `/api/openapi.json` | OpenAPI 3.1 document; `components.schemas.Plan` = schemars schema of `Plan` | — |

Site routes (SPA): `/` My plans, `/plans/:id` viewer; unknown paths → index.html.
