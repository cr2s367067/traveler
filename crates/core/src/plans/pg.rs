use async_trait::async_trait;
use chrono::{DateTime, NaiveDate, Utc};
use sqlx::types::Json;
use sqlx::PgPool;
use uuid::Uuid;

use super::{Cursor, Plan, PlanInput, PlanPage, PlanRepository, PlanSummary, SCHEMA_VERSION};
use crate::CoreError;

pub struct PgPlanRepository {
    pool: PgPool,
}

/// Connects to PostgreSQL and applies `migrations/` (idempotent).
pub async fn connect(database_url: &str) -> Result<PgPool, CoreError> {
    let pool = sqlx::postgres::PgPoolOptions::new()
        .max_connections(5)
        .acquire_timeout(std::time::Duration::from_secs(5))
        .connect(database_url)
        .await?;
    migrate(&pool).await?;
    Ok(pool)
}

pub async fn migrate(pool: &PgPool) -> Result<(), CoreError> {
    sqlx::migrate!("../../migrations")
        .run(pool)
        .await
        .map_err(|e| CoreError::Storage(e.to_string()))
}

impl PgPlanRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

type PlanRow = (Uuid, i32, Json<PlanInput>, DateTime<Utc>, DateTime<Utc>);

fn to_plan((id, schema_version, Json(input), created_at, updated_at): PlanRow) -> Plan {
    Plan {
        id,
        schema_version,
        input,
        created_at,
        updated_at,
    }
}

#[async_trait]
impl PlanRepository for PgPlanRepository {
    async fn insert(&self, input: &PlanInput) -> Result<Plan, CoreError> {
        let row: PlanRow = sqlx::query_as(
            "INSERT INTO plans (schema_version, title, origin, start_date, end_date, data)
             VALUES ($1, $2, $3, $4, $5, $6)
             RETURNING id, schema_version, data, created_at, updated_at",
        )
        .bind(SCHEMA_VERSION)
        .bind(&input.title)
        .bind(&input.origin)
        .bind(input.start_date)
        .bind(input.end_date)
        .bind(Json(input))
        .fetch_one(&self.pool)
        .await?;
        Ok(to_plan(row))
    }

    async fn get(&self, id: Uuid) -> Result<Option<Plan>, CoreError> {
        let row: Option<PlanRow> = sqlx::query_as(
            "SELECT id, schema_version, data, created_at, updated_at FROM plans WHERE id = $1",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await?;
        Ok(row.map(to_plan))
    }

    async fn update(&self, id: Uuid, input: &PlanInput) -> Result<Option<Plan>, CoreError> {
        // clock_timestamp(), not now(): updated_at must move forward even within one transaction.
        let row: Option<PlanRow> = sqlx::query_as(
            "UPDATE plans SET schema_version = $2, title = $3, origin = $4, start_date = $5,
                 end_date = $6, data = $7, updated_at = clock_timestamp()
             WHERE id = $1 RETURNING id, schema_version, data, created_at, updated_at",
        )
        .bind(id)
        .bind(SCHEMA_VERSION)
        .bind(&input.title)
        .bind(&input.origin)
        .bind(input.start_date)
        .bind(input.end_date)
        .bind(Json(input))
        .fetch_optional(&self.pool)
        .await?;
        Ok(row.map(to_plan))
    }

    async fn list(&self, limit: u32, after: Option<Cursor>) -> Result<PlanPage, CoreError> {
        type Row = (
            Uuid,
            String,
            String,
            Option<NaiveDate>,
            Option<NaiveDate>,
            DateTime<Utc>,
        );
        // Fetch one extra row to know whether another page exists.
        let rows: Vec<Row> = sqlx::query_as(
            "SELECT id, title, origin, start_date, end_date, updated_at FROM plans
             WHERE $1::timestamptz IS NULL OR (updated_at, id) < ($1, $2)
             ORDER BY updated_at DESC, id DESC LIMIT $3",
        )
        .bind(after.map(|c| c.updated_at))
        .bind(after.map(|c| c.id))
        .bind(i64::from(limit) + 1)
        .fetch_all(&self.pool)
        .await?;
        let mut items: Vec<PlanSummary> = rows
            .into_iter()
            .map(
                |(id, title, origin, start_date, end_date, updated_at)| PlanSummary {
                    id,
                    title,
                    origin,
                    start_date,
                    end_date,
                    updated_at,
                },
            )
            .collect();
        let next_cursor = if items.len() > limit as usize {
            items.truncate(limit as usize);
            items.last().map(|last| {
                Cursor {
                    updated_at: last.updated_at,
                    id: last.id,
                }
                .to_string()
            })
        } else {
            None
        };
        Ok(PlanPage { items, next_cursor })
    }
}
