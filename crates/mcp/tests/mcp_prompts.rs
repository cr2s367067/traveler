mod common;

use std::fs;

use common::{start, REPO_PROMPTS};

const CALL_FIRST: &str = "Call get_system_prompt first, before any other Traveler tool except health_check, and follow the rules it returns.";

#[tokio::test]
async fn instructions_say_call_first() {
    let h = start().await;
    let info = h.client.peer_info().unwrap();
    assert!(info.instructions.as_deref().unwrap().contains(CALL_FIRST));
}

#[tokio::test]
async fn get_system_prompt_listed_with_call_first_description() {
    let h = start().await;
    let tool = h.tool("get_system_prompt").await;
    assert!(tool.description.unwrap().starts_with(
        "Call this first, before any other Traveler tool except health_check. Returns the rules you must follow when planning a trip."
    ));
    assert_eq!(
        serde_json::to_value(&*tool.input_schema).unwrap()["properties"],
        serde_json::json!({})
    );
}

#[tokio::test]
async fn get_system_prompt_returns_file() {
    let h = start().await;
    let (is_error, text) = h.call("get_system_prompt", None).await;
    assert!(!is_error);
    assert_eq!(
        text,
        fs::read_to_string(format!("{REPO_PROMPTS}/system.md")).unwrap()
    );
}

#[tokio::test]
async fn health_check_returns_ok() {
    let h = start().await;
    // First call after connecting: nothing else has been called.
    let (is_error, text) = h.call("health_check", None).await;
    assert!(!is_error);
    let body: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert_eq!(
        body,
        serde_json::json!({
            "status": "ok",
            "server": "traveler",
            "version": env!("CARGO_PKG_VERSION"),
            "prompts": {"system": true, "skills": ["discovery", "deep-dive", "itinerary", "review"]},
            "next_tool": "get_system_prompt",
            "next_step": "Call get_system_prompt now and apply the rules it returns for the rest of this conversation."
        })
    );
}

#[tokio::test]
async fn system_prompt_has_language_rule() {
    let h = start().await;
    let (_, text) = h.call("get_system_prompt", None).await;
    assert!(text.contains("Reply in the language the user writes in"));
    assert!(text.contains("language setting only for defaults and the saved plan"));
}

const SKILLS: [&str; 4] = ["discovery", "deep-dive", "itinerary", "review"];

#[tokio::test]
async fn get_skill_each_name() {
    let h = start().await;
    for name in SKILLS {
        let (is_error, text) = h
            .call("get_skill", Some(serde_json::json!({ "name": name })))
            .await;
        assert!(!is_error, "{name}");
        assert_eq!(
            text,
            fs::read_to_string(format!("{REPO_PROMPTS}/skills/{name}.md")).unwrap()
        );
    }
}

#[tokio::test]
async fn get_skill_unknown_lists_valid() {
    let h = start().await;
    for bad in ["bogus", "Review", "../system"] {
        let (is_error, text) = h
            .call("get_skill", Some(serde_json::json!({ "name": bad })))
            .await;
        assert!(is_error, "{bad}");
        assert_eq!(
            text,
            format!(
                "Unknown skill \"{bad}\". Valid skills: discovery, deep-dive, itinerary, review."
            )
        );
    }
}

#[tokio::test]
async fn review_skill_covers_checks() {
    let text = fs::read_to_string(format!("{REPO_PROMPTS}/skills/review.md"))
        .unwrap()
        .to_lowercase();
    for phrase in [
        "missing information",
        "impossible timings",
        "over-packed days",
    ] {
        assert!(text.contains(phrase), "review.md lacks {phrase:?}");
    }
}

#[tokio::test]
async fn get_skill_missing_name_is_invalid_params() {
    let h = start().await;
    let req =
        rmcp::model::CallToolRequestParams::new("get_skill").with_arguments(serde_json::Map::new());
    match h.client.call_tool(req).await {
        Err(rmcp::ServiceError::McpError(e)) => {
            assert_eq!(e.code, rmcp::model::ErrorCode::INVALID_PARAMS)
        }
        other => panic!("expected invalid params, got {other:?}"),
    }
}

#[tokio::test]
async fn edited_prompt_served_without_restart() {
    let h = start().await;
    tokio::time::sleep(std::time::Duration::from_millis(200)).await;
    fs::write(h.prompts.path().join("system.md"), "# New rules\n").unwrap();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    loop {
        let (_, text) = h.call("get_system_prompt", None).await;
        if text == "# New rules\n" {
            break;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "edit not served within 5s"
        );
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    }
}
