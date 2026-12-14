#![allow(dead_code)] // each test file uses a different part

use std::path::Path;

use rmcp::service::RunningService;
use rmcp::{RoleClient, ServiceExt};
use tempfile::TempDir;
use traveler_mcp::{config::Config, state::AppState, tools::TravelerMcp};

pub const REPO_PROMPTS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../prompts");

pub struct Harness {
    pub client: RunningService<RoleClient, ()>,
    pub prompts: TempDir,
    pub state: AppState,
}

/// Copies the repo's prompts into a temp dir so tests can edit them freely.
pub fn copy_prompts() -> TempDir {
    let dir = tempfile::tempdir().unwrap();
    copy_dir(Path::new(REPO_PROMPTS), dir.path());
    dir
}

fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_dir(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), target).unwrap();
        }
    }
}

pub const SITE: &str = "http://127.0.0.1:5173";

fn test_config(prompts: &TempDir) -> Config {
    Config {
        prompts_dir: prompts.path().into(),
        site_url: SITE.into(),
        ..Config::default()
    }
}

/// Starts TravelerMcp on a temp prompts copy and connects a client over an in-memory pipe.
pub async fn start() -> Harness {
    let prompts = copy_prompts();
    let state = AppState::build(&test_config(&prompts)).await.unwrap();
    connect(prompts, state).await
}

/// Like `start`, but on the given database (a fresh one from `#[sqlx::test]`).
pub async fn start_with_pool(pool: sqlx::PgPool) -> Harness {
    let prompts = copy_prompts();
    let state = AppState::with_pool(&test_config(&prompts), pool)
        .await
        .unwrap();
    connect(prompts, state).await
}

async fn connect(prompts: TempDir, state: AppState) -> Harness {
    let (server_io, client_io) = tokio::io::duplex(64 * 1024);
    let server = TravelerMcp::from_state(&state);
    tokio::spawn(async move {
        let server = server.serve(server_io).await?;
        server.waiting().await?;
        anyhow::Ok(())
    });
    let client = ().serve(client_io).await.unwrap();
    Harness {
        client,
        prompts,
        state,
    }
}

impl Harness {
    /// Calls a tool and returns (is_error, the single text item).
    pub async fn call(
        &self,
        name: &'static str,
        args: Option<serde_json::Value>,
    ) -> (bool, String) {
        let mut req = rmcp::model::CallToolRequestParams::new(name);
        if let Some(serde_json::Value::Object(map)) = args {
            req = req.with_arguments(map);
        }
        let res = self.client.call_tool(req).await.unwrap();
        assert_eq!(res.content.len(), 1, "expected one content item");
        let text = res.content[0].as_text().unwrap().text.clone();
        (res.is_error.unwrap_or(false), text)
    }

    pub async fn tool(&self, name: &str) -> rmcp::model::Tool {
        let tools = self.client.list_all_tools().await.unwrap();
        tools.into_iter().find(|t| t.name == name).unwrap()
    }
}
