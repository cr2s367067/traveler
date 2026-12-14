use std::time::Duration;

use async_trait::async_trait;
use redis::aio::{ConnectionManager, ConnectionManagerConfig};
use redis::AsyncCommands;
use uuid::Uuid;

use super::{Cursor, Plan, PlanInput, PlanPage, PlanRepository};
use crate::CoreError;

const TTL_SECS: u64 = 600;
const TIMEOUT: Duration = Duration::from_millis(500);

/// Read-through Redis cache in front of a plan repository (constitution V).
/// Redis is optional: any Redis error is logged and the call goes to the inner repository.
pub struct CachedPlanRepository<R> {
    inner: R,
    redis: Option<ConnectionManager>,
}

impl<R: PlanRepository> CachedPlanRepository<R> {
    /// Never fails: if Redis can't be reached, the cache is simply off.
    pub async fn connect(inner: R, redis_url: &str) -> Self {
        Self {
            inner,
            redis: redis_connect(redis_url, "plan").await,
        }
    }

    async fn cached(&self, id: Uuid) -> Option<Plan> {
        let mut conn = self.redis.clone()?;
        match conn.get::<_, Option<String>>(key(id)).await {
            Ok(hit) => hit.and_then(|json| serde_json::from_str(&json).ok()),
            Err(e) => {
                tracing::warn!(error = %e, "redis get failed; reading PostgreSQL");
                None
            }
        }
    }

    async fn store(&self, plan: &Plan) {
        if let Some(mut conn) = self.redis.clone() {
            let json = serde_json::to_string(plan).expect("plan is JSON");
            if let Err(e) = conn.set_ex::<_, _, ()>(key(plan.id), json, TTL_SECS).await {
                tracing::warn!(error = %e, "redis set failed");
            }
        }
    }

    async fn forget(&self, id: Uuid) {
        if let Some(mut conn) = self.redis.clone() {
            if let Err(e) = conn.del::<_, ()>(key(id)).await {
                // shortcut: a failed DEL can leave a stale copy for up to TTL_SECS; fine for one local user.
                tracing::warn!(error = %e, "redis del failed; cached plan may be stale until it expires");
            }
        }
    }
}

/// Connects with short timeouts. `None` (logged) when Redis can't be reached: the cache is off.
pub(crate) async fn redis_connect(redis_url: &str, cache: &str) -> Option<ConnectionManager> {
    let config = ConnectionManagerConfig::new()
        .set_connection_timeout(Some(TIMEOUT))
        .set_response_timeout(Some(TIMEOUT))
        .set_number_of_retries(1);
    let result = match redis::Client::open(redis_url) {
        Ok(client) => ConnectionManager::new_with_config(client, config).await,
        Err(e) => Err(e),
    };
    result
        .inspect_err(|e| tracing::warn!(error = %e, "redis unavailable; {cache} cache off"))
        .ok()
}

fn key(id: Uuid) -> String {
    format!("plan:{id}")
}

#[async_trait]
impl<R: PlanRepository> PlanRepository for CachedPlanRepository<R> {
    async fn insert(&self, input: &PlanInput) -> Result<Plan, CoreError> {
        self.inner.insert(input).await
    }

    async fn get(&self, id: Uuid) -> Result<Option<Plan>, CoreError> {
        if let Some(plan) = self.cached(id).await {
            return Ok(Some(plan));
        }
        let plan = self.inner.get(id).await?;
        if let Some(plan) = &plan {
            self.store(plan).await;
        }
        Ok(plan)
    }

    async fn update(&self, id: Uuid, input: &PlanInput) -> Result<Option<Plan>, CoreError> {
        let plan = self.inner.update(id, input).await?;
        self.forget(id).await;
        Ok(plan)
    }

    async fn list(&self, limit: u32, after: Option<Cursor>) -> Result<PlanPage, CoreError> {
        self.inner.list(limit, after).await
    }
}
