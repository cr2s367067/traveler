mod common;

use serde_json::{json, Value};
use sqlx::PgPool;

use common::{start_with_pool, Harness, SITE};

fn plan(title: &str) -> Value {
    json!({
        "title": title, "travelers": 2, "origin": "JP", "language": "ja",
        "summary": {"cost_estimate": {"amount": 1200.5, "currency": "USD"}, "travel_time": "PT3H", "notes": []},
        "days": [{"index": 1, "stops": [
            {"name": "Fushimi Inari", "type": "sightseeing", "lat": 34.967, "lng": 135.772},
            {"name": "Ramen", "type": "food", "lat": 34.98, "lng": 135.76, "notes": "late lunch"}
        ]}]
    })
}

async fn call(h: &Harness, tool: &'static str, args: Value) -> (bool, Value) {
    let (is_error, text) = h.call(tool, Some(args)).await;
    (is_error, serde_json::from_str(&text).unwrap())
}

async fn save(h: &Harness, title: &str) -> String {
    let (is_error, body) = call(h, "save_plan", json!({ "plan": plan(title) })).await;
    assert!(!is_error, "{body}");
    body["plan_id"].as_str().unwrap().to_owned()
}

// US1

#[sqlx::test(migrations = "../../migrations")]
async fn save_plan_returns_id_and_url(pool: PgPool) {
    let h = start_with_pool(pool).await;
    let (is_error, body) = call(&h, "save_plan", json!({ "plan": plan("Kyoto") })).await;
    assert!(!is_error, "{body}");
    let id = body["plan_id"].as_str().unwrap();
    uuid::Uuid::parse_str(id).unwrap();
    assert_eq!(body["url"], format!("{SITE}/plans/{id}"));
    let (_, got) = call(&h, "get_plan", json!({ "plan_id": id })).await;
    for key in [
        "title",
        "travelers",
        "origin",
        "language",
        "summary",
        "days",
    ] {
        assert_eq!(got[key], plan("Kyoto")[key], "{key}");
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn save_twice_two_ids(pool: PgPool) {
    let h = start_with_pool(pool).await;
    assert_ne!(save(&h, "Same").await, save(&h, "Same").await);
}

// US2

#[sqlx::test(migrations = "../../migrations")]
async fn save_invalid_lists_every_error(pool: PgPool) {
    let h = start_with_pool(pool).await;
    let mut bad = plan("x");
    bad["title"] = json!("");
    bad["days"][0]["stops"][0]["lat"] = json!(120);
    bad["days"][0]["stops"][1]
        .as_object_mut()
        .unwrap()
        .remove("lng");
    let (is_error, body) = call(&h, "save_plan", json!({ "plan": bad })).await;
    assert!(is_error);
    assert_eq!(body["error"], "invalid_plan");
    assert_eq!(
        body["message"],
        "Plan not saved. Fix these fields and resubmit."
    );
    let mut paths: Vec<_> = body["errors"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["path"].as_str().unwrap())
        .collect();
    paths.sort();
    assert_eq!(
        paths,
        ["days[0].stops[0].lat", "days[0].stops[1].lng", "title"]
    );
    let (_, list) = call(&h, "list_plans", json!({})).await;
    assert_eq!(list["items"], json!([]), "nothing stored");
}

#[sqlx::test(migrations = "../../migrations")]
async fn fix_and_resubmit_succeeds(pool: PgPool) {
    let h = start_with_pool(pool).await;
    let mut bad = plan("Fix me");
    bad["days"][0]["stops"][0]["lat"] = json!(120);
    let (is_error, _) = call(&h, "save_plan", json!({ "plan": bad.clone() })).await;
    assert!(is_error);
    bad["days"][0]["stops"][0]["lat"] = json!(34.967);
    let (is_error, body) = call(&h, "save_plan", json!({ "plan": bad })).await;
    assert!(!is_error, "{body}");
}

#[sqlx::test(migrations = "../../migrations")]
async fn wrong_shape_names_path(pool: PgPool) {
    let h = start_with_pool(pool).await;
    let (is_error, body) = call(&h, "save_plan", json!({ "plan": [1, 2] })).await;
    assert!(is_error);
    assert_eq!(body["errors"][0]["path"], "");
    let mut bad = plan("x");
    bad["days"] = json!("monday");
    let (_, body) = call(&h, "save_plan", json!({ "plan": bad })).await;
    assert_eq!(body["errors"][0]["path"], "days");
}

#[sqlx::test(migrations = "../../migrations")]
async fn save_plan_description_says_resubmit(pool: PgPool) {
    let h = start_with_pool(pool).await;
    let d = h.tool("save_plan").await.description.unwrap();
    assert!(d.starts_with("Saves a finished trip plan and returns its id and link. If it fails, read the errors, fix the named fields and resubmit."));
}

// US3

#[sqlx::test(migrations = "../../migrations")]
async fn get_plan_returns_saved(pool: PgPool) {
    let h = start_with_pool(pool).await;
    let id = save(&h, "Get me").await;
    let (is_error, got) = call(&h, "get_plan", json!({ "plan_id": id })).await;
    assert!(!is_error);
    assert_eq!(got["id"], id);
    assert_eq!(got["schema_version"], 1);
    assert!(got["created_at"].is_string() && got["updated_at"].is_string());
}

#[sqlx::test(migrations = "../../migrations")]
async fn update_then_get_is_fresh(pool: PgPool) {
    let h = start_with_pool(pool).await;
    let id = save(&h, "Before").await;
    let (_, before) = call(&h, "get_plan", json!({ "plan_id": id })).await; // now cached
    let (is_error, body) = call(
        &h,
        "update_plan",
        json!({ "plan_id": id, "changes": {"title": "After"} }),
    )
    .await;
    assert!(!is_error, "{body}");
    assert_eq!(body["plan_id"], id);
    assert_eq!(body["url"], format!("{SITE}/plans/{id}"));
    let (_, after) = call(&h, "get_plan", json!({ "plan_id": id })).await;
    assert_eq!(after["title"], "After");
    assert_eq!(after["days"], before["days"]);
    assert!(after["updated_at"].as_str() > before["updated_at"].as_str());
}

#[sqlx::test(migrations = "../../migrations")]
async fn update_invalid_changes_nothing(pool: PgPool) {
    let h = start_with_pool(pool).await;
    let id = save(&h, "Keep").await;
    let (is_error, body) = call(
        &h,
        "update_plan",
        json!({ "plan_id": id, "changes": {"travelers": 0} }),
    )
    .await;
    assert!(is_error);
    assert_eq!(body["errors"][0]["path"], "travelers");
    let (_, got) = call(&h, "get_plan", json!({ "plan_id": id })).await;
    assert_eq!(got["travelers"], 2);
}

#[sqlx::test(migrations = "../../migrations")]
async fn unknown_id_not_found(pool: PgPool) {
    let h = start_with_pool(pool).await;
    for id in [uuid::Uuid::new_v4().to_string(), "nope".into()] {
        let (is_error, body) = call(&h, "get_plan", json!({ "plan_id": id })).await;
        assert!(is_error);
        assert_eq!(body["error"], "not_found");
        assert_eq!(body["message"], format!("No plan with id \"{id}\"."));
        let (is_error, body) =
            call(&h, "update_plan", json!({ "plan_id": id, "changes": {} })).await;
        assert!(is_error);
        assert_eq!(body["error"], "not_found");
    }
}

// US4

#[sqlx::test(migrations = "../../migrations")]
async fn list_newest_first(pool: PgPool) {
    let h = start_with_pool(pool).await;
    let a = save(&h, "A").await;
    let b = save(&h, "B").await;
    let c = save(&h, "C").await;
    call(
        &h,
        "update_plan",
        json!({ "plan_id": a, "changes": {"title": "A2"} }),
    )
    .await;
    let (is_error, body) = call(&h, "list_plans", json!({})).await;
    assert!(!is_error);
    let ids: Vec<_> = body["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["id"].as_str().unwrap())
        .collect();
    assert_eq!(ids, [a.as_str(), c.as_str(), b.as_str()]);
    let first = &body["items"][0];
    for key in ["title", "origin", "start_date", "end_date", "updated_at"] {
        assert!(first.get(key).is_some(), "{key}");
    }
    assert_eq!(body["next_cursor"], Value::Null);
}

#[sqlx::test(migrations = "../../migrations")]
async fn list_pages_without_gaps(pool: PgPool) {
    let h = start_with_pool(pool).await;
    for i in 0..5 {
        save(&h, &format!("P{i}")).await;
    }
    let mut seen = Vec::new();
    let mut args = json!({ "limit": 2 });
    loop {
        let (_, body) = call(&h, "list_plans", args.clone()).await;
        let items = body["items"].as_array().unwrap();
        assert!(items.len() <= 2);
        seen.extend(items.iter().map(|p| p["id"].as_str().unwrap().to_owned()));
        match body["next_cursor"].as_str() {
            Some(c) => args = json!({ "limit": 2, "cursor": c }),
            None => break,
        }
    }
    seen.dedup();
    assert_eq!(seen.len(), 5);
}

#[sqlx::test(migrations = "../../migrations")]
async fn list_empty(pool: PgPool) {
    let h = start_with_pool(pool).await;
    let (is_error, body) = call(&h, "list_plans", json!({})).await;
    assert!(!is_error);
    assert_eq!(body, json!({"items": [], "next_cursor": null}));
}

#[sqlx::test(migrations = "../../migrations")]
async fn bad_cursor(pool: PgPool) {
    let h = start_with_pool(pool).await;
    let (is_error, body) = call(&h, "list_plans", json!({ "cursor": "garbage" })).await;
    assert!(is_error);
    assert_eq!(body["error"], "invalid_cursor");
}
