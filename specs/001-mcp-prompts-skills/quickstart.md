# Quickstart: MCP Prompts and Skills

## Prerequisites
- The Rust toolchain from `rust-toolchain.toml`, Docker with Compose, and GNU make
- Optional: Claude Desktop or Claude Code, to connect for real

## 1. Run the tests (US1, US2, US3)
```bash
make test
```
Expected: fmt, clippy and all tests pass. These include:
- `mcp_prompts::instructions_say_call_first`
- `mcp_prompts::get_system_prompt_returns_file`
- `mcp_prompts::get_skill_each_name` and `get_skill_unknown_lists_valid`
- `prompt_manager::reload_within_5s` and `keeps_last_good_on_read_error`

## 2. Start the stack (US4)
```bash
cp .env.example .env
make up
docker compose ps        # server, postgres, redis all healthy
make migrate             # succeeds (no migrations yet)
```

## 3. Call the tools over HTTP
```bash
scripts/smoke-http.sh    # initialize → health_check → tools/list → get_system_prompt → get_skill review → get_skill bogus
```
Expected:
- The instructions contain "Call get_system_prompt first".
- `health_check` returns `"status":"ok"`.
- There are 3 tools.
- `get_skill bogus` returns `isError: true` and lists 4 names.

## 4. Edit a prompt without a restart (US3)
Edit `prompts/skills/review.md`, then run `scripts/smoke-http.sh review` again within 5 seconds. The new text is returned.

## 5. Connect Claude Code over stdio
```bash
cargo build -p traveler-mcp --release
claude mcp add traveler -- ./target/release/traveler-mcp --transport stdio
```
Then ask it to "plan a trip". It should call `get_system_prompt` first.

## 6. Stop
```bash
make down
```
