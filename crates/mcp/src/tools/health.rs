use rmcp::{tool, tool_router};
use serde_json::json;
use traveler_core::prompts::SkillName;

use super::TravelerMcp;

#[tool_router(router = health_router, vis = "pub(super)")]
impl TravelerMcp {
    #[tool(
        description = "Checks that the connection to Traveler works and that it is ready. Safe to call any time, including before get_system_prompt."
    )]
    async fn health_check(&self) -> String {
        // In-memory state only: no files, network or LLM.
        let snapshot = self.prompts.snapshot();
        let skills: Vec<_> = SkillName::ALL
            .into_iter()
            .filter(|s| snapshot.skills.contains_key(s))
            .map(SkillName::as_str)
            .collect();
        json!({
            "status": "ok",
            "server": "traveler",
            "version": env!("CARGO_PKG_VERSION"),
            "prompts": {"system": !snapshot.system.content.is_empty(), "skills": skills},
            "next_tool": "get_system_prompt",
            "next_step": "Call get_system_prompt now and apply the rules it returns for the rest of this conversation."
        })
        .to_string()
    }
}
