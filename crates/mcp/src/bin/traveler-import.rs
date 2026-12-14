//! Loads the curated travel dataset into PostgreSQL: the only writer of travel data.
//! Usage: traveler-import [--file data/travel.json]

use std::path::PathBuf;
use std::process::ExitCode;

use traveler_core::{plans, travel, CoreError};
use traveler_mcp::config::Config;

#[tokio::main]
async fn main() -> anyhow::Result<ExitCode> {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .with_writer(std::io::stderr)
        .init();

    let file = file_arg(std::env::args().skip(1))?;
    let config = Config::load(".".as_ref())?;
    let pool = plans::connect(&config.database_url).await?;
    match travel::import(&pool, &config.redis_url, &file).await {
        Ok(report) => {
            println!(
                "imported {} destinations and {} origin defaults from {}",
                report.destinations,
                report.origin_defaults,
                file.display()
            );
            Ok(ExitCode::SUCCESS)
        }
        Err(CoreError::InvalidDataset { errors }) => {
            eprintln!("{}: nothing imported. Fix these entries:", file.display());
            for e in errors {
                eprintln!("  {}: {}", e.path, e.message);
            }
            Ok(ExitCode::FAILURE)
        }
        Err(e) => Err(e.into()),
    }
}

fn file_arg(mut args: impl Iterator<Item = String>) -> anyhow::Result<PathBuf> {
    match (args.next().as_deref(), args.next()) {
        (None, _) => Ok("data/travel.json".into()),
        (Some("--file"), Some(path)) => Ok(path.into()),
        _ => anyhow::bail!("usage: traveler-import [--file PATH]"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(a: &[&str]) -> anyhow::Result<PathBuf> {
        file_arg(a.iter().map(|s| s.to_string()))
    }

    #[test]
    fn file_arg_default_and_flag() {
        assert_eq!(args(&[]).unwrap(), PathBuf::from("data/travel.json"));
        assert_eq!(
            args(&["--file", "x.json"]).unwrap(),
            PathBuf::from("x.json")
        );
        assert!(args(&["--file"]).is_err());
        assert!(args(&["x.json"]).is_err());
    }
}
