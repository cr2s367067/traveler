use std::sync::Arc;

use rmcp::{tool_handler, ServerHandler};
use traveler_core::plans::PlanManager;
use traveler_core::prompts::PromptManager;
use traveler_core::travel::TravelManager;

mod health;
mod plans;
mod prompts;
mod research;

#[derive(Clone)]
pub struct TravelerMcp {
    prompts: Arc<PromptManager>,
    plans: Arc<PlanManager>,
    travel: Arc<TravelManager>,
}

impl TravelerMcp {
    pub fn from_state(state: &crate::state::AppState) -> Self {
        Self {
            prompts: state.prompts.clone(),
            plans: state.plans.clone(),
            travel: state.travel.clone(),
        }
    }
}

#[tool_handler(
    name = "traveler",
    router = (Self::health_router() + Self::prompt_router() + Self::plan_router() + Self::research_router()),
    instructions = "Call get_system_prompt first, before any other Traveler tool except health_check, and follow the rules it returns. Use health_check any time to confirm the connection."
)]
impl ServerHandler for TravelerMcp {}
