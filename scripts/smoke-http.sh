#!/usr/bin/env bash
# Smoke test for the MCP server over HTTP. Usage: scripts/smoke-http.sh [skill-name]
# With a skill name, also prints that skill's current text (to check live reload).
set -euo pipefail

URL="${MCP_URL:-http://127.0.0.1:8090/mcp}"
HDR=(-H "Content-Type: application/json" -H "Accept: application/json, text/event-stream")
SESSION=""

fail() { echo "FAIL: $*" >&2; exit 1; }

# POST a JSON-RPC message; sets REPLY to the JSON result (plain JSON or SSE body).
# Not run in $(...): it must keep SESSION from the initialize response.
rpc() {
  local headers out
  headers=$(mktemp)
  out=$(curl -sS -D "$headers" "${HDR[@]}" ${SESSION:+-H "Mcp-Session-Id: $SESSION"} -d "$1" "$URL") \
    || fail "cannot reach $URL (is the stack up? run: make up)"
  if [[ -z "$SESSION" ]]; then
    SESSION=$(grep -i '^mcp-session-id:' "$headers" | tr -d '\r' | awk '{print $2}' || true)
  fi
  rm -f "$headers"
  if grep -q '^data:' <<<"$out"; then
    REPLY=$(grep '^data:' <<<"$out" | sed 's/^data: *//' | grep -v '^$' | tail -1)
  else
    REPLY="$out"
  fi
}

call() { # call <id> <tool> <args-json>
  rpc "{\"jsonrpc\":\"2.0\",\"id\":$1,\"method\":\"tools/call\",\"params\":{\"name\":\"$2\",\"arguments\":$3}}"
}

rpc '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"smoke","version":"0"}}}'; init=$REPLY
jq -e '.result.instructions | contains("Call get_system_prompt first")' <<<"$init" >/dev/null \
  || fail "instructions missing call-first sentence: $init"
rpc '{"jsonrpc":"2.0","method":"notifications/initialized"}'
echo "ok   initialize (session ${SESSION:-none})"

call 2 health_check '{}'; health=$REPLY
jq -e '.result.content[0].text | fromjson | .status == "ok" and .next_tool == "get_system_prompt"' <<<"$health" >/dev/null \
  || fail "health_check: $health"
echo "ok   health_check"

rpc '{"jsonrpc":"2.0","id":3,"method":"tools/list"}'; tools=$REPLY
jq -e '[.result.tools[].name] | sort == ["get_destination_details","get_plan","get_route","get_skill","get_system_prompt","health_check","list_plans","save_plan","search_destinations","update_plan"]' <<<"$tools" >/dev/null \
  || fail "tools/list: $tools"
echo "ok   tools/list (10 tools)"

call 4 get_system_prompt '{}'; sys=$REPLY
jq -e '(.result.isError // false) == false and (.result.content[0].text | length > 0)' <<<"$sys" >/dev/null \
  || fail "get_system_prompt: $sys"
echo "ok   get_system_prompt"

call 5 get_skill '{"name":"review"}'; review=$REPLY
jq -e '(.result.isError // false) == false and (.result.content[0].text | length > 0)' <<<"$review" >/dev/null \
  || fail "get_skill review: $review"
echo "ok   get_skill review"

call 6 get_skill '{"name":"bogus"}'; bogus=$REPLY
jq -e '.result.isError == true and .result.content[0].text == "Unknown skill \"bogus\". Valid skills: discovery, deep-dive, itinerary, review."' <<<"$bogus" >/dev/null \
  || fail "get_skill bogus: $bogus"
echo "ok   get_skill bogus -> isError"

# Plans: save -> get -> update -> list. Each run adds one "Smoke test" plan.
plan='{"title":"Smoke test","travelers":1,"origin":"TW","language":"en","days":[{"index":1,"stops":[{"name":"Taipei 101","type":"sightseeing","lat":25.034,"lng":121.565}]}]}'
call 10 save_plan "{\"plan\":$plan}"; saved=$REPLY
id=$(jq -er '.result.content[0].text | fromjson | .plan_id' <<<"$saved") || fail "save_plan: $saved"
echo "ok   save_plan ($id)"

call 11 get_plan "{\"plan_id\":\"$id\"}"
jq -e '.result.content[0].text | fromjson | .title == "Smoke test"' <<<"$REPLY" >/dev/null || fail "get_plan: $REPLY"
echo "ok   get_plan"

call 12 update_plan "{\"plan_id\":\"$id\",\"changes\":{\"title\":\"Smoke test (edited)\"}}"
call 13 get_plan "{\"plan_id\":\"$id\"}"
jq -e '.result.content[0].text | fromjson | .title == "Smoke test (edited)"' <<<"$REPLY" >/dev/null || fail "update_plan: $REPLY"
echo "ok   update_plan -> fresh get"

call 14 list_plans '{"limit":1}'
jq -e --arg id "$id" '.result.content[0].text | fromjson | .items[0].id == $id' <<<"$REPLY" >/dev/null || fail "list_plans: $REPLY"
echo "ok   list_plans (newest first)"

# Research: search -> details -> route.
call 20 search_destinations '{"origin":"TW","interests":["food"]}'
dest=$(jq -er '.result.content[0].text | fromjson | .results[0].id' <<<"$REPLY") || fail "search_destinations: $REPLY"
echo "ok   search_destinations ($dest)"
call 21 get_destination_details "{\"id\":\"$dest\"}"
jq -e '.result.content[0].text | fromjson | .neighbourhoods | length > 0' <<<"$REPLY" >/dev/null || fail "get_destination_details: $REPLY"
echo "ok   get_destination_details"
call 22 get_route '{"mode":"walk","stops":[{"lat":25.0,"lng":121.5},{"lat":25.009,"lng":121.5}]}'
jq -e '.result.content[0].text | fromjson | .estimate == true and .total.minutes == 18' <<<"$REPLY" >/dev/null || fail "get_route: $REPLY"
echo "ok   get_route (estimate)"

# Site + read-only API (feature 004): the saved plan is readable and its link serves the page.
SITE=${SITE_URL:-http://127.0.0.1:5173}
curl -sf "$SITE/api/health" | jq -e '.status == "ok"' >/dev/null || fail "site /api/health"
curl -sf "$SITE/api/plans/$id" | jq -e '.title == "Smoke test (edited)"' >/dev/null || fail "site /api/plans/$id"
curl -sf "$SITE/plans/$id" | grep -q '<div id="root">' || fail "site /plans/$id page"
[[ $(curl -s -o /dev/null -w '%{http_code}' -X DELETE "$SITE/api/plans/$id") == 405 ]] || fail "site accepted DELETE"
echo "ok   site: health, plan via API, page, DELETE refused"

if [[ $# -gt 0 ]]; then
  call 7 get_skill "{\"name\":\"$1\"}"
  jq -r '.result.content[0].text' <<<"$REPLY"
fi
echo "PASS smoke-http"
