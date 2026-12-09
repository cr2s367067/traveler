# Traveler PRD

## Architecture

```
           ( ^ ‿ ^ )
              User ─────────────────────────────────┐
                │                                   │
                │ rq (request)                      │ open web site
                ▼                                   │
        ┌──────────────────────┐                    │
        │ User's ChatGPT/Claude│  (outside server)  │
        └──────────────────────┘                    │
                │                                   │
                │ MCP (plugin)                      │
                ▼                                   │
  ╔═════════════════════ SERVER ════════════════════╪═══╗
  ║                                                 │   ║
  ║  ┌─────────────────┐                            │   ║
  ║  │  MCP server     │                            │   ║
  ║  │                 │                            │   ║
  ║  │  ├─ skills      │      ┌─────────────────┐   │   ║
  ║  │  ├─ prompt      │      │  site (HTML)    │◄──┘   ║
  ║  │  ├─ plan        │      └────────┬────────┘       ║
  ║  │  └─ shell       │               │                ║
  ║  └────────┬────────┘               │                ║
  ║           │ R/W                    │ read           ║
  ║           ▼                        ▼                ║
  ║  ┌───────────────────────────────────────────────┐  ║
  ║  │                DB / storage                   │  ║
  ║  └───────────────────────────────────────────────┘  ║
  ╚═════════════════════════════════════════════════════╝
```

## 1. Service Goal

- Help users decide **where to go** and see the plan **visualized**.
- Users add Traveler as a **plugin** in the ChatGPT or Claude they already have. The plugin connects to one MCP server, so users bring their own LLM credits. **The user's own GPT or Claude does all the planning and reasoning.**
- Make every plan structured, shareable and editable.
- Personalize defaults by the user's origin (US, Japan, EU, Taiwan).
- Keep infrastructure simple: one server hosts MCP, the site and the DB.

## 2. Service Process and Steps

| # | Step | What happens | What the user receives |
|---|---|---|---|
| 1 | Connect | The assistant connects to the Traveler MCP server through the plugin, and the user signs in with OAuth. | A one-time sign-in prompt |
| 2 | Request | The user asks their assistant to plan a trip (rq). | n/a |
| 3 | Load skills | The assistant fetches a skill (discovery, deep-dive, itinerary, review) from the MCP server. | Clarifying questions: length, interests, budget, origin |
| 4 | Research | The assistant calls tools to search destinations and get details. The MCP server reads from the DB. | Destination suggestions and a draft itinerary in chat |
| 5 | Review | The assistant runs the plan-review skill to catch gaps and over-packed days. | A refined plan |
| 6 | Save | The assistant calls `save_plan`. The server validates the plan and writes it to the DB. | Plan summary and a share link |
| 7 | Open | The user opens the link, which loads the plan from the DB into the site. | The visualized plan (see Section 3) |

**Data notes**
- The MCP server exposes skills, prompt, plan and shell.
- A plan is a structured document: title, travelers, origin and language, dates, and days with stops (name, type, coordinates, notes), plus owner and visibility.
- Invalid plans return clear errors so the assistant can fix and resubmit.

## 3. View Process

The user enters the site from the link the assistant returns, or by opening the web site directly.

| View | Shows |
|---|---|
| **Plan viewer** | Interactive map with numbered stops and routes |
| **Day-by-day timeline** | Each day's stops in order, with type and notes |
| **Summary cards** | Cost estimate, travel time, key notes (filled in by the user's assistant when it saves the plan) |
| **Share page** | Public or unlisted link for one plan |
| **Printable view** | Clean print layout of the plan |
| **My plans** | List of saved plans tied to the user's account |
