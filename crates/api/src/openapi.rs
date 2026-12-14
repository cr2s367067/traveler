use serde_json::{json, Value};
use traveler_core::plans::{schema_for, Plan, PlanInput, PlanPage};

/// Component schema from the `core` types (constitution III): never written by hand.
fn component<T: schemars::JsonSchema>() -> Value {
    let mut schema = schema_for::<T>();
    if let Some(map) = schema.as_object_mut() {
        map.remove("$schema");
    }
    schema
}

/// OpenAPI 3.1 (JSON Schema 2020-12, so schemars output drops in unchanged).
pub fn document() -> Value {
    let error = json!({"type": "object", "properties": {"error": {"type": "string"}, "message": {"type": "string"}}});
    let json_of = |r: &str| json!({"content": {"application/json": {"schema": {"$ref": format!("#/components/schemas/{r}")}}}});
    json!({
        "openapi": "3.1.0",
        "info": {"title": "Traveler read-only API", "version": env!("CARGO_PKG_VERSION")},
        "servers": [{"url": "http://127.0.0.1:5173"}],
        "paths": {
            "/api/health": {"get": {"summary": "Database reachable", "responses": {"200": {"description": "ok"}, "503": {"description": "unavailable"}}}},
            "/api/plans": {"get": {
                "summary": "Plans, newest update first",
                "parameters": [
                    {"name": "limit", "in": "query", "schema": {"type": "integer", "minimum": 1, "maximum": 100, "default": 20}},
                    {"name": "cursor", "in": "query", "schema": {"type": "string"}, "description": "next_cursor of the previous page"}
                ],
                "responses": {"200": json_of("PlanPage"), "400": json_of("Error")}
            }},
            "/api/plans/{id}": {"get": {
                "summary": "One plan",
                "parameters": [{"name": "id", "in": "path", "required": true, "schema": {"type": "string", "format": "uuid"}}],
                "responses": {"200": json_of("Plan"), "404": json_of("Error")}
            }}
        },
        "components": {"schemas": {
            "PlanInput": component::<PlanInput>(),
            "Plan": component::<Plan>(),
            "PlanPage": component::<PlanPage>(),
            "Error": error
        }}
    })
}
