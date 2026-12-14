# Data Model: Plan Storage

## PlanInput (what the assistant sends; `deny_unknown_fields`)
| Field | Type | Rule |
|---|---|---|
| title | string | 1–200 chars |
| travelers | integer | ≥ 1 |
| origin | string | `^[A-Z]{2}$` |
| language | string | BCP 47 shape `^[A-Za-z]{2,3}(-[A-Za-z0-9]{2,8})*$` |
| start_date, end_date | date (YYYY-MM-DD) or null | optional; end ≥ start |
| summary | Summary or null | optional |
| days | Day[] | max 30; default `[]`; `index` unique |

## Summary
| Field | Type | Rule |
|---|---|---|
| cost_estimate | {amount: number ≥ 0, currency: `^[A-Z]{3}$`} or null | optional |
| travel_time | string or null | ISO 8601 duration, e.g. `PT6H30M` |
| notes | string[] | default `[]` |

## Day
| index: integer ≥ 1 | title: string ≤ 200, optional | stops: Stop[] max 40 |

## Stop
| name: 1–200 chars | type: transport \| food \| sightseeing \| lodging \| other | lat: −90..90 | lng: −180..180 | notes: ≤ 2000, optional |

## Plan (stored and returned)
`PlanInput` fields plus `id` (uuid), `schema_version` (= 1), `created_at`, `updated_at` (RFC 3339).

## PlanSummary
`id, title, origin, start_date, end_date, updated_at`.

## PlanPage
`items: PlanSummary[]`, `next_cursor: string | null`.

## FieldError
`path` (e.g. `days[2].stops[0].lat`, `""` for the root), `message`.

## CoreError additions
| Variant | When |
|---|---|
| `PlanNotFound { id }` | unknown or malformed id |
| `InvalidPlan { errors: Vec<FieldError> }` | validation failed |
| `Storage(String)` | PostgreSQL failure (Redis failures never surface) |

## Table `plans`
As architecture §5: `id uuid pk default gen_random_uuid()`, `schema_version int`, `title`, `origin`, `start_date`, `end_date`, `data jsonb` (the PlanInput), `created_at`, `updated_at`, index `(updated_at desc)` — extended to `(updated_at desc, id desc)` for keyset paging.

## Cache key
`plan:{id}` → full Plan JSON, TTL 600 s, deleted on update.

## Traits
- `PlanRepository: Send + Sync` — `insert(PlanInput) -> Plan`, `get(Uuid) -> Option<Plan>`, `update(Uuid, PlanInput) -> Option<Plan>`, `list(limit, Option<Cursor>) -> PlanPage`.
- `PlanManager::new(repo: Arc<dyn PlanRepository>, site_url)` — `save(Value)`, `get(&str)`, `update(&str, Value)`, `list(Option<u32>, Option<String>)`, `url(id)`.
