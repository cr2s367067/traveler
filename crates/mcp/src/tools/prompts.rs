use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::{CallToolResult, ContentBlock, ErrorData};
use rmcp::{tool, tool_router};
use schemars::JsonSchema;
use serde::Deserialize;

use super::TravelerMcp;

#[derive(Deserialize, JsonSchema)]
pub struct GetSkillArgs {
    /// discovery | deep-dive | itinerary | review
    // Option so a missing name reaches us and becomes invalid-params (contract), not a tool error.
    #[schemars(required)]
    name: Option<String>,
}

#[tool_router(router = prompt_router, vis = "pub(super)")]
impl TravelerMcp {
    #[tool(
        description = "Call this first, before any other Traveler tool except health_check. Returns the rules you must follow when planning a trip."
    )]
    async fn get_system_prompt(&self) -> String {
        self.prompts.system().to_string()
    }

    #[tool(
        description = "Returns a planning skill. Valid names: discovery, deep-dive, itinerary, review."
    )]
    async fn get_skill(
        &self,
        Parameters(args): Parameters<GetSkillArgs>,
    ) -> Result<CallToolResult, ErrorData> {
        let name = args
            .name
            .ok_or_else(|| ErrorData::invalid_params("missing required argument: name", None))?;
        Ok(match self.prompts.skill(&name) {
            Ok(text) => CallToolResult::success(vec![ContentBlock::text(text.to_string())]),
            // Only UnknownSkill can happen here: every skill is in memory after load.
            Err(e) => CallToolResult::error(vec![ContentBlock::text(e.to_string())]),
        })
    }
}
