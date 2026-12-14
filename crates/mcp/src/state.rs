use std::sync::Arc;

use anyhow::Context;
use traveler_core::plans::{self, CachedPlanRepository, PgPlanRepository, PlanManager};
use traveler_core::prompts::{FsPromptStore, PromptManager};
use traveler_core::travel::{PgTravelRepository, TravelManager};
use traveler_core::watch::{self, WatchGuard};

use crate::config::Config;

/// The one factory that wires store → manager. Everything else gets its parts from here.
pub struct AppState {
    pub prompts: Arc<PromptManager>,
    pub plans: Arc<PlanManager>,
    pub travel: Arc<TravelManager>,
    /// Prompt reload stops when this is dropped, so keep AppState alive while serving.
    _watcher: WatchGuard,
}

impl AppState {
    pub async fn build(config: &Config) -> anyhow::Result<Self> {
        // Prompts first, so a missing prompt file is reported even when the database is down.
        let prompts = load_prompts(config).await?;
        let pool = plans::connect(&config.database_url)
            .await
            .with_context(|| format!("connecting to PostgreSQL at {}", config.database_url))?;
        Self::assemble(config, prompts, pool).await
    }

    /// Same as `build`, on an existing pool (tests pass a fresh database).
    pub async fn with_pool(config: &Config, pool: sqlx::PgPool) -> anyhow::Result<Self> {
        let prompts = load_prompts(config).await?;
        plans::migrate(&pool).await.context("applying migrations")?;
        Self::assemble(config, prompts, pool).await
    }

    async fn assemble(
        config: &Config,
        prompts: Arc<PromptManager>,
        pool: sqlx::PgPool,
    ) -> anyhow::Result<Self> {
        let travel = Arc::new(
            TravelManager::connect(PgTravelRepository::new(pool.clone()), &config.redis_url).await,
        );
        let repo =
            CachedPlanRepository::connect(PgPlanRepository::new(pool), &config.redis_url).await;
        let plans = Arc::new(PlanManager::new(Arc::new(repo), &config.site_url));
        let watcher = watch::spawn(
            config.prompts_dir.clone(),
            prompts.clone(),
            config.prompts_poll,
        )
        .context("starting the prompts watcher")?;
        Ok(Self {
            prompts,
            plans,
            travel,
            _watcher: watcher,
        })
    }
}

async fn load_prompts(config: &Config) -> anyhow::Result<Arc<PromptManager>> {
    {
        let store = Arc::new(FsPromptStore::new(&config.prompts_dir));
        let prompts = PromptManager::load(store)
            .await
            .with_context(|| format!("loading prompts from {}", config.prompts_dir.display()))?;
        Ok(Arc::new(prompts))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn build_fails_on_missing_prompt() {
        let dir = tempfile::tempdir().unwrap();
        let config = Config {
            prompts_dir: dir.path().into(),
            ..Config::default()
        };
        let err = AppState::build(&config).await.err().unwrap();
        assert!(format!("{err:#}").contains("system.md"), "{err:#}");
    }

    #[tokio::test]
    async fn build_loads_repo_prompts() {
        let config = Config {
            prompts_dir: concat!(env!("CARGO_MANIFEST_DIR"), "/../../prompts").into(),
            ..Config::default()
        };
        AppState::build(&config).await.unwrap();
    }
}
