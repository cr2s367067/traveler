# Traveler Architecture 

## 1. Overview

Traveler runs locally as one Docker Compose stack. It hosts an MCP server, a read-only REST API, and a web app, backed by PostgreSQL with Redis as a cache. The system prompt and skills are Markdown files. The LLM runs outside the stack, in the user's own ChatGPT or Claude, which connects through the plugin. There is no authentication.

```
  User ──rq──► User's ChatGPT/Claude ──MCP (plugin)──┐
    │                                                │
    │ open web site                                  ▼
    │                    ╔══════════════ LOCAL SERVER ══════════════╗
    │                    ║  ┌──────────────┐     ┌─────────────┐    ║
    └───────────────────►║  │ MCP server   │     │ site (React)│    ║
                         ║  │ system (.md) │     └──────┬──────┘    ║
                         ║  │ skills (.md) │            │ REST      ║
                         ║  │ plan         │            ▼ (read)    ║
                         ║  │ shell (?)    │     ┌─────────────┐    ║
                         ║  └──────┬───────┘     │ Backend API │    ║
                         ║         │ R/W         └──────┬──────┘    ║
                         ║         ▼                    ▼           ║
                         ║  ┌──────────────┐     ┌─────────────┐    ║
                         ║  │ PostgreSQL   │     │ Redis cache │    ║
                         ║  └──────────────┘     └─────────────┘    ║
                         ╚══════════════════════════════════════════╝
```

- The MCP server and the backend API share one Rust codebase and one validation path.
- Writes happen only through MCP tools. The site is read-only.

## 2. Tech Stack

### Frontend

| Item | Choice |
|---|---|
| Language | TypeScript |
| Framework | React |
| Build tool | Vite |
| Runtime and tooling | Bun (package manager, scripts) |
| Rendering | Web app that loads plans from the REST API |
| Map | MapLibre GL (or Mapbox GL) |

### Backend

| Item | Choice |
|---|---|
| Language | Rust |
| MCP server | Rust, runs locally with no authentication |
| REST API | Rust, described with OpenAPI, local only |
| Shared code | One crate for the plan schema and validation, used by both MCP and REST |
| Database | PostgreSQL |
| Cache | Redis |

### Storage

| Item | Choice |
|---|---|
| Database | PostgreSQL, the source of truth |
| Plans | JSONB column for the full plan document, with title, origin and dates as relational columns |
| Prompt and skills | Markdown files in `prompts/`, loaded into memory at start (not in the database) |
| Travel data | Destinations and per-origin defaults in the same database |
| Cache | Redis, never the source of truth. If it is empty or down, the server falls back to PostgreSQL. |
| Access from Rust | sqlx for PostgreSQL, the `redis` crate (async, with tokio) for Redis |
| Migrations | SQL migration files, run through sqlx-cli or `make migrate` |

**Prompt files**

```
prompts/
├─ system.md            # rules the agent must follow
└─ skills/
   ├─ discovery.md
   ├─ deep-dive.md
   ├─ itinerary.md
   └─ review.md
```

- Docker Compose mounts `prompts/` into the server container, so editing a file changes the rules without rebuilding the image.
- Versioning is git history, so there are no version or active columns.
- The server reloads on file change (using `notify`), or on restart if you skip file watching.

**What goes in Redis **

| Use | Key idea | Expiry |
|---|---|---|
| Plan reads | `plan:{id}` | Short TTL, deleted when the plan is updated |
| Destination search results | `search:{hash of query}` | Short TTL |

### Environment

| Item | Choice |
|---|---|
| Containers | Docker |
| Local orchestration | Docker Compose (Rust server, Vite dev server, PostgreSQL, Redis) |
| Task runner | Makefile (`make up`, `make down`, `make migrate`, `make test`, `make build`) |

### Libraries

These are suggestions, not decisions. Check current versions before you commit.

**Backend (Rust)**

| Need | Suggested library |
|---|---|
| Async runtime | tokio |
| Web framework | axum |
| MCP | rmcp (the official Rust MCP SDK), over streamable HTTP on localhost or stdio |
| PostgreSQL | sqlx |
| Redis | redis (async, with tokio) |
| Serialization | serde, serde_json |
| Schema and validation | schemars plus the jsonschema or validator crate |
| OpenAPI | utoipa |
| IDs and dates | uuid, chrono (or time) |
| File watching | notify (optional, for reloading `prompts/`) |
| Errors | thiserror (libraries), anyhow (binaries) |
| Config | dotenvy, or figment |
| Logging | tracing, tracing-subscriber |
| Testing | cargo test, testcontainers for Postgres and Redis |

**Frontend (TypeScript)**

| Need | Suggested library |
|---|---|
| UI | React |
| Build tool | Vite |
| Routing | React Router (or TanStack Router) |
| Map | maplibre-gl (with react-map-gl for React bindings) |
| API client | openapi-typescript and openapi-fetch, generated from the OpenAPI spec |
| Data fetching | TanStack Query |
| Styling | Tailwind CSS |
| Print view | CSS print styles |
| Testing | Vitest, React Testing Library |
| Lint and format | ESLint, Prettier (or Biome) |

**Dev tooling:** sqlx-cli (migrations), clippy and rustfmt, cargo-watch.

## 3. Components

```
 ┌──────────────────────── Rust workspace ────────────────────────┐
 │                                                                │
 │  ┌────────────┐   ┌────────────┐                               │
 │  │ mcp        │   │ api        │   axum routes, OpenAPI        │
 │  │ (tools,    │   │ (REST,     │                               │
 │  │  prompts)  │   │  read-only)│                               │
 │  └─────┬──────┘   └─────┬──────┘                               │
 │        └───────┬────────┘                                      │
 │                ▼                                               │
 │  ┌──────────────────────────────┐   ┌──────────────┐           │
 │  │ core                         │   │ travel-data  │           │
 │  │ plan schema, validation,     │◄──│ search,      │           │
 │  │ repositories, cache,         │   │ routing      │           │
 │  │ prompt loader                │   └──────┬───────┘           │
 │  └──┬──────────┬──────────┬─────┘          │                   │
 └─────┼──────────┼──────────┼────────────────┼───────────────────┘
       ▼          ▼          ▼                ▼
  PostgreSQL    Redis    prompts/ (.md)  external data sources

 web (React + Vite) ──REST──► api
```

| Component | Responsibility | Talks to |
|---|---|---|
| **mcp** | Exposes tools to the user's assistant, serves the system prompt and skills, no authentication | core, travel-data |
| **api** | Read-only REST for the site, serves the built frontend | core |
| **core** | Plan schema and validation, repositories for plans, cache reads and invalidation, loads the prompt files into memory | PostgreSQL, Redis, `prompts/` |
| **travel-data** | Destination search, destination details, routing between stops | PostgreSQL, Redis, external sources |
| **web** | Plan viewer, timeline, summary cards, printable view, plan list | api (REST) |
| **PostgreSQL** | Source of truth for plans and travel data | n/a |
| **Redis** | Cache for plans and search results | n/a |
| **prompts/** | Markdown files for the system prompt and skills | n/a |

**Rules**
- `mcp` and `api` never touch PostgreSQL, Redis or the prompt files directly. Both go through `core`.
- `core` owns the plan schema. The OpenAPI spec and the MCP tool schemas are both generated from it (schemars).
- `web` only talks to `api`.
- Redis is only a cache. If it is down, `core` falls back to PostgreSQL.
- Writes happen only through MCP tools.

### MCP tools 

| Tool | Purpose |
|---|---|
| **`get_system_prompt()`** | **Returns `prompts/system.md`, the rules the agent must follow. The agent calls this first, before any other tool.** |
| `get_skill(name)` | Returns `prompts/skills/{name}.md` (discovery, deep-dive, itinerary, review). Unknown names return an error that lists the valid names. |
| `search_destinations(origin, interests, length, budget)` | Finds matching destinations, with defaults by origin |
| `get_destination_details(id)` | Logistics, costs, seasonality, neighborhoods |
| `get_route(stops, mode)` | Travel time and distance between stops |
| `save_plan(plan)` | Validates and stores a plan, returns `plan_id` and the local site URL |
| `get_plan(plan_id)` | Loads a saved plan for revision |
| `update_plan(plan_id, changes)` | Revises a plan |
| `list_plans()` | All saved plans |

### How `get_system_prompt` works

- **Why a tool:** the MCP server cannot inject a system prompt into the user's assistant, and client support for MCP prompts varies.
- **Getting the agent to call it:** the tool description says "Call this first, before any other Traveler tool", and the MCP server's `instructions` field repeats it.
- **Storage:** the file `prompts/system.md`, held in memory by `core`.
- **Updates:** edit the file. No deploy and no database change.

### Draft `prompts/system.md`

```
You are planning a trip using the Traveler tools. Follow these rules.

1. Load first. Call get_system_prompt first. Then call get_skill("discovery")
   before you ask the user anything.
2. Ask before planning. Collect trip length, interests, pace, budget,
   travel companions, and where the traveler is starting from (origin).
   Do not build a plan until you have these.
3. Personalize by origin. Use the traveler's origin and language for
   defaults: likely destinations, trip length, transport, and budget.
4. Use the tools for facts. Get destination details, costs, and routes
   from Traveler tools. Do not invent prices, opening hours, or travel times.
   If the tools have no data, say so.
5. Go beyond headline sights. Use the deep-dive skill: neighborhoods,
   seasonality, crowds, local food, lesser-known stops.
6. Build a realistic itinerary. Use the itinerary skill: sensible routing,
   pacing, and transport. Do not overpack a day.
7. Review before saving. Run get_skill("review") and fix gaps, impossible
   timings, and overloaded days.
8. Save in the required format. Call save_plan with the exact plan schema,
   including coordinates for every stop and the summary block (cost estimate,
   travel time, notes). If validation fails, read the errors, fix the named
   fields, and resubmit.
9. Finish with the link. Give the user a short plan summary and the plan URL
   returned by save_plan. Do not paste the full itinerary again.
10. Stay in scope. Only plan travel. Do not claim to book anything.
```

## 4. OpenAPI Definition

The API is read-only and local only. Writes happen only through MCP tools. The system prompt and skills are served only through MCP, so they have no REST endpoints.

```yaml
openapi: 3.1.0
info:
  title: Traveler API
  version: 0.1.0
servers:
  - url: http://localhost:8080/api/v1

paths:
  /health:
    get:
      summary: Health check (used by Docker Compose)
      responses:
        "200":
          description: Server is up
          content:
            application/json:
              schema:
                type: object
                properties:
                  status: { type: string, example: ok }

  /plans:
    get:
      summary: List saved plans, newest first
      parameters:
        - { name: limit,  in: query, schema: { type: integer, default: 20, maximum: 100 } }
        - { name: cursor, in: query, schema: { type: string } }
      responses:
        "200":
          description: A page of plans
          content:
            application/json:
              schema:
                type: object
                required: [items]
                properties:
                  items:       { type: array, items: { $ref: "#/components/schemas/PlanSummary" } }
                  next_cursor: { type: string, nullable: true }

  /plans/{id}:
    get:
      summary: Get one plan
      parameters:
        - { name: id, in: path, required: true, schema: { type: string, format: uuid } }
      responses:
        "200":
          description: The plan
          content:
            application/json:
              schema: { $ref: "#/components/schemas/Plan" }
        "404": { $ref: "#/components/responses/Error" }

components:
  responses:
    Error:
      description: Error
      content:
        application/json:
          schema: { $ref: "#/components/schemas/Error" }

  schemas:
    Error:
      type: object
      required: [code, message]
      properties:
        code:    { type: string, example: not_found }
        message: { type: string }

    PlanSummary:
      type: object
      required: [id, title, origin, updated_at]
      properties:
        id:         { type: string, format: uuid }
        title:      { type: string }
        origin:     { type: string }
        start_date: { type: string, format: date, nullable: true }
        end_date:   { type: string, format: date, nullable: true }
        updated_at: { type: string, format: date-time }

    Plan:
      type: object
      required: [id, schema_version, title, travelers, origin, language, days]
      properties:
        id:             { type: string, format: uuid }
        schema_version: { type: integer }
        title:          { type: string, maxLength: 200 }
        travelers:      { type: integer, minimum: 1 }
        origin:         { type: string, description: "ISO country code, e.g. TW" }
        language:       { type: string, description: "BCP 47 tag, e.g. zh-TW" }
        start_date:     { type: string, format: date, nullable: true }
        end_date:       { type: string, format: date, nullable: true }
        summary:        { $ref: "#/components/schemas/Summary" }
        days:
          type: array
          maxItems: 30
          items: { $ref: "#/components/schemas/Day" }
        created_at:     { type: string, format: date-time }
        updated_at:     { type: string, format: date-time }

    Summary:
      type: object
      properties:
        cost_estimate: { type: object, properties: { amount: { type: number }, currency: { type: string } } }
        travel_time:   { type: string, example: "PT6H30M" }
        notes:         { type: array, items: { type: string } }

    Day:
      type: object
      required: [index, stops]
      properties:
        index: { type: integer, minimum: 1 }
        title: { type: string }
        stops:
          type: array
          maxItems: 40
          items: { $ref: "#/components/schemas/Stop" }

    Stop:
      type: object
      required: [name, type, lat, lng]
      properties:
        name:  { type: string, maxLength: 200 }
        type:  { type: string, enum: [transport, food, sightseeing, lodging, other] }
        lat:   { type: number, minimum: -90,  maximum: 90 }
        lng:   { type: number, minimum: -180, maximum: 180 }
        notes: { type: string, maxLength: 2000 }
```

## 5. Database Schema

You have not reviewed this section yet. The `skills` table is gone, since prompts and skills are files.

```sql
CREATE EXTENSION IF NOT EXISTS pgcrypto;   -- gen_random_uuid()

CREATE TABLE plans (
  id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  schema_version  INT  NOT NULL,
  title           TEXT NOT NULL,             -- copied out of data for listing
  origin          TEXT NOT NULL,
  start_date      DATE,
  end_date        DATE,
  data            JSONB NOT NULL,            -- full validated plan document
  created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at      TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX plans_updated_idx ON plans (updated_at DESC);

CREATE TABLE destinations (
  id        UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  name      TEXT NOT NULL,
  country   TEXT NOT NULL,                   -- ISO code
  lat       DOUBLE PRECISION NOT NULL,
  lng       DOUBLE PRECISION NOT NULL,
  tags      TEXT[] NOT NULL DEFAULT '{}',    -- interests: food, temples, hiking...
  details   JSONB NOT NULL DEFAULT '{}'      -- logistics, costs, seasonality, neighborhoods
);
CREATE INDEX destinations_country_idx ON destinations (country);
CREATE INDEX destinations_tags_idx ON destinations USING GIN (tags);

CREATE TABLE origin_defaults (               -- per-origin defaults for search
  origin             TEXT PRIMARY KEY,       -- US, JP, EU, TW
  default_language   TEXT NOT NULL,
  typical_length     INT,                    -- days
  top_destinations   TEXT[] NOT NULL DEFAULT '{}',
  notes              JSONB NOT NULL DEFAULT '{}'
);
```

**Notes**
- `plans.data` holds the full document. `title`, `origin` and the dates are copied into columns so the plan list never parses JSON.

## 6. Request and Data Flow

### 6.1 Plan creation (write path)

```mermaid
sequenceDiagram
    participant U as User
    participant A as ChatGPT / Claude
    participant M as mcp
    participant C as core
    participant T as travel-data
    participant R as Redis
    participant D as PostgreSQL

    U->>A: Plan a trip
    A->>M: get_system_prompt()
    M->>C: load system prompt
    C-->>A: content of prompts/system.md (from memory)
    A->>M: get_skill(discovery)
    M->>C: load skill
    C-->>A: content of prompts/skills/discovery.md
    A-->>U: Clarifying questions
    U->>A: Answers
    A->>M: search_destinations(origin, interests, ...)
    M->>T: search
    T->>R: search:{hash}
    alt cache miss
        T->>D: destinations, origin_defaults
        T->>R: store
    end
    T-->>A: results
    A->>M: get_destination_details / get_route
    M->>T: details, routing
    T-->>A: structured data
    A->>M: get_skill(review)
    M->>C: load skill
    C-->>A: content of prompts/skills/review.md
    A->>M: save_plan(plan)
    M->>C: validate plan
    alt invalid
        C-->>A: field-level errors
    else valid
        C->>D: INSERT plans (data JSONB)
        D-->>C: plan_id
        C-->>A: plan_id + local URL
    end
    A-->>U: Summary and link
```

### 6.2 Viewing (read path)

```mermaid
sequenceDiagram
    participant U as User
    participant W as web
    participant P as api
    participant C as core
    participant R as Redis
    participant D as PostgreSQL

    U->>W: Open plan link (/plans/{id})
    W->>P: GET /plans/{id}
    P->>C: load plan
    C->>R: plan:{id}
    alt cache miss
        C->>D: SELECT plans WHERE id
        D-->>C: row
        C->>R: store
    end
    C-->>P: plan
    P-->>W: Plan JSON
    W-->>U: Map, timeline, summary cards
```

The plan list calls `GET /plans`, which reads from PostgreSQL ordered by `updated_at`.

### 6.3 Data ownership

| Data | Written by | Read by |
|---|---|---|
| `plans` | mcp (`save_plan`, `update_plan`) | mcp, api |
| `prompts/` files (system prompt, skills) | you, in the repo | mcp, through core |
| `destinations`, `origin_defaults` | data import job | travel-data |
| Redis keys | core and travel-data (cache fill and invalidation) | core, travel-data |

The only writes while a user is planning are `save_plan` and `update_plan`.

## Open points

1. **"shell" in your diagram:** it has no tool here. Tell me what it should do, or I'll drop it.
2. **How the assistant connects:** a hosted ChatGPT or Claude cannot reach `localhost`. Local use works with Claude Desktop or Claude Code over stdio or a localhost HTTP address. Is that the target?
3. **Travel data sources:** is `travel-data` a curated dataset in `destinations`, an external routing API, or both?
4. **Map provider:** MapLibre (free, needs a tile source) or Mapbox GL (paid, simpler tiles).
5. **Frontend picks:** React Router or TanStack Router, and Biome or ESLint plus Prettier.
6. **System prompt:** tell me any rules to add, remove or reword, and whether the agent should reply in the traveler's language setting or the language the user writes in.
7. **Port:** `8080` is a placeholder.
