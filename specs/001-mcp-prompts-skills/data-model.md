# Data Model: MCP Prompts and Skills

There's no database in this feature. All entities are in memory and backed by files.

## SkillName (enum)
| Variant | Wire name | File |
|---|---|---|
| Discovery | `discovery` | `prompts/skills/discovery.md` |
| DeepDive | `deep-dive` | `prompts/skills/deep-dive.md` |
| Itinerary | `itinerary` | `prompts/skills/itinerary.md` |
| Review | `review` | `prompts/skills/review.md` |

- Parsing is exact and case-sensitive, with no trimming. Anything else is `UnknownSkill`.
- `SkillName::ALL` lists the variants in the order above. It's used for error messages and for loading.

## PromptDoc
| Field | Type | Rule |
|---|---|---|
| key | `PromptKey` (`System` or `Skill(SkillName)`) | one of 5 |
| content | `Arc<str>` | full file text, UTF-8, never empty after a successful load |
| loaded_at | timestamp | updated on every successful reload |

## PromptSnapshot
- A `system` PromptDoc and a map of `SkillName → PromptDoc`, with all 5 always present after startup.
- **Lifecycle:**
  - **startup:** `load_all`, which errors if any file is missing.
  - **file change event:** `reload(key)`.
    - **success:** replace that doc.
    - **failure:** keep the old doc and log `warn!`.

## CoreError (thiserror)
| Variant | When |
|---|---|
| `PromptMissing { path }` | file absent at startup |
| `PromptUnreadable { path, source }` | I/O or UTF-8 error |
| `UnknownSkill { name, valid }` | `get_skill` with a name not in `SkillName::ALL` |

## Traits (constructor injection)
- **`PromptStore`** (repository, `Send + Sync`): `async fn read(&self, key: PromptKey) -> Result<String, CoreError>`
  - **Implementations:** `FsPromptStore { root }`, plus `FakePromptStore` in tests.
- **`PromptManager`** (manager): built with `PromptManager::load(store: Arc<dyn PromptStore>)`.
  - `system() -> Arc<str>`
  - `skill(&str) -> Result<Arc<str>, CoreError>`
  - `reload(PromptKey)`
