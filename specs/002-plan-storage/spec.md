# Feature Specification: Plan Storage

**Feature Branch**: `002-plan-storage`

**Created**: 2026-12-14

**Status**: Draft

**Input**: User description: "plan-storage: Users want every trip plan their assistant produces to be structured, saved and editable later. This feature lets the assistant save, load, revise and list plans through MCP tools, with validation that tells the assistant exactly what to fix." (full text in `.agents/pm-agent/state/feature-plan.md`, feature 2)

## Clarifications

### Session 2026-12-14

Auto-resolved by pm-agent with the recommended option, because the user asked for 002–005 to run without stopping. Each is open for review.

- Q: Who owns a plan, and can plans be shared? → A: Personal, local use only: no owners, accounts or share links (user's answer, 2026-12-14).
- Q: What does `update_plan` accept: a whole new plan or only changes? → A: Only changes, using JSON Merge Patch rules. The merged result is validated as a whole.
- Q: Does `list_plans` page? → A: Yes. Optional page size (default 20, max 100) and a cursor for the next page, the same as the later REST list.
- Q: Are validation errors returned one at a time or all together? → A: All together, each with a field path, so the assistant can fix everything in one resubmit.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Assistant saves a valid plan and gets a link (Priority: P1)

After planning with the traveler, the assistant saves the finished plan. Traveler stores it and answers with the plan's id and a link to view it on the local site. The assistant gives the traveler a short summary and the link.

**Why this priority**: saving is the point of the whole planning session. Without it nothing can be viewed, revised or printed later.

**Independent Test**: call `save_plan` with a complete valid plan, then check the answer has a new id and a link containing that id, and that the plan can be read back unchanged.

**Acceptance Scenarios**:

1. **Given** a valid plan, **When** the assistant saves it, **Then** it receives a new plan id and a link to that plan on the local site.
2. **Given** a saved plan, **When** it is read back by id, **Then** every field matches what was saved, plus the id and the created and updated times.
3. **Given** two saves of the same content, **When** both succeed, **Then** they are two separate plans with different ids.

---

### User Story 2 - Assistant fixes an invalid plan from field-level errors (Priority: P1)

The assistant sends a plan with mistakes: a stop with no coordinates, a latitude of 120, a title that is too long. Traveler rejects it and lists every problem with the exact field and what is wrong, so the assistant can fix only those fields and save again.

**Why this priority**: the assistant will make mistakes. Clear errors are what lets it recover on its own instead of giving up or saving bad data.

**Independent Test**: save a plan with several known mistakes and check that nothing is stored and each mistake is reported with its field path and reason.

**Acceptance Scenarios**:

1. **Given** a plan with 3 mistakes in different fields, **When** the assistant saves it, **Then** nothing is stored and all 3 are reported in one answer, each with the field path (for example `days[2].stops[0].lat`) and the rule broken.
2. **Given** that answer, **When** the assistant fixes exactly those fields and saves again, **Then** the save succeeds.
3. **Given** a plan whose shape is wrong (not an object, wrong types), **When** it is saved, **Then** the error names where the shape is wrong instead of a generic failure.

---

### User Story 3 - Assistant loads and revises a saved plan (Priority: P2)

Later the traveler asks for a change: swap a museum for a hike on day 2. The assistant loads the plan by id, sends only the changes, and Traveler validates the revised plan, stores it, and returns the same id and link. Anyone reading the plan afterwards sees the new version, never the old one.

**Why this priority**: revising is the second most common action, but it depends on save existing.

**Independent Test**: save a plan, read it (so it is in the fast-read store), update one field, then read again and check the new value is returned and the updated time moved forward.

**Acceptance Scenarios**:

1. **Given** a saved plan, **When** the assistant loads it by id, **Then** it gets the full plan.
2. **Given** a saved plan, **When** the assistant sends a change to its title, **Then** only the title changes, the id stays the same, and the updated time moves forward.
3. **Given** a plan that was just read, **When** it is updated and read again, **Then** the new version is returned.
4. **Given** a change that would make the plan invalid, **When** it is sent, **Then** the plan is not changed and field-level errors are returned.
5. **Given** an id that does not exist, **When** it is loaded or updated, **Then** the answer clearly says the plan was not found.

---

### User Story 4 - Assistant lists saved plans (Priority: P3)

The traveler asks "what trips have I planned?". The assistant lists saved plans, newest first, with title, origin, dates and last update, and can page through older ones.

**Why this priority**: useful for picking a plan to revise, but saving and revising work without it.

**Independent Test**: save 3 plans, update the oldest, then list and check the order is by last update, newest first.

**Acceptance Scenarios**:

1. **Given** 3 saved plans, **When** the assistant lists plans, **Then** it gets 3 entries, newest update first, each with id, title, origin, dates and updated time.
2. **Given** more plans than one page holds, **When** the assistant lists with a page size, **Then** it gets that many plus a way to ask for the next page, and following pages never repeat or skip a plan.
3. **Given** no saved plans, **When** the assistant lists plans, **Then** it gets an empty list, not an error.

### Edge Cases

- The fast-read store is down or empty: saves, loads, updates and lists still work from the main store.
- A plan with 30 days of 40 stops each (the maximum) saves and loads; 31 days or 41 stops in a day is rejected.
- End date before start date is rejected with an error on `end_date`.
- Day numbers repeat (two days with index 2) is rejected.
- An empty `days` list is allowed (a plan can be saved early and filled in later).
- Text in any language, including emoji, is stored and returned exactly.
- An update that sends an unknown field, or tries to change the id or timestamps, is rejected.
- A plan id that is not a valid id format gets the same "not found" answer as an unknown id.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: System MUST provide a `save_plan` tool that validates a plan and, if valid, stores it and returns the new plan id and a link to the plan on the local site.
- **FR-002**: System MUST validate plans with these rules: title required, 1–200 characters; travelers at least 1; origin a 2-letter country code; language a valid language tag (for example `zh-TW`); start and end dates optional, end not before start; summary optional with cost amount ≥ 0 and a 3-letter currency code, travel time as an ISO 8601 duration, notes as a list of text; at most 30 days, day index ≥ 1 and unique; at most 40 stops per day; stop name required, 1–200 characters; stop type one of transport, food, sightseeing, lodging, other; latitude −90 to 90; longitude −180 to 180; stop notes at most 2000 characters; no unknown fields.
- **FR-003**: When a plan is invalid, System MUST store nothing and MUST return every problem found in one answer, each with the field path and a plain-language reason.
- **FR-004**: System MUST provide a `get_plan` tool that returns the full stored plan by id, or a clear "not found" answer.
- **FR-005**: System MUST provide an `update_plan` tool that applies a set of changes to a stored plan, validates the whole result with the same rules as FR-002, and stores it only if valid. The id and created time never change; the updated time moves forward.
- **FR-006**: System MUST provide a `list_plans` tool that returns plan summaries (id, title, origin, start and end dates, updated time) ordered by last update, newest first, with an optional page size (default 20, at most 100) and a way to get the next page.
- **FR-007**: The same plan rules MUST be the single source used by every way of reading or writing plans, including the read-only website feature that comes later.
- **FR-008**: Plans MUST be changed only through `save_plan` and `update_plan`.
- **FR-009**: System MUST keep recently read plans in a fast-read store, MUST remove a plan from it whenever the plan is updated, and MUST keep working from the main store when the fast-read store is empty or unavailable.
- **FR-010**: Each stored plan MUST record which version of the plan format it was saved with.
- **FR-011**: The link returned by `save_plan` and `update_plan` MUST be built from a configurable base address of the local site plus the plan id.
- **FR-012**: The `save_plan` tool description MUST tell the assistant to read the errors, fix the named fields and resubmit when validation fails.

### Key Entities

- **Plan**: one trip. Id, format version, title, number of travelers, origin country, language, optional start and end dates, optional summary, list of days, created and updated times.
- **Summary**: cost estimate (amount and currency), total travel time, notes.
- **Day**: a day number, optional title, and an ordered list of stops.
- **Stop**: name, type, latitude, longitude, optional notes.
- **Plan summary**: the short form used in lists: id, title, origin, dates, updated time.
- **Validation error**: a field path and a reason.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: 100% of valid plans saved can be read back with identical content.
- **SC-002**: 100% of invalid plans in the test set are rejected with every mistake reported, each naming the field path; none are stored.
- **SC-003**: An assistant that resubmits after fixing only the reported fields succeeds on the next try in 100% of the test cases.
- **SC-004**: Reading a plan that was read in the last few minutes returns in under 50 ms on a developer laptop.
- **SC-005**: 100% of reads after an update return the updated version.
- **SC-006**: With the fast-read store stopped, all four plan tools still succeed.

## Assumptions

- Local, personal use only (user decision 2026-12-14): no accounts, owners, visibility or share links. Every saved plan belongs to the one local user.
- `update_plan` changes follow JSON Merge Patch rules: fields sent replace the stored ones, a `null` clears an optional field, and a list (such as `days`) is replaced as a whole.
- The local site base address defaults to `http://127.0.0.1:5173`, the website's dev address planned for feature 4, and can be changed in configuration.
- Plans are kept until removed by hand; deleting plans is not part of this feature.
- The fast-read store keeps a plan for 10 minutes after it is read.
- Builds on feature 001: the same MCP server, configuration and local stack.
