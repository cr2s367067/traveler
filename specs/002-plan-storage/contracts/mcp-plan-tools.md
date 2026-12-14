# Contract: Plan tools (MCP)

All results are one text content item holding JSON. Errors use `isError: true`.

## Error bodies
- Validation: `{"error":"invalid_plan","message":"Plan not saved. Fix these fields and resubmit.","errors":[{"path":"days[0].stops[1].lat","message":"must be at most 90"}]}`
- Not found: `{"error":"not_found","message":"No plan with id \"<id>\"."}`
- Bad cursor: `{"error":"invalid_cursor","message":"..."}`

## `save_plan`
- **Description (start):** `Saves a finished trip plan and returns its id and link. If it fails, read the errors, fix the named fields and resubmit.`
- **Input:** `{"plan": <PlanInput>}` — the schema of `plan` is the PlanInput JSON Schema.
- **Result:** `{"plan_id":"<uuid>","url":"<SITE_URL>/plans/<uuid>","updated_at":"<rfc3339>"}`

## `get_plan`
- **Input:** `{"plan_id": string}` → full Plan JSON, or not_found.

## `update_plan`
- **Description (start):** `Revises a saved plan. Send only the changes as a JSON Merge Patch: fields you send replace the stored ones, null clears an optional field, and lists such as days are replaced whole.`
- **Input:** `{"plan_id": string, "changes": object}`
- **Result:** same as `save_plan` (same id). Errors: invalid_plan (nothing changed), not_found.

## `list_plans`
- **Input:** `{"limit"?: 1..100 (default 20), "cursor"?: string}`
- **Result:** `{"items":[PlanSummary...],"next_cursor":string|null}`, newest update first.
