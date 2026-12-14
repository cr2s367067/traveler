use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::{CallToolResult, ContentBlock};
use rmcp::{tool, tool_router};
use schemars::{JsonSchema, Schema, SchemaGenerator};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use traveler_core::plans::{plan_input_schema, Plan};
use traveler_core::CoreError;

use super::TravelerMcp;

/// The plan's schema comes from `core` (constitution III). The value itself is taken as raw JSON,
/// so `PlanManager` can report every validation error instead of serde's first one.
fn plan_schema(_: &mut SchemaGenerator) -> Schema {
    let mut schema = plan_input_schema();
    if let Some(map) = schema.as_object_mut() {
        map.remove("$schema");
    }
    Schema::try_from(schema).expect("plan schema is an object")
}

fn changes_schema(_: &mut SchemaGenerator) -> Schema {
    Schema::try_from(json!({
        "type": "object",
        "description": "JSON Merge Patch over the plan fields (title, travelers, origin, language, start_date, end_date, summary, days)."
    }))
    .expect("object schema")
}

#[derive(Deserialize, JsonSchema)]
pub struct SavePlanArgs {
    #[schemars(schema_with = "plan_schema")]
    plan: Value,
}

#[derive(Deserialize, JsonSchema)]
pub struct GetPlanArgs {
    plan_id: String,
}

#[derive(Deserialize, JsonSchema)]
pub struct UpdatePlanArgs {
    plan_id: String,
    #[schemars(schema_with = "changes_schema")]
    changes: Value,
}

#[derive(Deserialize, JsonSchema)]
pub struct ListPlansArgs {
    /// Page size, 1–100 (default 20).
    #[schemars(range(min = 1, max = 100))]
    limit: Option<u32>,
    /// `next_cursor` from the previous page.
    cursor: Option<String>,
}

#[tool_router(router = plan_router, vis = "pub(super)")]
impl TravelerMcp {
    #[tool(
        description = "Saves a finished trip plan and returns its id and link. If it fails, read the errors, fix the named fields and resubmit. Give the user a short summary and the link."
    )]
    async fn save_plan(&self, Parameters(args): Parameters<SavePlanArgs>) -> CallToolResult {
        match self.plans.save(&args.plan).await {
            Ok(plan) => ok(self.saved(&plan)),
            Err(e) => fail(e),
        }
    }

    #[tool(description = "Loads a saved plan by id, for revision.")]
    async fn get_plan(&self, Parameters(args): Parameters<GetPlanArgs>) -> CallToolResult {
        match self.plans.get(&args.plan_id).await {
            Ok(plan) => ok(plan),
            Err(e) => fail(e),
        }
    }

    #[tool(
        description = "Revises a saved plan. Send only the changes as a JSON Merge Patch: fields you send replace the stored ones, null clears an optional field, and lists such as days are replaced whole."
    )]
    async fn update_plan(&self, Parameters(args): Parameters<UpdatePlanArgs>) -> CallToolResult {
        match self.plans.update(&args.plan_id, &args.changes).await {
            Ok(plan) => ok(self.saved(&plan)),
            Err(e) => fail(e),
        }
    }

    #[tool(description = "Lists saved plans, most recently updated first.")]
    async fn list_plans(&self, Parameters(args): Parameters<ListPlansArgs>) -> CallToolResult {
        match self.plans.list(args.limit, args.cursor.as_deref()).await {
            Ok(page) => ok(page),
            Err(e) => fail(e),
        }
    }
}

impl TravelerMcp {
    fn saved(&self, plan: &Plan) -> Value {
        json!({
            "plan_id": plan.id,
            "url": self.plans.url(plan.id),
            "updated_at": plan.updated_at,
        })
    }
}

pub(super) fn ok(body: impl Serialize) -> CallToolResult {
    let text = serde_json::to_string(&body).expect("result is JSON");
    CallToolResult::success(vec![ContentBlock::text(text)])
}

pub(super) fn fail(e: CoreError) -> CallToolResult {
    let message = e.to_string();
    let body = match e {
        CoreError::InvalidPlan { errors } => {
            json!({"error": "invalid_plan", "message": message, "errors": errors})
        }
        CoreError::PlanNotFound { .. } => json!({"error": "not_found", "message": message}),
        CoreError::InvalidCursor { .. } => json!({"error": "invalid_cursor", "message": message}),
        CoreError::InvalidInput { errors } => {
            json!({"error": "invalid_input", "message": message, "errors": errors})
        }
        CoreError::DestinationNotFound { .. } => json!({"error": "not_found", "message": message}),
        other => {
            tracing::error!(error = %other, "plan tool failed");
            json!({"error": "storage_error", "message": "Traveler could not reach its database. Try again shortly."})
        }
    };
    CallToolResult::error(vec![ContentBlock::text(body.to_string())])
}
