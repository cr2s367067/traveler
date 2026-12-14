# Feature Specification: Plan Viewer Site

**Feature Branch**: `004-plan-viewer-site`

**Created**: 2026-12-14

**Status**: Draft

**Input**: User description: "plan-viewer-site: After saving, the user opens the link their assistant returned (or opens the site directly) and sees the plan visualised. This feature delivers the read-only website and the read-only API behind it." (full text in `.agents/pm-agent/state/feature-plan.md`, feature 4)

## Clarifications

### Session 2026-12-14

Auto-resolved by pm-agent, because the user asked for 002–005 to run without stopping. Each is open for review.

- Q: Which map? → A: An open-source web map with free map tiles that need no account or key (user's answer, 2026-12-14).
- Q: How do the site and the read-only API reach the user? → A: Both from one local address (the plan link base, default `http://127.0.0.1:5173`); the site's pages at `/` and `/plans/<id>`, the API under `/api`.
- Q: How are "routes between stops" drawn without a routing service? → A: As straight lines joining the stops of each day in order, consistent with feature 003's coordinate-based estimates.
- Q: How does "My plans" page? → A: 20 plans at a time with a "Load more" button, using the API's cursor.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Traveler opens a plan link and sees the plan (Priority: P1)

The traveler opens the link the assistant gave them. The page shows the plan's title and key facts, summary cards (cost estimate, travel time, notes), a map with numbered stops joined day by day, and a day-by-day timeline.

**Why this priority**: seeing the plan is the point of the site.

**Independent Test**: save a 2-day plan, open its link, and check the title, the 3 summary cards, one numbered marker per stop and the timeline with every stop in order.

**Acceptance Scenarios**:

1. **Given** a saved plan, **When** its link is opened, **Then** the title, dates, travelers and origin are shown.
2. **Given** a plan with a summary, **When** it is shown, **Then** cards show the cost estimate with currency, the travel time in hours and minutes, and the notes.
3. **Given** a plan with days and stops, **When** it is shown, **Then** each day lists its stops in order with number, name, type and notes, and the map shows a numbered marker per stop with each day's stops joined by a line.
4. **Given** the day selector, **When** the traveler picks one day, **Then** the map and timeline show only that day.

---

### User Story 2 - Unknown or missing data is handled clearly (Priority: P1)

**Why this priority**: links can be mistyped, and plans can be saved without dates or a summary.

**Independent Test**: open `/plans/<random id>` and see a "not found" message with a link to My plans; open a plan with no summary and no days and see the page without errors.

**Acceptance Scenarios**:

1. **Given** an unknown or malformed plan id, **When** the link is opened, **Then** a clear "Plan not found" state is shown with a link to My plans.
2. **Given** a plan without summary or days, **When** it is shown, **Then** the missing parts are left out or marked "not given", and nothing breaks.
3. **Given** the API cannot be reached, **When** a page loads, **Then** an error message with a retry option is shown.

---

### User Story 3 - Traveler browses My plans (Priority: P2)

**Independent Test**: save 25 plans; open `/`; see 20 newest first; "Load more" shows the other 5 and then disappears.

**Acceptance Scenarios**:

1. **Given** saved plans, **When** My plans opens, **Then** they are listed newest update first, each with title, origin, dates and last update, linking to its viewer.
2. **Given** more than 20 plans, **When** "Load more" is pressed, **Then** the next plans are appended with no gaps or repeats.
3. **Given** no plans, **When** My plans opens, **Then** an empty state explains how to create one.

---

### User Story 4 - Read-only API for the site (Priority: P1)

The site reads plans only through a local read-only API: health, a paged plan list and one plan by id, described by a machine-readable document generated from the same plan schema.

**Independent Test**: call the health, list and plan endpoints, check answers and status codes, and check that write methods are refused.

**Acceptance Scenarios**:

1. **Given** the stack is up, **When** health is requested, **Then** it answers OK when the database is reachable.
2. **Given** saved plans, **When** the list is requested with a limit and cursor, **Then** pages come newest first, the same as `list_plans`.
3. **Given** an unknown id, **When** a plan is requested, **Then** the answer is "not found" (404) with a message.
4. **Given** any write request (POST, PUT, PATCH, DELETE), **When** it is sent, **Then** it is refused (405).
5. **Given** the API description, **When** it is requested, **Then** its plan schema equals the schema used by `save_plan`.

### Edge Cases

- A plan with 30 days × 40 stops still renders (map fits all stops).
- A day with one stop shows a marker and no line.
- Two stops at the same coordinates both stay visible in the timeline.
- Long titles and notes wrap without breaking the layout at 390 px width.
- A plan updated after the page was opened shows the new version on reload (no stale cache).

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The site MUST show a plan at `/plans/<id>` with header facts, summary cards (cost, travel time, notes), a map and a day-by-day timeline.
- **FR-002**: The map MUST show one numbered marker per stop, join each day's stops in order with a line, use a distinct colour per day, and fit all shown stops in view.
- **FR-003**: A day selector MUST filter the map and timeline to one day or all days.
- **FR-004**: The site MUST show clear not-found, loading, error-with-retry and empty states.
- **FR-005**: My plans at `/` MUST list plans newest update first, 20 at a time, with "Load more".
- **FR-006**: The API MUST offer health, a paged plan list (limit 1–100, default 20, cursor) and a plan by id (404 when unknown), and MUST refuse every write.
- **FR-007**: The API description MUST be generated from the shared plan schema (constitution III).
- **FR-008**: The site MUST read data only through the API; the API MUST read plans through the same cached path as the MCP tools, so an updated plan is never shown stale.
- **FR-009**: The site MUST be usable at 390 px width and meet WCAG AA contrast; stop numbers MUST appear alongside colour so colour is not the only cue.
- **FR-010**: The site and API MUST be served only on the local machine.

### Key Entities

- **Plan, Day, Stop, Summary**: as feature 002 (read only here).
- **Plan page**: a list of plan summaries and the cursor for the next page.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: A saved plan link opens to a fully drawn plan view in under 2 seconds locally.
- **SC-002**: 100% of stops of a plan appear both on the map and in the timeline.
- **SC-003**: Paging through My plans shows every plan exactly once.
- **SC-004**: 0 write requests are accepted by the API (checked for every write method).
- **SC-005**: The plan schema in the API description is identical to the one `save_plan` advertises.

## Assumptions

- Map tiles come from a free public tile service; with no internet the map area shows a message and the timeline still works.
- Travel time is shown from the plan's ISO 8601 duration as "6 h 30 min".
- The site is in English; plan content is shown as saved.
