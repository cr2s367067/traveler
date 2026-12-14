use std::sync::Arc;

use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use axum::Router;
use http_body_util::BodyExt;
use serde_json::{json, Value};
use sqlx::PgPool;
use tower::ServiceExt;
use traveler_core::plans::{
    plan_input_schema, CachedPlanRepository, PgPlanRepository, PlanManager,
};

fn redis_url() -> String {
    std::env::var("REDIS_URL").unwrap()
}

async fn app(pool: PgPool, web_dir: Option<std::path::PathBuf>) -> Router {
    traveler_api::router(pool, &redis_url(), web_dir).await
}

/// The MCP side: saves and updates plans through its own cached repository.
async fn mcp_side(pool: PgPool) -> PlanManager {
    let repo = CachedPlanRepository::connect(PgPlanRepository::new(pool), &redis_url()).await;
    PlanManager::new(Arc::new(repo), "http://127.0.0.1:5173")
}

fn plan(title: &str) -> Value {
    json!({"title": title, "travelers": 1, "origin": "TW", "language": "en",
           "days": [{"index": 1, "stops": [{"name": "Taipei 101", "type": "sightseeing", "lat": 25.03, "lng": 121.56}]}]})
}

async fn send(app: &Router, method: Method, uri: &str) -> (StatusCode, Value) {
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .method(method)
                .uri(uri)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let status = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    let body = serde_json::from_slice(&bytes)
        .unwrap_or_else(|_| Value::String(String::from_utf8_lossy(&bytes).into()));
    (status, body)
}

async fn get(app: &Router, uri: &str) -> (StatusCode, Value) {
    send(app, Method::GET, uri).await
}

#[sqlx::test(migrations = "../../migrations")]
async fn health_ok(pool: PgPool) {
    let app = app(pool, None).await;
    assert_eq!(
        get(&app, "/api/health").await,
        (StatusCode::OK, json!({"status": "ok"}))
    );
}

#[sqlx::test(migrations = "../../migrations")]
async fn plan_by_id(pool: PgPool) {
    let saved = mcp_side(pool.clone())
        .await
        .save(&plan("Taipei"))
        .await
        .unwrap();
    let app = app(pool, None).await;
    let (status, body) = get(&app, &format!("/api/plans/{}", saved.id)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["title"], "Taipei");
    assert_eq!(body["id"], saved.id.to_string());
    assert_eq!(body["days"][0]["stops"][0]["name"], "Taipei 101");
}

#[sqlx::test(migrations = "../../migrations")]
async fn unknown_or_malformed_404(pool: PgPool) {
    let app = app(pool, None).await;
    for id in [uuid::Uuid::new_v4().to_string(), "nope".into()] {
        let (status, body) = get(&app, &format!("/api/plans/{id}")).await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        assert_eq!(body["error"], "not_found");
        assert_eq!(body["message"], format!("No plan with id \"{id}\"."));
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn list_pages_newest_first(pool: PgPool) {
    let m = mcp_side(pool.clone()).await;
    let mut ids = Vec::new();
    for i in 0..5 {
        ids.push(
            m.save(&plan(&format!("P{i}")))
                .await
                .unwrap()
                .id
                .to_string(),
        );
    }
    ids.reverse();
    let app = app(pool, None).await;
    let mut seen = Vec::new();
    let mut uri = "/api/plans?limit=2".to_string();
    loop {
        let (status, body) = get(&app, &uri).await;
        assert_eq!(status, StatusCode::OK);
        seen.extend(
            body["items"]
                .as_array()
                .unwrap()
                .iter()
                .map(|p| p["id"].as_str().unwrap().to_owned()),
        );
        match body["next_cursor"].as_str() {
            Some(c) => uri = format!("/api/plans?limit=2&cursor={c}"),
            None => break,
        }
    }
    assert_eq!(seen, ids);
    let (_, all) = get(&app, "/api/plans").await;
    assert_eq!(all["items"].as_array().unwrap().len(), 5);
}

#[sqlx::test(migrations = "../../migrations")]
async fn list_bad_input_400(pool: PgPool) {
    let app = app(pool, None).await;
    let (status, body) = get(&app, "/api/plans?cursor=garbage").await;
    assert_eq!(
        (status, body["error"].as_str()),
        (StatusCode::BAD_REQUEST, Some("invalid_cursor"))
    );
    for limit in ["0", "101", "x"] {
        let (status, body) = get(&app, &format!("/api/plans?limit={limit}")).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{limit}");
        assert_eq!(body["error"], "invalid_input");
        assert_eq!(body["errors"][0]["path"], "limit");
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn writes_refused_sc004(pool: PgPool) {
    let saved = mcp_side(pool.clone())
        .await
        .save(&plan("Keep"))
        .await
        .unwrap();
    let app = app(pool, None).await;
    for method in [Method::POST, Method::PUT, Method::PATCH, Method::DELETE] {
        for uri in ["/api/plans".to_string(), format!("/api/plans/{}", saved.id)] {
            let (status, _) = send(&app, method.clone(), &uri).await;
            assert_eq!(status, StatusCode::METHOD_NOT_ALLOWED, "{method} {uri}");
        }
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn update_is_never_stale(pool: PgPool) {
    let m = mcp_side(pool.clone()).await;
    let saved = m.save(&plan("Before")).await.unwrap();
    let app = app(pool, None).await;
    let uri = format!("/api/plans/{}", saved.id);
    assert_eq!(get(&app, &uri).await.1["title"], "Before"); // now cached
    m.update(&saved.id.to_string(), &json!({"title": "After"}))
        .await
        .unwrap();
    assert_eq!(get(&app, &uri).await.1["title"], "After");
}

#[sqlx::test(migrations = "../../migrations")]
async fn openapi_uses_shared_schema_sc005(pool: PgPool) {
    let app = app(pool, None).await;
    let (status, doc) = get(&app, "/api/openapi.json").await;
    assert_eq!(status, StatusCode::OK);
    assert!(doc["openapi"].as_str().unwrap().starts_with("3.1"));
    let mut expected = plan_input_schema();
    expected.as_object_mut().unwrap().remove("$schema");
    assert_eq!(doc["components"]["schemas"]["PlanInput"], expected);
    for path in ["/api/health", "/api/plans", "/api/plans/{id}"] {
        assert!(doc["paths"][path]["get"].is_object(), "{path}");
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn serves_site_with_spa_fallback(pool: PgPool) {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("index.html"), "<div id=root></div>").unwrap();
    std::fs::create_dir(dir.path().join("assets")).unwrap();
    std::fs::write(dir.path().join("assets/app.js"), "console.log(1)").unwrap();
    let app = app(pool, Some(dir.path().into())).await;
    assert_eq!(
        get(&app, "/").await,
        (StatusCode::OK, json!("<div id=root></div>"))
    );
    assert_eq!(
        get(&app, "/plans/abc").await,
        (StatusCode::OK, json!("<div id=root></div>"))
    );
    assert_eq!(
        get(&app, "/assets/app.js").await,
        (StatusCode::OK, json!("console.log(1)"))
    );
    // Unknown API paths stay JSON 404s, not the page.
    let (status, body) = get(&app, "/api/nope").await;
    assert_eq!(
        (status, body["error"].as_str()),
        (StatusCode::NOT_FOUND, Some("not_found"))
    );
}
