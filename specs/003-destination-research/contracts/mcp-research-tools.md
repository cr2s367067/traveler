# Contract: MCP Research Tools

Error bodies (tool result `isError: true`, JSON text): `{"error":"invalid_input","message":"...","errors":[{"path","message"}]}`, `{"error":"not_found","message":"No destination with id \"x\"."}`.

## search_destinations
Description: "Finds destinations from Traveler's data that fit the traveler. Pass the origin country code and any known interests, days and budget; missing values use the origin's defaults. Use only the returned facts."
Input: `{origin: "TW", interests?: ["food"], days?: 1..30, budget?: "budget"|"mid"|"high"}`
Result: `{applied: {origin, defaults_for: "TW"|"EU"|null, interests, days, budget, language, from_defaults: ["days","budget","language"]}, results: [{id, name, country, interests, matching, budget, days: {min,max}, daily_cost: {amount, currency}, likely_for_origin}], note?: "..."}`. `note` is set when there are no defaults for the origin, when unknown interests were given, or when nothing matched.

## get_destination_details
Description: "Returns Traveler's facts about one destination: logistics, daily costs, best months, seasonal notes, neighbourhoods. Use the id from search_destinations."
Input: `{id}` → full destination: `{id, name, country, lat, lng, interests, budget, days, summary, daily_cost, logistics, best_months, seasonal_notes, neighbourhoods, source}`.

## get_route
Description: "Estimates distance and travel time between consecutive stops from their coordinates. Results are estimates, not timetables; say so to the user."
Input: `{stops: [{name?, lat, lng}] (2–25), mode: "walk"|"transit"|"drive"|"flight"}`
Result: `{mode, estimate: true, method: "...", legs: [{from, to, distance_km, minutes, duration}], total: {distance_km, minutes, duration}, warnings: [...]}`. `distance_km` rounded to 0.1, `minutes` rounded up, `duration` ISO 8601 (`PT1H5M`).
