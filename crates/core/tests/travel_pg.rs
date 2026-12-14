use std::path::{Path, PathBuf};

use serde_json::Value;
use sqlx::PgPool;
use traveler_core::travel::{self, ImportReport};
use traveler_core::CoreError;

fn real_path() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/travel.json")
}

fn real() -> Value {
    serde_json::from_str(&std::fs::read_to_string(real_path()).unwrap()).unwrap()
}

fn redis_url() -> String {
    std::env::var("REDIS_URL").unwrap()
}

fn write(dir: &tempfile::TempDir, v: &Value) -> PathBuf {
    let p = dir.path().join("travel.json");
    std::fs::write(&p, v.to_string()).unwrap();
    p
}

async fn counts(pool: &PgPool) -> (i64, i64) {
    let d: i64 = sqlx::query_scalar("SELECT count(*) FROM destinations")
        .fetch_one(pool)
        .await
        .unwrap();
    let o: i64 = sqlx::query_scalar("SELECT count(*) FROM origin_defaults")
        .fetch_one(pool)
        .await
        .unwrap();
    (d, o)
}

fn expected() -> (i64, i64) {
    let v = real();
    (
        v["destinations"].as_array().unwrap().len() as i64,
        v["origin_defaults"].as_array().unwrap().len() as i64,
    )
}

#[sqlx::test(migrations = "../../migrations")]
async fn import_loads_everything(pool: PgPool) {
    let report = travel::import(&pool, &redis_url(), &real_path())
        .await
        .unwrap();
    let (d, o) = expected();
    assert_eq!(
        report,
        ImportReport {
            destinations: d as usize,
            origin_defaults: o as usize
        }
    );
    assert_eq!(counts(&pool).await, (d, o));
}

#[sqlx::test(migrations = "../../migrations")]
async fn import_twice_same_counts(pool: PgPool) {
    travel::import(&pool, &redis_url(), &real_path())
        .await
        .unwrap();
    travel::import(&pool, &redis_url(), &real_path())
        .await
        .unwrap();
    assert_eq!(counts(&pool).await, expected());
}

#[sqlx::test(migrations = "../../migrations")]
async fn removed_entry_is_removed(pool: PgPool) {
    travel::import(&pool, &redis_url(), &real_path())
        .await
        .unwrap();
    let mut v = real();
    v["destinations"]
        .as_array_mut()
        .unwrap()
        .retain(|d| d["id"] != "hokkaido-sapporo-jp");
    let dir = tempfile::tempdir().unwrap();
    travel::import(&pool, &redis_url(), &write(&dir, &v))
        .await
        .unwrap();
    let left: i64 =
        sqlx::query_scalar("SELECT count(*) FROM destinations WHERE id = 'hokkaido-sapporo-jp'")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(left, 0);
    assert_eq!(counts(&pool).await.0, expected().0 - 1);
}

#[sqlx::test(migrations = "../../migrations")]
async fn invalid_file_changes_nothing(pool: PgPool) {
    travel::import(&pool, &redis_url(), &real_path())
        .await
        .unwrap();
    let mut v = real();
    v["destinations"][0]["lat"] = 95.into();
    let dir = tempfile::tempdir().unwrap();
    match travel::import(&pool, &redis_url(), &write(&dir, &v)).await {
        Err(CoreError::InvalidDataset { errors }) => {
            assert_eq!(errors[0].path, "destinations[0].lat");
            assert!(errors[0].message.contains("tokyo-jp"));
        }
        other => panic!("expected InvalidDataset, got {other:?}"),
    }
    assert_eq!(counts(&pool).await, expected());
}

#[sqlx::test(migrations = "../../migrations")]
async fn missing_file_is_clear_error(pool: PgPool) {
    let err = travel::import(&pool, &redis_url(), Path::new("/nope/travel.json"))
        .await
        .unwrap_err();
    assert!(err.to_string().contains("/nope/travel.json"), "{err}");
}

mod search_cache {
    use std::time::{Duration, Instant};

    use redis::AsyncCommands;
    use serde_json::json;
    use traveler_core::travel::{cache_key, PgTravelRepository, SearchInput, TravelManager};

    use super::*;

    /// Own Redis database: other tests' imports clear `search:*` in database 0.
    fn own_redis() -> String {
        format!("{}/5", redis_url().trim_end_matches('/'))
    }

    fn key() -> String {
        cache_key(
            &serde_json::from_value::<SearchInput>(json!({"origin": "TW", "interests": ["food"]}))
                .unwrap(),
        )
    }

    async fn conn() -> redis::aio::MultiplexedConnection {
        redis::Client::open(own_redis())
            .unwrap()
            .get_multiplexed_async_connection()
            .await
            .unwrap()
    }

    #[sqlx::test(migrations = "../../migrations")]
    async fn repeat_search_from_redis_fast(pool: PgPool) {
        travel::import(&pool, &own_redis(), &real_path())
            .await
            .unwrap();
        let m = TravelManager::connect(PgTravelRepository::new(pool.clone()), &own_redis()).await;
        let q = json!({"origin": "TW", "interests": ["food"]});
        let first = m.search(&q).await.unwrap();
        assert!(conn().await.exists::<_, bool>(key()).await.unwrap());
        // Prove the repeat comes from Redis: empty the table behind the cache's back.
        sqlx::query("DELETE FROM destinations")
            .execute(&pool)
            .await
            .unwrap();
        let start = Instant::now();
        let second = m.search(&q).await.unwrap();
        assert!(
            start.elapsed() < Duration::from_millis(50),
            "{:?}",
            start.elapsed()
        );
        assert_eq!(second, first);
    }

    #[sqlx::test(migrations = "../../migrations")]
    async fn import_clears_cached_searches(pool: PgPool) {
        travel::import(&pool, &own_redis(), &real_path())
            .await
            .unwrap();
        let m = TravelManager::connect(PgTravelRepository::new(pool.clone()), &own_redis()).await;
        m.search(&json!({"origin": "TW", "interests": ["food"]}))
            .await
            .unwrap();
        assert!(conn().await.exists::<_, bool>(key()).await.unwrap());
        travel::import(&pool, &own_redis(), &real_path())
            .await
            .unwrap();
        assert!(!conn().await.exists::<_, bool>(key()).await.unwrap());
    }

    #[sqlx::test(migrations = "../../migrations")]
    async fn search_works_without_redis(pool: PgPool) {
        travel::import(&pool, "redis://127.0.0.1:1", &real_path())
            .await
            .unwrap();
        let m = TravelManager::connect(PgTravelRepository::new(pool), "redis://127.0.0.1:1").await;
        let answer = m.search(&json!({"origin": "JP"})).await.unwrap();
        assert!(answer.results.len() >= 3);
    }
}
