mod common;

use rmcp::model::CallToolRequestParams;
use rmcp::transport::StreamableHttpClientTransport;
use rmcp::ServiceExt;
use traveler_mcp::{config::Config, http, state::AppState, tools::TravelerMcp};

#[tokio::test]
async fn http_transport_binds_localhost() {
    let prompts = common::copy_prompts();
    let config = Config {
        prompts_dir: prompts.path().into(),
        ..Config::default()
    };
    let state = AppState::build(&config).await.unwrap();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    assert!(addr.ip().is_loopback());
    let server = tokio::spawn(http::serve(listener, TravelerMcp::from_state(&state)));

    let transport = StreamableHttpClientTransport::from_uri(format!("http://{addr}/mcp"));
    let client = ().serve(transport).await.unwrap();

    let res = client
        .call_tool(CallToolRequestParams::new("health_check"))
        .await
        .unwrap();
    let body: serde_json::Value =
        serde_json::from_str(&res.content[0].as_text().unwrap().text).unwrap();
    assert_eq!(body["status"], "ok");

    let mut names: Vec<_> = client
        .list_all_tools()
        .await
        .unwrap()
        .into_iter()
        .map(|t| t.name.to_string())
        .collect();
    names.sort();
    assert_eq!(
        names,
        [
            "get_destination_details",
            "get_plan",
            "get_route",
            "get_skill",
            "get_system_prompt",
            "health_check",
            "list_plans",
            "save_plan",
            "search_destinations",
            "update_plan"
        ]
    );

    client.cancel().await.unwrap();
    server.abort();
}
