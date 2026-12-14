# Feature Specification: MCP Prompts and Skills

**Feature Branch**: `001-mcp-prompts-skills`

**Created**: 2026-12-09

**Status**: Draft

**Input**: User description: "mcp-prompts-skills: Traveler is used through the user's own ChatGPT or Claude, which connects to one Traveler MCP server as a plugin. The user's assistant does all planning and reasoning; Traveler supplies the rules and skills that guide it. This feature delivers the MCP server's connection point and its prompt/skill tools." (full text in `.agents/pm-agent/state/feature-plan.md`, feature 1)

## Clarifications

### Session 2026-12-09

- Q: Which assistants must be able to connect to Traveler in this first version? → A: Local desktop assistants only (e.g. Claude Desktop, Claude Code), over stdio and a localhost address.
- Q: When a new skill file is added to `prompts/skills/`, should assistants be able to use it right away, or only the four named skills? → A: Fixed list: only discovery, deep-dive, itinerary and review. A new skill needs a code change.
- Q: Which language should the system prompt tell the assistant to reply in? → A: The language the user writes in. The traveler's language setting is used only for defaults and the saved plan.

### Session 2026-12-14

- Q: How is a successful connection verified, given the server is local only? → A: By an event check, not a time limit. Once connected, the assistant can call a health check on the MCP server, which answers whether the connection works and Traveler is ready. The earlier "under 2 seconds" target is dropped.
- Q: How does the assistant know to load the rules first? → A: The `health_check` response tells it. It names `get_system_prompt` as the next tool to call and says to apply the returned rules for the rest of the conversation. The flow is: connect → `health_check` → `get_system_prompt` → plan using the rules.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Assistant connects and loads the rules first (Priority: P1)

A traveler adds Traveler to the AI assistant they already use. When they ask it to plan a trip, the assistant connects to Traveler, and before doing anything else it fetches Traveler's planning rules: ask before planning, use tools for facts, review before saving, stay in scope. It then follows them.

**Why this priority**: without the connection and the rules, no other Traveler capability can be used, and the assistant would plan without guidance. This is the smallest slice that delivers value.

**Independent Test**: connect an MCP client to the running server, call `health_check` and get a success answer, list its tools and read the server instructions, then call `get_system_prompt`. The returned text matches `prompts/system.md`, and both the tool description and the server instructions say to call it first.

**Acceptance Scenarios**:

1. **Given** the Traveler stack is running, **When** an assistant connects, **Then** the connection succeeds without sign-in and the assistant sees the available tools and the server instructions.
2. **Given** the assistant is connected, **When** it reads the server instructions or the `get_system_prompt` tool description, **Then** both state that `get_system_prompt` must be called before any other Traveler tool except `health_check`.
3. **Given** the assistant is connected, **When** it calls `get_system_prompt`, **Then** it receives the full current content of the system prompt file.
4. **Given** the assistant has just connected, **When** it calls `health_check`, **Then** it receives a success answer saying the connection works and Traveler is ready (the system prompt and all 4 skills are loaded).
5. **Given** the assistant has a successful `health_check` answer, **When** it reads the answer, **Then** the answer names `get_system_prompt` as the next tool to call and tells it to apply the returned rules for the rest of the conversation.

---

### User Story 2 - Assistant loads a planning skill by name (Priority: P1)

During planning, the assistant needs focused guidance for a phase: discovery (questions to ask), deep-dive (beyond headline sights), itinerary (realistic routing and pacing) or review (catch gaps, impossible timings and over-packed days). It asks Traveler for the skill by name and follows it.

**Why this priority**: the skills carry the planning method in the PRD's process (steps 3 and 5). Without them the assistant has only the general rules.

**Independent Test**: call `get_skill` with each of the four names and compare the results to the four skill files, then call it with an unknown name and check the error lists exactly the valid names.

**Acceptance Scenarios**:

1. **Given** the assistant is connected, **When** it calls `get_skill` with `discovery`, `deep-dive`, `itinerary` or `review`, **Then** it receives that skill's full content.
2. **Given** the assistant is connected, **When** it calls `get_skill` with a name that doesn't exist, **Then** it receives an error that names all valid skills, and no content.
3. **Given** the `review` skill, **When** the assistant reads it, **Then** it tells the assistant to check for missing information, impossible timings and over-packed days before saving.

---

### User Story 3 - Maintainer changes the rules without a rebuild (Priority: P2)

The project maintainer improves a rule or a skill by editing its Markdown file in the repository. The next time an assistant asks for it, the assistant receives the new text. Nothing is rebuilt or redeployed.

**Why this priority**: rules will be tuned often, and fast iteration matters. The feature works without it (a restart also picks up changes), so it's second priority.

**Independent Test**: with the stack running, edit `prompts/skills/review.md`, call `get_skill("review")` and confirm the new text is returned, all without restarting.

**Acceptance Scenarios**:

1. **Given** the stack is running, **When** the maintainer saves a change to a prompt or skill file, **Then** the next request for it returns the changed content within 5 seconds, with no restart.
2. **Given** the stack is running, **When** a prompt file is temporarily unreadable or deleted, **Then** the server keeps serving the last good content and logs a warning.

---

### User Story 4 - Developer runs the whole stack locally (Priority: P2)

A developer clones the repository and starts, stops, migrates, tests and builds the whole Traveler stack with one set of short commands.

**Why this priority**: every later feature depends on a reproducible local environment, but it doesn't deliver traveler-facing value on its own.

**Independent Test**: on a clean machine with the container runtime installed, run the start command and check the server's health. Then run the test command, then the stop command.

**Acceptance Scenarios**:

1. **Given** a fresh clone, **When** the developer runs the start command, **Then** all services start and the MCP server accepts connections.
2. **Given** the stack is running, **When** the developer runs the stop, migrate, test or build command, **Then** each completes with a clear success or failure result.

---

### Edge Cases

- **Prompt file missing at startup:** the server refuses to start and names the missing file, rather than serving empty rules.
- **Skill name with different case or extra spaces** (e.g. `Review `): treated as unknown, with the valid names listed. Names are exact.
- **Path-like skill names** (`../system`, `skills/review`): rejected as unknown. They never read files outside the skills folder.
- **Assistant skips `get_system_prompt`:** other tools still work. The rules are guidance; there's no enforcement.
- **Very large prompt file:** served in full.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: System MUST accept connections without authentication from local MCP-capable desktop assistants, over both stdio and a localhost-only address. It MUST NOT listen on a public network interface.
- **FR-002**: System MUST expose a `get_system_prompt` tool that returns the full current content of the system prompt file.
- **FR-003**: The `get_system_prompt` tool description and the server-level instructions MUST both state that it is to be called first, before any other Traveler tool except `health_check`.
- **FR-004**: System MUST expose a `get_skill(name)` tool that returns the full content of the named skill, for exactly these names: `discovery`, `deep-dive`, `itinerary`, `review`.
- **FR-005**: `get_skill` with any other name MUST return an error listing the valid names, and MUST NOT read any file outside the skills folder.
- **FR-006**: The system prompt and skills MUST be stored as Markdown files in the repository's `prompts/` folder (`system.md`, `skills/<name>.md`), not in the database.
- **FR-007**: System MUST hold prompt content in memory and pick up file changes without a rebuild or restart, within 5 seconds of the file being saved.
- **FR-008**: If a changed prompt file can't be read, the system MUST keep serving the last good content and log a warning. If a required file is missing at startup, the system MUST refuse to start and name the file.
- **FR-009**: The repository MUST include an initial `prompts/system.md` based on the architecture's draft rules, and initial `discovery`, `deep-dive`, `itinerary` and `review` skill files.
- **FR-010**: The `review` skill MUST instruct the assistant to find missing information, impossible timings and over-packed days, and to fix them before saving.
- **FR-011**: The project MUST provide single commands to start, stop, migrate, test and build the whole local stack.
- **FR-012**: The MCP server MUST NOT call any LLM. All reasoning stays in the user's assistant.
- **FR-013**: The initial system prompt MUST tell the assistant to reply in the language the user writes in, and to use the traveler's language setting only for defaults and the saved plan.
- **FR-014**: System MUST expose a `health_check` tool that the assistant can call at any time after connecting, including before `get_system_prompt`. It MUST return a success answer stating that the connection works, the server name and version, and that the system prompt and all 4 skills are loaded. It MUST NOT need any input.
- **FR-015**: The `health_check` answer MUST name `get_system_prompt` as the next tool to call, and MUST tell the assistant to apply the rules it returns for the rest of the conversation.

### Key Entities

- **System prompt**: the rules every assistant must follow when using Traveler. One document, editable by the maintainer.
- **Skill**: named, focused guidance for one planning phase (discovery, deep-dive, itinerary, review). One document per name.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: After connecting, with no sign-in step, an assistant can confirm the connection with one health check call, and 100% of health checks on a running server return a success answer.
- **SC-002**: All 4 skills are retrievable by name. 100% of unknown names return an error listing the valid names.
- **SC-003**: A saved edit to any prompt file is served to the next request within 5 seconds, with zero restarts.
- **SC-004**: A new developer can go from a fresh clone to a running stack with 1 command, and run the full test suite with 1 command.
- **SC-005**: 100% of successful health check answers name `get_system_prompt` as the next tool to call and tell the assistant to apply its rules, so an assistant that follows the answer loads the rules before any planning tool.

## Assumptions

- **Connection:** only local desktop assistants (for example Claude Desktop or Claude Code) are supported in this version, over stdio and localhost (clarified 2026-12-09). Hosted ChatGPT/Claude access is out of scope until hosting and authentication are decided.
- **Authentication:** none (constitution: local only, no authentication). The PRD's OAuth sign-in is out of scope.
- **System prompt content:** starts from the architecture's draft, plus the reply-language rule (FR-013). Any other rule changes come later (architecture open point 6).
- **"shell":** the PRD diagram's "shell" isn't part of this feature (architecture open point 1).
- **Migrate command:** may have little to migrate until feature 2 adds tables. It still exists and succeeds.
- **Skill names:** fixed at four (clarified 2026-12-09). Adding a skill requires a code change as well as a new file. Extra `.md` files in `prompts/skills/` are ignored.
