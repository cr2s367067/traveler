# Feature Plan

Sources: prd.md, architecture.md

## Features

| # | Feature name | Priority | Depends on | Traced requirements |
|---|--------------|----------|------------|---------------------|
| 1 | mcp-prompts-skills | P1 | — | R02, R05, R07, R08, R09, R27, R28, R29 |
| 2 | plan-storage | P1 | 1 | R03, R13, R14, R15, R16, R17, R18 |
| 3 | destination-research | P1 | 1 | R04, R10, R11, R12, R19, R20, R26 |
| 4 | plan-viewer-site | P1 | 2 | R01, R21, R22, R23, R24, R25, R31 |
| 5 | share-and-print | P2 | 4 | R30, R32 |

## Specify inputs

### 1. mcp-prompts-skills

Specs dir: specs/001-mcp-prompts-skills

Traveler is used through the user's own ChatGPT or Claude, which connects to one Traveler MCP server as a plugin. The user's assistant does all planning and reasoning; Traveler supplies the rules and skills that guide it. This feature delivers the MCP server's connection point and its prompt/skill tools.

User-facing behaviour:
- A user adds Traveler to their assistant and the assistant connects to the Traveler MCP server.
- Before using any other Traveler tool, the assistant calls `get_system_prompt()` and receives the rules it must follow. The tool description and the server's instructions both tell the assistant to call it first.
- The assistant calls `get_skill(name)` for `discovery`, `deep-dive`, `itinerary` or `review` and receives that skill's content. An unknown name returns an error listing the valid names.
- The system prompt and skills are Markdown files kept in the repository (`prompts/system.md`, `prompts/skills/*.md`); editing a file changes what the assistant receives without a rebuild.
- The `review` skill helps the assistant catch gaps, impossible timings and over-packed days before saving.
- The whole stack runs locally with one command set (start, stop, migrate, test, build).

In scope: MCP server connection, `get_system_prompt`, `get_skill`, the initial system prompt and four skill files (starting from the architecture's draft system prompt), reloading prompt files on change, the local run/test commands.

Out of scope: plan saving and reading (feature 2), destination search and routing (feature 3), the website (features 4–5), authentication.

Constraints stated by the docs (arch §1, §2, §3): no authentication; prompts and skills are Markdown files in `prompts/`, loaded into memory at start, not stored in the database; versioning is git history; local Docker Compose stack driven by a Makefile (`make up`, `make down`, `make migrate`, `make test`, `make build`).

Traced requirements: R02, R05, R07, R08, R09, R27, R28, R29.

### 2. plan-storage

Users want every trip plan their assistant produces to be structured, saved and editable later. This feature lets the assistant save, load, revise and list plans through MCP tools, with validation that tells the assistant exactly what to fix.

User-facing behaviour:
- The assistant calls `save_plan(plan)`. A valid plan is stored and the assistant receives a `plan_id` and the local site URL for it, which it gives to the user with a short summary.
- An invalid plan is rejected with clear, field-level errors so the assistant can fix the named fields and resubmit.
- The assistant calls `get_plan(plan_id)` to load a saved plan for revision, `update_plan(plan_id, changes)` to revise it, and `list_plans()` to see all saved plans.
- A plan is a structured document: title, number of travelers, origin (ISO country code), language (BCP 47), optional start and end dates, a summary block (cost estimate with currency, travel time, notes), and up to 30 days, each with up to 40 stops (name, type of transport/food/sightseeing/lodging/other, latitude, longitude, notes).
- Loading a recently read plan is fast; an updated plan is never served stale.

In scope: the plan schema and its validation, the four plan MCP tools, persistent plan storage, plan read caching and invalidation on update.

Out of scope: viewing plans on the site (feature 4), sharing and printing (feature 5), plan ownership and accounts (see open questions).

Constraints stated by the docs (arch §2, §3, §4, §5): one shared schema and validation path used by both MCP and REST; writes only through MCP tools; PostgreSQL is the source of truth with the full plan in a JSONB column and title, origin and dates copied to columns; Redis is only a cache (`plan:{id}`, short TTL, deleted on update) and the system falls back to PostgreSQL when it is empty or down; field limits as in the architecture's `Plan`, `Day`, `Stop` and `Summary` schemas.

Traced requirements: R03, R13, R14, R15, R16, R17, R18.

### 3. destination-research

Users want help deciding where to go, with real facts rather than invented ones. This feature gives the assistant tools to find destinations that fit the traveler, get details about them and work out travel between stops, with defaults personalised by the traveler's origin.

User-facing behaviour:
- The assistant calls `search_destinations(origin, interests, length, budget)` and receives matching destinations; missing preferences fall back to defaults for the traveler's origin (US, Japan, EU, Taiwan): likely destinations, typical trip length, language.
- The assistant calls `get_destination_details(id)` for logistics, costs, seasonality and neighbourhoods.
- The assistant calls `get_route(stops, mode)` for travel time and distance between stops.
- When Traveler has no data for something, the tools say so instead of inventing it.
- Repeated identical searches return quickly.
- Destination and origin-default data is loaded by a data import job.

In scope: the three research tools, destination and origin-default data storage, the import job, search result caching.

Out of scope: choosing an external routing or data provider (see open questions), plan saving (feature 2).

Constraints stated by the docs (arch §2, §3, §5, §6.3): `destinations` and `origin_defaults` tables in the same PostgreSQL database; Redis caches search results as `search:{hash of query}` with a short TTL, with fallback to PostgreSQL; travel data is written only by the import job.

Traced requirements: R04, R10, R11, R12, R19, R20, R26.

### 4. plan-viewer-site

After saving, the user opens the link their assistant returned (or opens the site directly) and sees the plan visualised. This feature delivers the read-only website and the read-only API behind it.

User-facing behaviour:
- Opening a plan link shows the plan viewer: an interactive map with numbered stops and the routes between them.
- A day-by-day timeline lists each day's stops in order, with type and notes.
- Summary cards show the cost estimate, travel time and key notes the assistant filled in when saving.
- A "My plans" page lists saved plans, newest first, with paging.
- An unknown plan id shows a clear "not found" state.
- The site never changes plans; it only reads them.

In scope: the website's plan viewer, timeline, summary cards and plan list; the read-only REST API (`/health`, `GET /plans` with limit and cursor, `GET /plans/{id}` with 404); a health check used by the local stack.

Out of scope: the share page and printable view (feature 5), editing plans on the site, accounts.

Constraints stated by the docs (arch §2, §3, §4, §6.2): the site talks only to the API; the API is read-only, local only and described with OpenAPI generated from the shared plan schema; plan reads go through the cache with PostgreSQL fallback; the plan list reads from PostgreSQL ordered by `updated_at`.

Traced requirements: R01, R21, R22, R23, R24, R25, R31.

### 5. share-and-print

Users want to share a plan and take it with them. This feature adds a share page for one plan and a clean printable layout.

User-facing behaviour:
- A share page shows one plan through its own link, so the user can send it to travel companions.
- A printable view shows the plan in a clean print layout.

In scope: the share page and the printable view, built on the plan viewer's data.

Out of scope: public vs unlisted visibility controls and ownership until the auth question is answered (see open questions).

Constraints stated by the docs (arch §2): print layout uses CSS print styles.

Traced requirements: R30, R32.

## Requirements

| ID | Requirement | Source |
|----|-------------|--------|
| R01 | Help users decide where to go and see the plan visualised | PRD §1 |
| R02 | Users add Traveler as a plugin to their own ChatGPT/Claude; one MCP server; the user's LLM does all reasoning | PRD §1, arch §1 |
| R03 | Every plan is structured, shareable and editable | PRD §1 |
| R04 | Personalise defaults by origin (US, Japan, EU, Taiwan) | PRD §1 |
| R05 | Simple infrastructure: one stack hosts MCP, site and DB | PRD §1, arch §1 |
| R06 | Connect step with one-time OAuth sign-in | PRD §2 step 1 |
| R07 | Assistant loads skills (discovery, deep-dive, itinerary, review) via `get_skill` | PRD §2 step 3, arch §3 |
| R08 | `get_system_prompt` is called first; tool description and server instructions say so | arch §3 |
| R09 | Prompts are Markdown files in `prompts/`, loaded into memory, reloaded on change, mounted into the container | arch §2 |
| R10 | `search_destinations` with origin defaults | PRD §2 step 4, arch §3 |
| R11 | `get_destination_details` | arch §3 |
| R12 | `get_route` | arch §3 |
| R13 | `save_plan` validates, stores, returns plan_id and local URL | PRD §2 step 6, arch §3, §6.1 |
| R14 | Invalid plans return clear field-level errors | PRD §2 data notes, arch §6.1 |
| R15 | `get_plan`, `update_plan`, `list_plans` | arch §3 |
| R16 | One plan schema (Plan, Day, Stop, Summary) shared by MCP and REST, generated with schemars | arch §3, §4 |
| R17 | `plans` table: JSONB document plus relational title, origin, dates | arch §2, §5 |
| R18 | Plan cache `plan:{id}`, invalidated on update, PostgreSQL fallback | arch §2, §6.2 |
| R19 | `destinations` and `origin_defaults` tables | arch §5 |
| R20 | Search cache `search:{hash}`, PostgreSQL fallback | arch §2, §6.1 |
| R21 | Plan viewer: map with numbered stops and routes | PRD §3 |
| R22 | Day-by-day timeline | PRD §3 |
| R23 | Summary cards (cost, travel time, notes) | PRD §3 |
| R24 | My plans list | PRD §3, arch §6.2 |
| R25 | Read-only REST API: `/health`, `/plans` (cursor), `/plans/{id}` (404) | arch §4 |
| R26 | Travel data written by a data import job | arch §6.3 |
| R27 | Makefile and Docker Compose (`up`, `down`, `migrate`, `test`, `build`) | arch §2 |
| R28 | Review skill catches gaps and over-packed days before saving | PRD §2 step 5 |
| R29 | Initial `prompts/system.md` from the architecture draft | arch §3 |
| R30 | Share page with a link for one plan (public or unlisted) | PRD §3 |
| R31 | Site entered via the returned link or directly | PRD §3, PRD §2 step 7 |
| R32 | Printable view | PRD §3 |
| R33 | MCP server exposes "shell" | PRD diagram, PRD §2 data notes |

## Traceability

| Requirement | Source | Feature |
|-------------|--------|---------|
| R01 | PRD §1 | 4 plan-viewer-site |
| R02 | PRD §1 | 1 mcp-prompts-skills |
| R03 | PRD §1 | 2 plan-storage |
| R04 | PRD §1 | 3 destination-research |
| R05 | PRD §1 | 1 mcp-prompts-skills |
| R06 | PRD §2 | out of scope: arch §1 says no authentication (open question) |
| R07 | PRD §2 | 1 mcp-prompts-skills |
| R08 | arch §3 | 1 mcp-prompts-skills |
| R09 | arch §2 | 1 mcp-prompts-skills |
| R10 | PRD §2 | 3 destination-research |
| R11 | arch §3 | 3 destination-research |
| R12 | arch §3 | 3 destination-research |
| R13 | PRD §2 | 2 plan-storage |
| R14 | PRD §2 | 2 plan-storage |
| R15 | arch §3 | 2 plan-storage |
| R16 | arch §4 | 2 plan-storage |
| R17 | arch §5 | 2 plan-storage |
| R18 | arch §2 | 2 plan-storage |
| R19 | arch §5 | 3 destination-research |
| R20 | arch §2 | 3 destination-research |
| R21 | PRD §3 | 4 plan-viewer-site |
| R22 | PRD §3 | 4 plan-viewer-site |
| R23 | PRD §3 | 4 plan-viewer-site |
| R24 | PRD §3 | 4 plan-viewer-site |
| R25 | arch §4 | 4 plan-viewer-site |
| R26 | arch §6.3 | 3 destination-research |
| R27 | arch §2 | 1 mcp-prompts-skills |
| R28 | PRD §2 | 1 mcp-prompts-skills |
| R29 | arch §3 | 1 mcp-prompts-skills |
| R30 | PRD §3 | 5 share-and-print |
| R31 | PRD §3 | 4 plan-viewer-site |
| R32 | PRD §3 | 5 share-and-print |
| R33 | PRD diagram | out of scope: no tool defined (arch open point 1) |

## Open questions

- "shell" in the PRD diagram has no tool. Define it or drop it. (source: PRD §2 data notes; arch open point 1)
- How does the assistant connect? Hosted ChatGPT/Claude can't reach `localhost`; is Claude Desktop/Claude Code over stdio or localhost HTTP the target? (source: arch open point 2)
- Is travel data a curated dataset, an external routing API, or both? (source: arch open point 3)
- Map provider: MapLibre (free, needs tiles) or Mapbox GL (paid)? (source: arch open point 4)
- Frontend picks: React Router or TanStack Router; Biome or ESLint + Prettier? (source: arch open point 5)
- System prompt rules to add or change, and reply language: traveler's language setting or the user's writing language? (source: arch open point 6)
- Port `8080` is a placeholder. (source: arch open point 7)
- PRD §2 step 1 says users sign in with OAuth; arch §1 says there is no authentication. (source: PRD §2, arch §1)
- PRD §2 data notes give plans an owner and visibility, and PRD §3 has "My plans" tied to the user's account and public/unlisted share links; arch §4–§5 have no owner or visibility fields. (source: PRD §2, §3; arch §4, §5)
- PRD §1 says one server hosts everything; arch §1 says it runs locally as a Docker Compose stack. Is local-only the target for now? (source: PRD §1, arch §1)
- arch §5 notes the database schema hasn't been reviewed yet. (source: arch §5)
