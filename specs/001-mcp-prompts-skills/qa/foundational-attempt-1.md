## QA fail report
- Unit: Foundational — specs/001-mcp-prompts-skills
- Attempt: 1 of 4 (retries left: 3)

| Req | Expected | Code | Test | Result | Evidence |
|---|---|---|---|---|---|
| T012 | `PromptManager` holds `Arc<RwLock<PromptSnapshot>>`; snapshot = system `PromptDoc` + map `SkillName → PromptDoc`; `PromptDoc { key, content: Arc<str>, loaded_at }` (data-model.md PromptDoc, PromptSnapshot) | crates/core/src/prompts/manager.rs:9 holds `RwLock<HashMap<PromptKey, Arc<str>>>`; no `PromptDoc`, no `PromptSnapshot`, no `loaded_at` | none checks loaded_at | FAIL | data-model.md "PromptDoc" table, "loaded_at — updated on every successful reload" |

All other rows pass: T006–T011, T013–T017, C1, E1, and the checkpoint (`make test` exit 0, 16 tests).

Revision notes: In crates/core/src/prompts/manager.rs add `PromptDoc { key: PromptKey, content: Arc<str>, loaded_at: SystemTime }` and `PromptSnapshot { system: PromptDoc, skills: HashMap<SkillName, PromptDoc> }`; hold `Arc<RwLock<PromptSnapshot>>`; keep `system()`/`skill()` returning `Arc<str>`; extend `loads_all_five` to assert each doc's `loaded_at` is set (≤ now). Export the two types from prompts/mod.rs.
