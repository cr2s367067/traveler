# Data Model: Destination Research

## destinations (table)

| Column | Type | Rule |
|---|---|---|
| id | text PK | slug `^[a-z0-9-]{2,60}$` |
| name | text | 1–200 |
| country | text | ISO 3166-1 alpha-2 |
| lat / lng | double | −90..90 / −180..180 |
| interests | text[] | non-empty, each from the fixed list |
| budget_level | smallint | 1 budget, 2 mid, 3 high (file: `budget`: "budget"/"mid"/"high") |
| days_min / days_max | smallint | 1 ≤ min ≤ max ≤ 30 (file: `days` {min, max}) |
| details | jsonb | `DestinationDetails` |
| source | text | non-empty |

`DestinationDetails`: `summary` (string), `daily_cost` {`budget`, `mid`, `high`: number ≥ 0, `currency`: ISO 4217}, `logistics` {`arrival`, `getting_around`}, `best_months` (1–12, non-empty), `seasonal_notes` (string), `neighbourhoods` [{`name`, `description`}] (≥ 1).

## origin_defaults (table)

| Column | Type | Rule |
|---|---|---|
| origin | text PK | `US`, `JP`, `TW`, `EU` |
| language | text | BCP 47 |
| days | smallint | 1–30 |
| budget_level | smallint | 1–3 |
| currency | text | ISO 4217 |
| likely | text[] | destination ids that exist in the dataset |

## Dataset file `data/travel.json`

`{ "source": "...", "destinations": [Destination...], "origin_defaults": [OriginDefault...] }`. Validation errors name the entry (`destinations[3] (kyoto-jp).days_max`).

## Cache

`search:{fnv64 hex}` → search answer JSON, TTL 600 s; all `search:*` deleted after each import.
