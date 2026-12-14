mod common;

use std::path::Path;

use serde_json::{json, Value};
use sqlx::PgPool;

use common::{start_with_pool, Harness};

async fn start(pool: PgPool) -> Harness {
    let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/travel.json");
    let redis = std::env::var("REDIS_URL").unwrap();
    traveler_core::travel::import(&pool, &redis, &data)
        .await
        .unwrap();
    start_with_pool(pool).await
}

async fn call(h: &Harness, tool: &'static str, args: Value) -> (bool, Value) {
    let (is_error, text) = h.call(tool, Some(args)).await;
    (
        is_error,
        serde_json::from_str(&text).unwrap_or_else(|_| panic!("{text}")),
    )
}

fn ids(body: &Value) -> Vec<&str> {
    body["results"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["id"].as_str().unwrap())
        .collect()
}

// US1

#[sqlx::test(migrations = "../../migrations")]
async fn search_uses_origin_defaults(pool: PgPool) {
    let h = start(pool).await;
    let (is_error, body) = call(
        &h,
        "search_destinations",
        json!({"origin": "TW", "interests": ["food"]}),
    )
    .await;
    assert!(!is_error, "{body}");
    let applied = &body["applied"];
    assert_eq!(applied["defaults_for"], "TW");
    assert_eq!(applied["days"], 5);
    assert_eq!(applied["budget"], "mid");
    assert_eq!(applied["language"], "zh-TW");
    assert_eq!(
        applied["from_defaults"],
        json!(["days", "budget", "language"])
    );
    let results = body["results"].as_array().unwrap();
    assert!(!results.is_empty() && results.len() <= 10);
    for r in results {
        assert!(
            r["interests"].as_array().unwrap().contains(&json!("food")),
            "{r}"
        );
        assert!(r["days"]["min"].as_u64().unwrap() <= 5);
        assert_ne!(r["budget"], "high");
        assert_eq!(r["daily_cost"]["currency"], "USD");
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn search_eu_member(pool: PgPool) {
    let h = start(pool).await;
    let (_, body) = call(&h, "search_destinations", json!({"origin": "fr"})).await;
    assert_eq!(body["applied"]["defaults_for"], "EU");
    assert_eq!(body["applied"]["origin"], "FR");
}

#[sqlx::test(migrations = "../../migrations")]
async fn search_no_defaults(pool: PgPool) {
    let h = start(pool).await;
    let (is_error, body) = call(
        &h,
        "search_destinations",
        json!({"origin": "BR", "interests": ["beach"]}),
    )
    .await;
    assert!(!is_error);
    assert_eq!(body["applied"]["defaults_for"], Value::Null);
    assert!(
        body["note"]
            .as_str()
            .unwrap()
            .contains("no defaults for BR"),
        "{body}"
    );
    assert!(!ids(&body).is_empty());
}

#[sqlx::test(migrations = "../../migrations")]
async fn search_no_match(pool: PgPool) {
    let h = start(pool).await;
    let (is_error, body) = call(
        &h,
        "search_destinations",
        json!({"origin": "TW", "interests": ["beach"], "days": 1, "budget": "budget"}),
    )
    .await;
    assert!(!is_error);
    assert_eq!(body["results"], json!([]));
    assert!(
        body["note"].as_str().unwrap().contains("no destination"),
        "{body}"
    );
}

#[sqlx::test(migrations = "../../migrations")]
async fn search_unknown_interest_noted(pool: PgPool) {
    let h = start(pool).await;
    let (_, body) = call(
        &h,
        "search_destinations",
        json!({"origin": "JP", "interests": ["Food", "museums"]}),
    )
    .await;
    assert_eq!(body["applied"]["interests"], json!(["food"]));
    assert!(body["note"].as_str().unwrap().contains("museums"), "{body}");
}

#[sqlx::test(migrations = "../../migrations")]
async fn search_invalid_input(pool: PgPool) {
    let h = start(pool).await;
    let (is_error, body) = call(
        &h,
        "search_destinations",
        json!({"origin": "Taiwan", "days": 0, "budget": "cheap"}),
    )
    .await;
    assert!(is_error);
    assert_eq!(body["error"], "invalid_input");
    let mut paths: Vec<_> = body["errors"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["path"].as_str().unwrap())
        .collect();
    paths.sort();
    assert_eq!(paths, ["budget", "days", "origin"]);
}

#[sqlx::test(migrations = "../../migrations")]
async fn search_each_origin_has_three(pool: PgPool) {
    let h = start(pool).await;
    for origin in ["US", "JP", "TW", "DE"] {
        let (_, body) = call(&h, "search_destinations", json!({ "origin": origin })).await;
        assert!(ids(&body).len() >= 3, "{origin}: {body}");
        // Likely destinations for the origin rank first when nothing else differs.
        assert_eq!(body["results"][0]["likely_for_origin"], true, "{origin}");
    }
}

// US2

#[sqlx::test(migrations = "../../migrations")]
async fn details_found(pool: PgPool) {
    let h = start(pool).await;
    let (_, search) = call(&h, "search_destinations", json!({"origin": "TW"})).await;
    let id = search["results"][0]["id"].as_str().unwrap().to_owned();
    let (is_error, d) = call(&h, "get_destination_details", json!({ "id": id })).await;
    assert!(!is_error, "{d}");
    assert_eq!(d["id"], id);
    for key in [
        "name",
        "country",
        "lat",
        "lng",
        "interests",
        "budget",
        "days",
        "summary",
        "daily_cost",
        "logistics",
        "best_months",
        "seasonal_notes",
        "neighbourhoods",
        "source",
    ] {
        assert!(d.get(key).is_some(), "{key}: {d}");
    }
    assert!(d["daily_cost"]["currency"].is_string());
}

#[sqlx::test(migrations = "../../migrations")]
async fn details_not_found(pool: PgPool) {
    let h = start(pool).await;
    let (is_error, body) = call(&h, "get_destination_details", json!({"id": "atlantis"})).await;
    assert!(is_error);
    assert_eq!(body["error"], "not_found");
    assert_eq!(body["message"], "No destination with id \"atlantis\".");
}

// US3

#[sqlx::test(migrations = "../../migrations")]
async fn route_walk_two_stops(pool: PgPool) {
    let h = start(pool).await;
    let (is_error, r) = call(
        &h,
        "get_route",
        json!({"mode": "walk", "stops": [{"name": "A", "lat": 25.0, "lng": 121.5}, {"name": "B", "lat": 25.009, "lng": 121.5}]}),
    )
    .await;
    assert!(!is_error, "{r}");
    assert_eq!(r["estimate"], true);
    assert!(r["method"].is_string());
    assert_eq!(r["legs"][0]["minutes"], 18);
    assert_eq!(r["total"]["duration"], "PT18M");
}

#[sqlx::test(migrations = "../../migrations")]
async fn route_invalid_input(pool: PgPool) {
    let h = start(pool).await;
    let p = json!({"lat": 1.0, "lng": 1.0});
    for (args, path) in [
        (json!({"mode": "walk", "stops": [p]}), "stops"),
        (
            json!({"mode": "walk", "stops": vec![p.clone(); 26]}),
            "stops",
        ),
        (json!({"mode": "teleport", "stops": [p, p]}), "mode"),
        (
            json!({"mode": "walk", "stops": [p, {"lat": 120, "lng": 1}]}),
            "stops[1].lat",
        ),
    ] {
        let (is_error, body) = call(&h, "get_route", args).await;
        assert!(is_error);
        assert_eq!(body["error"], "invalid_input");
        assert_eq!(body["errors"][0]["path"], path, "{body}");
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn research_tool_descriptions(pool: PgPool) {
    let h = start(pool).await;
    assert!(h
        .tool("get_route")
        .await
        .description
        .unwrap()
        .contains("estimates"));
    assert!(h
        .tool("search_destinations")
        .await
        .description
        .unwrap()
        .contains("defaults"));
}
