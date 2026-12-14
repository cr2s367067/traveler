use serde_json::json;
use sqlx::PgPool;
use traveler_core::plans::{validate, PgPlanRepository, PlanInput, PlanRepository};

fn input(title: &str) -> PlanInput {
    validate(&json!({
        "title": title, "travelers": 1, "origin": "TW", "language": "zh-TW",
        "days": [{"index": 1, "stops": [{"name": "Taipei 101", "type": "sightseeing", "lat": 25.03, "lng": 121.56}]}]
    }))
    .unwrap()
}

#[sqlx::test(migrations = "../../migrations")]
async fn insert_then_get_round_trips(pool: PgPool) {
    let repo = PgPlanRepository::new(pool);
    let saved = repo.insert(&input("Taipei")).await.unwrap();
    assert_eq!(saved.schema_version, 1);
    let got = repo.get(saved.id).await.unwrap().unwrap();
    assert_eq!(got, saved);
    assert_eq!(got.input, input("Taipei"));
}

#[sqlx::test(migrations = "../../migrations")]
async fn get_unknown_is_none(pool: PgPool) {
    let repo = PgPlanRepository::new(pool);
    assert!(repo.get(uuid::Uuid::new_v4()).await.unwrap().is_none());
}

#[sqlx::test(migrations = "../../migrations")]
async fn update_changes_data_and_time(pool: PgPool) {
    let repo = PgPlanRepository::new(pool);
    let saved = repo.insert(&input("Old")).await.unwrap();
    let updated = repo.update(saved.id, &input("New")).await.unwrap().unwrap();
    assert_eq!(updated.id, saved.id);
    assert_eq!(updated.input.title, "New");
    assert_eq!(updated.created_at, saved.created_at);
    assert!(updated.updated_at > saved.updated_at);
    assert_eq!(repo.get(saved.id).await.unwrap().unwrap(), updated);
    assert!(repo
        .update(uuid::Uuid::new_v4(), &input("x"))
        .await
        .unwrap()
        .is_none());
}

#[sqlx::test(migrations = "../../migrations")]
async fn list_newest_first_and_pages(pool: PgPool) {
    let repo = PgPlanRepository::new(pool);
    let mut ids = Vec::new();
    for i in 0..5 {
        ids.push(repo.insert(&input(&format!("P{i}"))).await.unwrap().id);
    }
    // Touch the oldest so it becomes the newest.
    repo.update(ids[0], &input("P0 again")).await.unwrap();

    let all = repo.list(100, None).await.unwrap();
    assert_eq!(all.items.len(), 5);
    assert_eq!(all.items[0].id, ids[0]);
    assert!(all.next_cursor.is_none());

    let mut seen = Vec::new();
    let mut cursor = None;
    loop {
        let page = repo.list(2, cursor).await.unwrap();
        assert!(page.items.len() <= 2);
        seen.extend(page.items.iter().map(|p| p.id));
        match page.next_cursor {
            Some(c) => cursor = Some(c.parse().unwrap()),
            None => break,
        }
    }
    assert_eq!(seen, all.items.iter().map(|p| p.id).collect::<Vec<_>>());
}

#[sqlx::test(migrations = "../../migrations")]
async fn list_empty(pool: PgPool) {
    let page = PgPlanRepository::new(pool).list(20, None).await.unwrap();
    assert!(page.items.is_empty());
    assert!(page.next_cursor.is_none());
}

mod cache {
    use std::time::{Duration, Instant};

    use redis::AsyncCommands;
    use traveler_core::plans::CachedPlanRepository;

    use super::*;

    fn redis_url() -> String {
        std::env::var("REDIS_URL").unwrap()
    }

    #[sqlx::test(migrations = "../../migrations")]
    async fn second_get_from_redis_fast(pool: PgPool) {
        let repo =
            CachedPlanRepository::connect(PgPlanRepository::new(pool.clone()), &redis_url()).await;
        let saved = repo.insert(&input("Cached")).await.unwrap();
        repo.get(saved.id).await.unwrap(); // fills the cache
                                           // Prove the next read comes from Redis: change the row behind the cache's back.
        sqlx::query(
            "UPDATE plans SET data = jsonb_set(data, '{title}', '\"Changed\"') WHERE id = $1",
        )
        .bind(saved.id)
        .execute(&pool)
        .await
        .unwrap();
        let start = Instant::now();
        let got = repo.get(saved.id).await.unwrap().unwrap();
        assert!(
            start.elapsed() < Duration::from_millis(50),
            "{:?}",
            start.elapsed()
        );
        assert_eq!(got.input.title, "Cached");
    }

    #[sqlx::test(migrations = "../../migrations")]
    async fn update_deletes_cache_key(pool: PgPool) {
        let repo = CachedPlanRepository::connect(PgPlanRepository::new(pool), &redis_url()).await;
        let saved = repo.insert(&input("Old")).await.unwrap();
        repo.get(saved.id).await.unwrap();
        let mut conn = redis::Client::open(redis_url())
            .unwrap()
            .get_multiplexed_async_connection()
            .await
            .unwrap();
        let key = format!("plan:{}", saved.id);
        assert!(conn.exists::<_, bool>(&key).await.unwrap());
        repo.update(saved.id, &input("New")).await.unwrap();
        assert!(!conn.exists::<_, bool>(&key).await.unwrap());
        assert_eq!(
            repo.get(saved.id).await.unwrap().unwrap().input.title,
            "New"
        );
    }

    #[sqlx::test(migrations = "../../migrations")]
    async fn works_without_redis(pool: PgPool) {
        // Nothing listens on port 1.
        let repo =
            CachedPlanRepository::connect(PgPlanRepository::new(pool), "redis://127.0.0.1:1").await;
        let saved = repo.insert(&input("No cache")).await.unwrap();
        assert_eq!(repo.get(saved.id).await.unwrap().unwrap(), saved);
        repo.update(saved.id, &input("Still fine")).await.unwrap();
        assert_eq!(repo.list(10, None).await.unwrap().items.len(), 1);
    }
}
