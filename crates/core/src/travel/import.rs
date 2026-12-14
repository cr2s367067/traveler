use std::path::Path;

use redis::AsyncCommands;
use sqlx::PgPool;

use super::{Dataset, PgTravelRepository, SEARCH_PREFIX};
use crate::CoreError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportReport {
    pub destinations: usize,
    pub origin_defaults: usize,
}

/// Loads the curated dataset: validate all of it, replace both tables in one transaction,
/// then clear cached searches. An invalid file changes nothing.
pub async fn import(
    pool: &PgPool,
    redis_url: &str,
    path: &Path,
) -> Result<ImportReport, CoreError> {
    let text = std::fs::read_to_string(path).map_err(|source| CoreError::DatasetUnreadable {
        path: path.into(),
        source,
    })?;
    let value: serde_json::Value =
        serde_json::from_str(&text).map_err(|e| CoreError::InvalidDataset {
            errors: vec![crate::plans::FieldError {
                path: String::new(),
                message: format!("not valid JSON: {e}"),
            }],
        })?;
    let data = Dataset::parse(&value).map_err(|errors| CoreError::InvalidDataset { errors })?;
    PgTravelRepository::new(pool.clone())
        .replace_all(&data)
        .await?;
    clear_search_cache(redis_url).await;
    Ok(ImportReport {
        destinations: data.destinations.len(),
        origin_defaults: data.origin_defaults.len(),
    })
}

/// Deletes every `search:*` key. If Redis is down there is nothing cached to go stale.
async fn clear_search_cache(redis_url: &str) {
    let result: redis::RedisResult<usize> = async {
        let mut conn = redis::Client::open(redis_url)?
            .get_multiplexed_async_connection()
            .await?;
        let mut keys = Vec::new();
        {
            let mut iter = conn
                .scan_match::<_, String>(format!("{SEARCH_PREFIX}*"))
                .await?;
            while let Some(key) = iter.next_item().await {
                keys.push(key?);
            }
        }
        if !keys.is_empty() {
            conn.del::<_, ()>(&keys).await?;
        }
        Ok(keys.len())
    }
    .await;
    match result {
        Ok(n) => tracing::info!(cleared = n, "search cache cleared"),
        Err(e) => tracing::warn!(error = %e, "could not clear search cache"),
    }
}
