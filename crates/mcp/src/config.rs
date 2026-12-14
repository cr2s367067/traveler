// figment::Error is large by design, and Jail closures must return it.
#![allow(clippy::result_large_err)]

use std::collections::BTreeMap;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};

use figment::providers::{Env, Serialized};
use figment::value::Value;
use figment::Figment;
use serde::{Deserialize, Serialize};

/// Lowercase: figment lowercases env keys before matching.
const KEYS: [&str; 6] = [
    "prompts_dir",
    "mcp_bind",
    "prompts_poll",
    "database_url",
    "redis_url",
    "site_url",
];

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Config {
    pub prompts_dir: PathBuf,
    pub mcp_bind: SocketAddr,
    #[serde(deserialize_with = "flag")]
    pub prompts_poll: bool,
    pub database_url: String,
    pub redis_url: String,
    /// Base address of the local site; plan links are `<site_url>/plans/<id>`.
    pub site_url: String,
}

/// Accepts `true`/`false` and `1`/`0`, since research.md and Compose use `PROMPTS_POLL=1`.
fn flag<'de, D: serde::Deserializer<'de>>(d: D) -> Result<bool, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Flag {
        Bool(bool),
        Num(u8),
    }
    match Flag::deserialize(d)? {
        Flag::Bool(b) => Ok(b),
        Flag::Num(0) => Ok(false),
        Flag::Num(1) => Ok(true),
        Flag::Num(n) => Err(serde::de::Error::custom(format!(
            "PROMPTS_POLL must be true, false, 1 or 0, got {n}"
        ))),
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            prompts_dir: "./prompts".into(),
            mcp_bind: SocketAddr::from(([127, 0, 0, 1], 8090)),
            prompts_poll: false,
            database_url: "postgres://traveler:traveler@127.0.0.1:5432/traveler".into(),
            redis_url: "redis://127.0.0.1:6379".into(),
            site_url: "http://127.0.0.1:5173".into(),
        }
    }
}

impl Config {
    /// Defaults, then `<dir>/.env`, then process environment (highest).
    pub fn load(dir: &Path) -> figment::Result<Self> {
        Figment::from(Serialized::defaults(Config::default()))
            .merge(Serialized::defaults(dotenv(&dir.join(".env"))))
            .merge(Env::raw().only(&KEYS))
            .extract()
    }
}

/// Reads `.env` without touching the process environment. A missing file is fine.
fn dotenv(path: &Path) -> BTreeMap<String, Value> {
    let Ok(iter) = dotenvy::from_path_iter(path) else {
        return BTreeMap::new();
    };
    iter.filter_map(Result::ok)
        .map(|(k, v)| (k.to_lowercase(), v))
        .filter(|(k, _)| KEYS.contains(&k.as_str()))
        .map(|(k, v)| (k, v.parse().expect("infallible")))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use figment::Jail;

    #[test]
    fn defaults_with_nothing_set() {
        Jail::expect_with(|jail| {
            // .cargo/config.toml sets some of these for tests; Jail restores them afterwards.
            jail.clear_env();
            let c = Config::load(jail.directory())?;
            assert_eq!(c, Config::default());
            assert_eq!(c.site_url, "http://127.0.0.1:5173");
            Ok(())
        });
    }

    #[test]
    fn reads_dotenv_at_root() {
        Jail::expect_with(|jail| {
            jail.create_file(
                ".env",
                "PROMPTS_DIR=/srv/prompts\nMCP_BIND=0.0.0.0:9000\nPROMPTS_POLL=true\nOTHER=x\n",
            )?;
            let c = Config::load(jail.directory())?;
            assert_eq!(c.prompts_dir, PathBuf::from("/srv/prompts"));
            assert_eq!(c.mcp_bind.to_string(), "0.0.0.0:9000");
            assert!(c.prompts_poll);
            Ok(())
        });
    }

    #[test]
    fn env_overrides_dotenv() {
        Jail::expect_with(|jail| {
            jail.create_file(".env", "MCP_BIND=0.0.0.0:9000\n")?;
            jail.set_env("MCP_BIND", "127.0.0.1:7000");
            assert_eq!(
                Config::load(jail.directory())?.mcp_bind.to_string(),
                "127.0.0.1:7000"
            );
            Ok(())
        });
    }

    #[test]
    fn poll_accepts_bool_or_digit() {
        for (v, want) in [("1", true), ("true", true), ("0", false), ("false", false)] {
            Jail::expect_with(|jail| {
                jail.set_env("PROMPTS_POLL", v);
                assert_eq!(Config::load(jail.directory())?.prompts_poll, want, "{v}");
                Ok(())
            });
        }
        Jail::expect_with(|jail| {
            jail.set_env("PROMPTS_POLL", "2");
            assert!(Config::load(jail.directory()).is_err());
            Ok(())
        });
    }
}
