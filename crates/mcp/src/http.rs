use rmcp::transport::streamable_http_server::{
    session::local::LocalSessionManager, StreamableHttpServerConfig, StreamableHttpService,
};
use tokio::net::TcpListener;

use crate::tools::TravelerMcp;

/// Serves MCP over streamable HTTP at `/mcp`. rmcp's default config only accepts
/// localhost Host headers, which keeps this local-only (spec clarification Q1).
pub async fn serve(listener: TcpListener, server: TravelerMcp) -> std::io::Result<()> {
    let service: StreamableHttpService<TravelerMcp, LocalSessionManager> =
        StreamableHttpService::new(
            move || Ok(server.clone()),
            Default::default(),
            StreamableHttpServerConfig::default(),
        );
    let router = axum::Router::new().nest_service("/mcp", service);
    axum::serve(listener, router)
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await
}
