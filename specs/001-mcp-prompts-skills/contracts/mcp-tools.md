# Contract: Traveler MCP server (prompts and skills)

## Server info (initialize result)
- `serverInfo.name`: `traveler`
- `capabilities.tools`: enabled
- `instructions`: must contain this sentence:
  > Call get_system_prompt first, before any other Traveler tool except health_check, and follow the rules it returns.

## Transports
| Transport | How | Address |
|---|---|---|
| stdio | `traveler-mcp --transport stdio` (default) | the client spawns the process |
| streamable HTTP | `traveler-mcp --transport http` | `http://127.0.0.1:8090/mcp`, localhost only |

## Tool: `health_check`
- **Description:** `Checks that the connection to Traveler works and that it is ready. Safe to call any time, including before get_system_prompt.`
- **Input schema:** `{"type":"object","properties":{}}`
- **Result:** one text content item with JSON, `isError: false`:
  ```json
  {"status":"ok","server":"traveler","version":"<crate version>",
   "prompts":{"system":true,"skills":["discovery","deep-dive","itinerary","review"]},
   "next_tool":"get_system_prompt",
   "next_step":"Call get_system_prompt now and apply the rules it returns for the rest of this conversation."}
  ```
- `next_tool` is always `get_system_prompt`, and `next_step` is always the sentence above (spec FR-015).
- It reads only the in-memory prompt state. It never touches files, the network or an LLM.

## Tool: `get_system_prompt`
- **Description** (exact start): `Call this first, before any other Traveler tool except health_check. Returns the rules you must follow when planning a trip.`
- **Input schema:** `{"type":"object","properties":{}}`
- **Result:** one text content item, the full current text of `prompts/system.md`. `isError: false`.

## Tool: `get_skill`
- **Description:** `Returns a planning skill. Valid names: discovery, deep-dive, itinerary, review.`
- **Input schema:**
  ```json
  {"type":"object","required":["name"],
   "properties":{"name":{"type":"string","description":"discovery | deep-dive | itinerary | review"}}}
  ```
- **Result for a valid name:** one text content item with the full current text of `prompts/skills/<name>.md`. `isError: false`.
- **Result for any other name:** `isError: true`, with one text item:
  `Unknown skill "<name>". Valid skills: discovery, deep-dive, itinerary, review.`
- A missing `name` argument is a protocol-level invalid-params error.

## Guarantees
- Content is returned exactly as stored in the file: no trimming, no templating.
- A saved file change is visible to the next call within 5 seconds.
- If a reload fails, the previous content keeps being served.
