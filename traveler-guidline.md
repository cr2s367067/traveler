# Traveler — Project Guideline

## 1. Introduction

### 1.1 What is Traveler?

Traveler is a travel-planning service that helps users decide **where to go** and **see the plan visualized** (map, itinerary, timeline).

Instead of building our own chatbot and paying for LLM usage, Traveler plugs into the AI assistants people already use (ChatGPT, Claude) through an **MCP (Model Context Protocol) server**. The user's AI assistant does the reasoning using the user's own credits. Traveler supplies the travel tools and data, stores the resulting plan, and presents it in a clear, visual way.

### 1.2 Problem

- Trip planning is scattered across search engines, forums, maps, booking sites, and chat assistants.
- AI assistants can suggest destinations, but the output is plain text: hard to compare, hard to share, hard to visualize.
- Generic assistants lack structured, up-to-date travel data (conditions, pricing, logistics).

### 1.3 Solution

A single service that:

1. Exposes **MCP tools** the user's AI assistant can call (search destinations, build/validate plans, save plans).
2. **Stores** the plan the assistant produces.
3. **Visualizes** it in a web app (interactive map, day-by-day itinerary, shareable link).

### 1.4 Goals

- Give users a better travel plan with no new subscription for AI (bring-your-own LLM credits).
- Make plans visual, shareable, and editable.
- Keep infrastructure simple: one service hosts the web app, API, and MCP server.

---

## 2. Target Customer

### 2.1 Customer Strategy

Traveler is a **general travel-planning** service. It helps users decide where to go and visualizes the plan, and it personalizes every plan to **where the user is located**.

- **Origin groups (who they are):** United States, Japan, EU, and Taiwan.
- **Destination set (where they go):** a focused set of countries chosen from what each origin group actually travels to.
- **Core idea:** the same request ("plan me a trip") returns different defaults depending on the user's origin: likely destinations, trip length, transport, language, interests, and budget.

### 2.2 Primary Customer Groups (by origin)

| Group | Where they travel (evidence) | Behavior and constraints |
|---|---|---|
| **US** | Japan was the top destination for American travelers by eSIM purchase data in 2026 (up about 10.5%), followed by Italy, the UK, Spain, and France. Tokyo was the most-searched destination outside the Americas. A record of nearly 24M Americans traveled to Europe in 2025, mostly to the UK, Italy, and France. | Domestic trips still dominate overall. International travelers are drawn to cultural, multi-city trips and are language- and connectivity-conscious. |
| **Taiwan** | Japan drew 45.3% of outbound travelers in 2025, followed by China and South Korea. Tokyo was the top city, and Seoul overtook Osaka for second. For long-haul, the top cities were Los Angeles, Sydney, Melbourne, Paris, San Francisco, and London. | Average spend of about NT$55,288 per outbound trip. Heavy repeat travel to Japan and Korea; short-haul by default, long-haul growing (North America bookings up 40% in Q1 2026 per Lion Travel). |
| **EU** | Intra-European travel dominates: Spain (14%), Italy (11-12%), France (8%), Greece (6-7%). Long-haul travelers to Europe mostly want France, Italy, Germany, the UK, and Spain. | 81% intended to travel June-November 2026, but with shorter stays and budgets often under EUR 1,000 per trip. A slight majority (52%) prefer lesser-known destinations. About 40% of planners use AI tools. |
| **Japan** | South Korea is the top outbound destination (about 28% share), followed by the US (about 1.07M), Taiwan (about 761K), Thailand, and Vietnam. | A weak yen pushes travelers toward short-haul trips. Hawaii is a "dream" but converts at a low rate. Domestic travel is also a large share. |

---

## 3. Core Features

### 3.1 Core Concept

The heart of Traveler is not a chatbot of our own. It is a set of **skills and tools, delivered through our MCP server, that make the user's own AI assistant a much better travel planner**. A generic assistant tends to produce generic plans: a list of famous sights, a standard route, and little awareness of who the traveler is or what they actually want. Traveler changes that by letting the assistant load structured skills and call tools to search deeper, so the plan it builds is specific to the traveler rather than a one-size-fits-all itinerary. The user connects to a single MCP server, and everything else (the skills, the data, and the place to save the result) comes through that one connection. The assistant still does the reasoning with the user's own credits, while Traveler supplies the expertise, the data, and the way to present the result.

### 3.2 Skills Delivered Through MCP

Skills are packaged playbooks that tell the assistant *how* to plan well, step by step, instead of leaving it to improvise. Rather than asking users to install or upload anything separately, we serve the skills from our MCP server, so the assistant discovers and loads them on demand as part of the same connection. This keeps skills always up to date, lets us improve them without any action from the user, and keeps the whole experience in one place.

A discovery skill guides the assistant to ask the right questions first (trip length, interests, pace, budget, travel companions, and where the traveler is starting from) and then to narrow down where to go. A destination deep-dive skill teaches it to look beyond the headline attractions and research neighborhoods, seasonality, crowds, local food, and lesser-known stops that fit the traveler's profile. An itinerary-building skill shapes those findings into a realistic day-by-day plan with sensible routing, pacing, and transport, and a plan-review skill checks the result for gaps, impossible timings, and over-packed days before it is shown to the user. Because the skills also take the traveler's origin into account, the same request can produce different defaults for different travelers, such as language, flight logistics, and the kinds of places that suit them. Where a generic assistant might simply say "visit Kyoto," a skill-guided agent can explain which areas to stay in, how many days make sense, what to do on each, and why it suits this particular traveler.

How the skills are exposed through MCP is a design decision to finalize. MCP lets a server offer prompts, resources, and tools, but client support for each varies between assistants, so the safest approach is likely a tool the assistant can call to fetch a skill (for example by name), with prompts or resources added where the client supports them. This should be verified for the target assistants.

### 3.3 Tools and Data for Deeper Search

Skills decide how the assistant works, and the MCP tools give it the means to search deeper. The tools let the assistant find destinations that match a traveler's preferences and origin, retrieve structured details about a place (such as logistics, costs, and seasonal considerations), help assemble an itinerary with routes between stops, and finally save the finished plan. Saving a plan returns a link to its visualization, and the assistant can also retrieve and revise a saved plan later. The tool names and schemas are drafts and will be finalized during design, along with the choice of external data sources behind them.

### 3.4 Plan Storage and Visualization

When the assistant finishes, it sends the plan back to our service, where it is validated and stored with a unique ID so it belongs to the user's account. A plan is a structured document rather than free text: it includes a title, the number of travelers, the traveler's origin and preferred language, trip dates, and a list of days, each with its stops. Every stop carries a name, a type (for example transport, food, or sightseeing), map coordinates, and notes, and the plan also records its owner and visibility. This structure lets us render every plan consistently. The web app presents it as an interactive map with numbered stops and routes, a day-by-day timeline, and summary cards for cost estimates, travel time, and key notes, plus a printable view. Each plan has its own public or unlisted link so it can be shared easily, and sign-in with OAuth for the MCP connection keeps plans tied to the right user.

---

## 4. Architecture

### 4.1 Overview

Traveler is **one service** that supports the core features in Section 3: skills and tools delivered through MCP, and a place to store and visualize the resulting plan. It has five logical parts:

1. **MCP server:** the single connection point for the user's AI assistant. It serves both the **skills** and the **tools**, and handles authentication.
2. **Skill library:** versioned playbooks (discovery, destination deep-dive, itinerary building, plan review) that the assistant loads through the MCP server.
3. **Travel data layer:** the data and search logic behind the tools that let the assistant research deeper than a generic answer.
4. **Backend API and storage:** plan validation, storage, user accounts, and sharing.
5. **Web app:** renders and visualizes saved plans.

The LLM runs **outside** our service, in the user's ChatGPT or Claude account, so LLM cost is borne by the user. Our service provides the expertise (skills), the data (tools), and the presentation (web app).

### 4.2 Request Flow

```mermaid
sequenceDiagram
    participant U as User
    participant A as AI Assistant (ChatGPT / Claude)
    participant M as Traveler MCP Server
    participant K as Skill Library
    participant B as Backend and Travel Data
    participant W as Traveler Web App

    U->>A: Plan a trip to Japan
    A->>M: Fetch discovery skill
    M->>K: Load skill
    K-->>M: Playbook
    M-->>A: Skill instructions
    A-->>U: Clarifying questions (length, interests, budget, origin)
    U->>A: Answers
    A->>M: Search destinations and get details (guided by skills)
    M->>B: Query travel data
    B-->>M: Structured results
    M-->>A: Tool results
    A->>M: Fetch itinerary and review skills
    M-->>A: Skill instructions
    A->>M: save_plan(plan)
    M->>B: Validate and store plan
    B-->>M: plan_id and visualization URL
    M-->>A: Return URL
    A-->>U: Plan summary and link
    U->>W: Open link
    W->>B: Load plan
    B-->>W: Plan data
    W-->>U: Visualized plan (map, timeline)
```

**In words:**

1. The user chats with their own ChatGPT or Claude and enables the Traveler MCP connector.
2. The assistant fetches a **skill** from our MCP server (for example, discovery) and follows it, asking the user the right questions first.
3. Guided by the skills, the assistant calls our **tools** to search destinations and retrieve deeper details, then builds and reviews the itinerary using the itinerary-building and plan-review skills.
4. The assistant sends the finished plan back through a `save_plan` tool.
5. Traveler validates and stores the plan, then returns a link.
6. The user opens the link and sees the visualized plan in the web app.

### 4.3 Components

| Component | Responsibility |
|---|---|
| **MCP server** | Exposes skills and tools, validates inputs, authenticates users (OAuth), returns structured results. |
| **Skill library** | Stores versioned skill content (discovery, deep-dive, itinerary, review); serves it on request; lets us improve skills without any user action. |
| **Travel data layer** | Destination search and details (logistics, costs, seasonality), routing between stops. |
| **Backend API** | Plan validation and CRUD, user accounts, sharing and visibility, rate limiting. |
| **Data store** | Database for users, plans, and skill versions; travel data store. |
| **Web app** | Plan viewer (interactive map, day-by-day timeline, summary cards), share pages, printable view, account management. |

### 4.4 Plan Validation and Storage

Plans are structured documents with a defined schema: title, travelers, origin and language, dates, and days containing stops (name, type, coordinates, notes), plus owner and visibility. The backend validates every plan the assistant submits against this schema before storing it, and returns clear errors the assistant can use to fix and resubmit. A strict schema means any assistant produces data we can render reliably in the viewer.

### 4.5 Tech Stack

| Layer | Choice |
|---|---|
| Frontend | TypeScript + Bun |
| Backend | Rust |
| REST API | OpenAPI |
| Map | Mapbox GL or MapLibre |
| Skill storage | Versioned files or database records served through the MCP server |
| Database | PostgreSQL (plans stored as JSONB plus relational users) |
