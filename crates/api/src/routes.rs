use std::collections::HashMap;
use std::sync::Arc;

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use serde_json::json;
use traveler_core::plans::{FieldError, PlanManager};
use traveler_core::CoreError;

type Plans = Arc<PlanManager>;

pub fn api(plans: Plans) -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/plans", get(list))
        .route("/plans/{id}", get(plan))
        .route(
            "/openapi.json",
            get(|| async { Json(crate::openapi::document()) }),
        )
        .fallback(|| async {
            error(
                StatusCode::NOT_FOUND,
                json!({"error": "not_found", "message": "No such API path."}),
            )
        })
        .with_state(plans)
}

async fn health(State(plans): State<Plans>) -> Response {
    // A one-row list proves PostgreSQL answers, going through core like every other read.
    match plans.list(Some(1), None).await {
        Ok(_) => Json(json!({"status": "ok"})).into_response(),
        Err(e) => {
            tracing::warn!(error = %e, "health check failed");
            error(
                StatusCode::SERVICE_UNAVAILABLE,
                json!({"status": "unavailable"}),
            )
        }
    }
}

async fn list(State(plans): State<Plans>, Query(q): Query<HashMap<String, String>>) -> Response {
    let limit = match q.get("limit").map(|l| l.parse::<u32>()) {
        None => None,
        Some(Ok(n)) if (1..=100).contains(&n) => Some(n),
        Some(_) => {
            return fail(CoreError::InvalidInput {
                errors: vec![FieldError {
                    path: "limit".into(),
                    message: "must be a whole number from 1 to 100".into(),
                }],
            })
        }
    };
    match plans.list(limit, q.get("cursor").map(String::as_str)).await {
        Ok(page) => Json(page).into_response(),
        Err(e) => fail(e),
    }
}

async fn plan(State(plans): State<Plans>, Path(id): Path<String>) -> Response {
    match plans.get(&id).await {
        Ok(plan) => Json(plan).into_response(),
        Err(e) => fail(e),
    }
}

fn fail(e: CoreError) -> Response {
    let message = e.to_string();
    match e {
        CoreError::PlanNotFound { .. } => error(
            StatusCode::NOT_FOUND,
            json!({"error": "not_found", "message": message}),
        ),
        CoreError::InvalidCursor { .. } => error(
            StatusCode::BAD_REQUEST,
            json!({"error": "invalid_cursor", "message": message}),
        ),
        CoreError::InvalidInput { errors } => error(
            StatusCode::BAD_REQUEST,
            json!({"error": "invalid_input", "message": message, "errors": errors}),
        ),
        other => {
            tracing::error!(error = %other, "api read failed");
            error(
                StatusCode::SERVICE_UNAVAILABLE,
                json!({"error": "storage_error", "message": "Traveler could not reach its database. Try again shortly."}),
            )
        }
    }
}

fn error(status: StatusCode, body: serde_json::Value) -> Response {
    (status, Json(body)).into_response()
}
