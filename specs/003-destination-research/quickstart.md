# Quickstart: Destination Research

1. `make up` — the `import` service loads `data/travel.json`, then `server` starts.
2. `scripts/smoke-http.sh` — includes search (origin TW), details of the first result, a 2-stop walk route.
3. `make import` — re-run the import locally; row counts are unchanged.
4. In Claude Code: "Where should I go for 5 days from Taiwan? I like food." The assistant calls `search_destinations`, then `get_destination_details`.
