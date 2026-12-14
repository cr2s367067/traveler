# Feature Specification: Destination Research

**Feature Branch**: `003-destination-research`

**Created**: 2026-12-14

**Status**: Draft

**Input**: User description: "destination-research: Users want help deciding where to go, with real facts rather than invented ones. This feature gives the assistant tools to find destinations that fit the traveler, get details about them and work out travel between stops, with defaults personalised by the traveler's origin." (full text in `.agents/pm-agent/state/feature-plan.md`, feature 3)

## Clarifications

### Session 2026-12-14

Auto-resolved by pm-agent, because the user asked for 002–005 to run without stopping. Each is open for review.

- Q: Where does travel data come from? → A: A curated dataset shipped with Traveler and loaded by the import job. Routes are worked out from stop coordinates. No external data or routing services (user's answer, 2026-12-14).
- Q: How are route times worked out without a routing service? → A: From the straight-line distance between stops, a detour factor and an average speed for the travel mode. Every answer is marked as an estimate and says how it was made.
- Q: Which origins have defaults? → A: United States, Japan, Taiwan and the European Union (any EU member country code uses the EU defaults). Other origins get no defaults, and the answer says so.
- Q: How many search results? → A: Up to 10, best match first.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Assistant finds destinations that fit the traveler (Priority: P1)

During discovery the assistant searches for destinations with the traveler's origin and whatever preferences are known (interests, trip length, budget). Missing preferences are filled from defaults for the traveler's origin, and the answer says which values came from defaults.

**Why this priority**: choosing where to go is the first planning decision, and the main reason for real data.

**Independent Test**: search with origin TW and interests food; check results match food, fit the default trip length and budget for Taiwan, and the answer lists which values were defaulted.

**Acceptance Scenarios**:

1. **Given** origin TW and interests "food", **When** the assistant searches, **Then** every result includes food, results are ordered best match first, and trip length, budget and language are reported as Taiwan defaults.
2. **Given** origin FR (an EU member), **When** the assistant searches with no preferences, **Then** the EU defaults are used.
3. **Given** an origin with no defaults (for example BR), **When** the assistant searches, **Then** results are still returned for the given preferences and the answer says there are no defaults for that origin.
4. **Given** preferences nothing matches, **When** the assistant searches, **Then** the answer has no results and says plainly that Traveler has no matching destination.

---

### User Story 2 - Assistant reads destination details (Priority: P1)

Once a destination is chosen, the assistant loads its details: how to get there and around, daily costs by budget level, best months and seasonal notes, and neighbourhoods.

**Why this priority**: the deep-dive and itinerary steps need facts, and constitution VI forbids inventing them.

**Independent Test**: load the details of a destination from a search result and check every detail section is present; load an unknown id and get a clear "not found".

**Acceptance Scenarios**:

1. **Given** a destination id from search, **When** the assistant asks for details, **Then** it receives logistics, daily costs with currency, best months, seasonal notes and neighbourhoods, plus where the data came from.
2. **Given** an unknown id, **When** the assistant asks for details, **Then** the answer says Traveler has no destination with that id.

---

### User Story 3 - Assistant estimates travel between stops (Priority: P2)

While building the itinerary the assistant asks for travel distance and time between consecutive stops for a travel mode (walk, transit, drive, flight).

**Why this priority**: realistic days need travel times, but an estimate is enough to spot over-packed days.

**Independent Test**: ask for a walking route between two stops 1 km apart and check the distance, a time of about 15 minutes, totals, and the estimate notice.

**Acceptance Scenarios**:

1. **Given** 2 or more stops with coordinates and a mode, **When** the assistant asks for a route, **Then** it receives distance and time for each leg and in total, marked as an estimate with how it was made.
2. **Given** a walking leg longer than 10 km, **When** the route is worked out, **Then** the answer warns that the leg is long for walking.
3. **Given** fewer than 2 stops, an unknown mode or invalid coordinates, **When** the assistant asks, **Then** it receives field-level errors.

---

### User Story 4 - Travel data is loaded by an import job (Priority: P2)

The person running Traveler loads or refreshes the destination and origin-default data with one command. Running it again gives the same data, and searches never show results from before the refresh.

**Why this priority**: the tools are only as good as the data behind them; constitution says only the import job writes travel data.

**Independent Test**: run the import twice on an empty database; check the counts match the dataset both times, and that a search cached before the second run is not served after it.

**Acceptance Scenarios**:

1. **Given** an empty database, **When** the import runs, **Then** every destination and origin default in the dataset is stored.
2. **Given** imported data, **When** the import runs again, **Then** the stored data is the same (no duplicates), and destinations removed from the dataset are removed.
3. **Given** a cached search, **When** the import runs, **Then** the next identical search reads the new data.
4. **Given** a dataset with an invalid entry, **When** the import runs, **Then** nothing is changed and the error names the entry and field.

---

### Edge Cases

- Interests given in mixed case or with spaces are matched case-insensitively.
- Unknown interest words are reported back, not silently dropped.
- Trip length or budget out of range (days < 1 or > 30; budget not budget/mid/high) gives field-level errors.
- Origin not a 2-letter code gives a field-level error.
- The fast-read store is down: searches still work, only slower.
- A route with 2 identical stops gives a 0 distance leg.
- A route with more than 25 stops is rejected.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: System MUST provide a `search_destinations` tool taking origin (required) and optional interests, trip length in days and budget level, and returning up to 10 matching destinations, best match first.
- **FR-002**: For missing preferences, System MUST use the defaults for the traveler's origin (United States, Japan, Taiwan, European Union) and MUST say which values came from defaults; for an origin with no defaults it MUST say so.
- **FR-003**: Search results MUST include, for each destination: id, name, country, matching interests, budget level, typical trip length and an approximate daily cost with currency.
- **FR-004**: System MUST provide a `get_destination_details` tool returning logistics, daily costs per budget level with currency, best months, seasonal notes, neighbourhoods and the data source, or a clear "not found".
- **FR-005**: System MUST provide a `get_route` tool taking 2–25 stops (name optional, latitude, longitude) and a mode (walk, transit, drive, flight), returning distance and time per leg and in total.
- **FR-006**: Every route answer MUST be marked as an estimate and state how it was worked out; walking legs over 10 km MUST carry a warning.
- **FR-007**: When Traveler has no data for a request, the tools MUST say so plainly and MUST NOT invent values.
- **FR-008**: Invalid tool input MUST return field-level errors.
- **FR-009**: Destination and origin-default data MUST be written only by the import job, which loads a curated dataset, is safe to run repeatedly, and changes nothing if any entry is invalid.
- **FR-010**: Identical repeated searches MUST be answered from a fast-read store, which MUST be cleared by every import, and searches MUST keep working when that store is unavailable.

### Key Entities

- **Destination**: a place to visit: id, name, country, coordinates, interests it suits, budget level, typical trip length range, daily costs, logistics, best months, seasonal notes, neighbourhoods, source.
- **Origin Default**: per origin (US, JP, TW, EU): language, typical trip length, budget level, currency, likely destinations.
- **Route Leg**: from stop, to stop, distance, estimated time.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: A search with only an origin returns at least 3 results for each of the 4 default origins.
- **SC-002**: A repeated identical search is answered in under 50 ms.
- **SC-003**: Route estimates for a known pair of points are within 5% of the great-circle distance times the stated detour factor.
- **SC-004**: 100% of tool answers about missing data say so rather than returning invented values (checked by tests for unknown id, no matches, no defaults).
- **SC-005**: Running the import twice leaves the same row counts as running it once.

## Assumptions

- The curated dataset covers about 25 destinations across Asia, Europe and the Americas; costs are approximate daily amounts in US dollars and are labelled as approximate.
- Budget levels are budget, mid and high.
- Interests use a fixed list: food, culture, history, nature, outdoors, beach, nightlife, shopping, art.
- The search cache keeps results for 10 minutes.
- Average speeds: walk 4.5 km/h, transit 30 km/h, drive 50 km/h, flight 700 km/h plus 2 hours for airport time; detour factors: walk and drive 1.3, transit 1.4, flight 1.0.
