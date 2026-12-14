use anyhow::bail;
use rmcp::ServiceExt;
use traveler_mcp::{config::Config, http, state::AppState, tools::TravelerMcp};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Logs go to stderr: stdout carries the MCP protocol on stdio.
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .with_writer(std::io::stderr)
        .init();

    let transport = transport_arg(std::env::args().skip(1))?;
    let config = Config::load(".".as_ref())?;
    let state = AppState::build(&config).await?;
    let version = env!("CARGO_PKG_VERSION");

    if transport == "http" {
        let listener = tokio::net::TcpListener::bind(config.mcp_bind).await?;
        tracing::info!(version, addr = %config.mcp_bind, "traveler-mcp on http /mcp");
        http::serve(listener, TravelerMcp::from_state(&state)).await?;
    } else {
        tracing::info!(version, "traveler-mcp on stdio");
        TravelerMcp::from_state(&state)
            .serve(rmcp::transport::stdio())
            .await?
            .waiting()
            .await?;
    }
    Ok(())
}

/// `--transport stdio|http`, default stdio.
fn transport_arg(mut args: impl Iterator<Item = String>) -> anyhow::Result<String> {
    let mut transport = "stdio".to_owned();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--transport" => transport = args.next().unwrap_or_default(),
            other => {
                bail!("unknown argument {other:?}. Usage: traveler-mcp [--transport stdio|http]")
            }
        }
    }
    if transport != "stdio" && transport != "http" {
        bail!("--transport must be stdio or http, got {transport:?}");
    }
    Ok(transport)
}

#[cfg(test)]
mod tests {
    use super::transport_arg;

    fn parse(args: &[&str]) -> anyhow::Result<String> {
        transport_arg(args.iter().map(|s| s.to_string()))
    }

    #[test]
    fn transport_flag() {
        assert_eq!(parse(&[]).unwrap(), "stdio");
        assert_eq!(parse(&["--transport", "http"]).unwrap(), "http");
        assert!(parse(&["--transport", "sse"]).is_err());
        assert!(parse(&["--transport"]).is_err());
        assert!(parse(&["--port", "1"]).is_err());
    }
}
