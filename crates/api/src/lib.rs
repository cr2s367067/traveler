//! Read-only REST API for the plan viewer site (feature 004). GET only: plans are written
//! solely through the MCP tools (constitution II).

mod openapi;
mod routes;

use std::path::PathBuf;
use std::sync::Arc;

use axum::Router;
use sqlx::PgPool;
use tower_http::services::{ServeDir, ServeFile};
use traveler_core::plans::{CachedPlanRepository, PgPlanRepository, PlanManager};

/// `/api/*`, plus the built site from `web_dir` (with `index.html` for client routes).
pub async fn router(pool: PgPool, redis_url: &str, web_dir: Option<PathBuf>) -> Router {
    let repo = CachedPlanRepository::connect(PgPlanRepository::new(pool), redis_url).await;
    // The API never builds plan links, so the site address is not needed here.
    let plans = Arc::new(PlanManager::new(Arc::new(repo), ""));
    let app = Router::new().nest("/api", routes::api(plans));
    match web_dir {
        Some(dir) => {
            let index = ServeFile::new(dir.join("index.html"));
            app.fallback_service(ServeDir::new(dir).fallback(index))
        }
        None => app,
    }
}
