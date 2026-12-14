use std::borrow::Cow;
use std::marker::PhantomData;

use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::CallToolResult;
use rmcp::{tool, tool_router};
use schemars::{JsonSchema, Schema, SchemaGenerator};
use serde::Deserialize;
use serde_json::Value;
use traveler_core::plans::schema_for;
use traveler_core::travel::{RouteInput, SearchInput};

use super::plans::{fail, ok};
use super::TravelerMcp;

/// Tool arguments kept as raw JSON but advertised with `T`'s schema, so `core` validates them
/// and returns every field error instead of serde's first one (constitution VI).
#[derive(Deserialize)]
#[serde(transparent)]
pub struct Raw<T> {
    value: Value,
    #[serde(skip)]
    _type: PhantomData<T>,
}

impl<T: JsonSchema> JsonSchema for Raw<T> {
    fn schema_name() -> Cow<'static, str> {
        T::schema_name()
    }

    fn inline_schema() -> bool {
        true
    }

    fn json_schema(_: &mut SchemaGenerator) -> Schema {
        let mut schema = schema_for::<T>();
        if let Some(map) = schema.as_object_mut() {
            map.remove("$schema");
        }
        Schema::try_from(schema).expect("tool schema is an object")
    }
}

#[derive(Deserialize, JsonSchema)]
pub struct DetailsArgs {
    /// Destination id from search_destinations, e.g. kyoto-jp
    id: String,
}

#[tool_router(router = research_router, vis = "pub(super)")]
impl TravelerMcp {
    #[tool(
        description = "Finds destinations from Traveler's data that fit the traveler. Pass the origin country code and any known interests, days and budget; missing values use the origin's defaults. Use only the returned facts."
    )]
    async fn search_destinations(
        &self,
        Parameters(args): Parameters<Raw<SearchInput>>,
    ) -> CallToolResult {
        match self.travel.search(&args.value).await {
            Ok(answer) => ok(answer),
            Err(e) => fail(e),
        }
    }

    #[tool(
        description = "Returns Traveler's facts about one destination: logistics, daily costs, best months, seasonal notes, neighbourhoods. Use the id from search_destinations."
    )]
    async fn get_destination_details(
        &self,
        Parameters(args): Parameters<DetailsArgs>,
    ) -> CallToolResult {
        match self.travel.details(&args.id).await {
            Ok(details) => ok(details),
            Err(e) => fail(e),
        }
    }

    #[tool(
        description = "Estimates distance and travel time between consecutive stops from their coordinates. Results are estimates, not timetables; say so to the user."
    )]
    async fn get_route(&self, Parameters(args): Parameters<Raw<RouteInput>>) -> CallToolResult {
        match self.travel.route(&args.value) {
            Ok(answer) => ok(answer),
            Err(e) => fail(e),
        }
    }
}
