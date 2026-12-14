use serde_json::{json, Value};
use sqlx::types::Json;
use sqlx::PgPool;

use super::{
    Applied, Budget, Cost, DailyCost, Dataset, DayRangeOut, Interest, OriginDefault, SearchHit,
};
use crate::CoreError;

/// PostgreSQL access for travel data. Only `core` uses it (constitution IV).
pub struct PgTravelRepository {
    pool: PgPool,
}

impl PgTravelRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Replaces all travel data in one transaction: the import job's only write.
    pub async fn replace_all(&self, data: &Dataset) -> Result<(), CoreError> {
        let mut tx = self.pool.begin().await?;
        sqlx::query("DELETE FROM destinations")
            .execute(&mut *tx)
            .await?;
        sqlx::query("DELETE FROM origin_defaults")
            .execute(&mut *tx)
            .await?;
        for d in &data.destinations {
            let interests: Vec<&str> = d.interests.iter().map(|i| i.as_str()).collect();
            sqlx::query(
                "INSERT INTO destinations
                   (id, name, country, lat, lng, interests, budget_level, days_min, days_max, details, source)
                 VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)",
            )
            .bind(&d.id)
            .bind(&d.name)
            .bind(&d.country)
            .bind(d.lat)
            .bind(d.lng)
            .bind(&interests)
            .bind(d.budget.level())
            .bind(i16::from(d.days.min))
            .bind(i16::from(d.days.max))
            .bind(Json(&d.details))
            .bind(&data.source)
            .execute(&mut *tx)
            .await?;
        }
        for o in &data.origin_defaults {
            sqlx::query(
                "INSERT INTO origin_defaults (origin, language, days, budget_level, currency, likely)
                 VALUES ($1, $2, $3, $4, $5, $6)",
            )
            .bind(&o.origin)
            .bind(&o.language)
            .bind(i16::from(o.days))
            .bind(o.budget.level())
            .bind(&o.currency)
            .bind(&o.likely)
            .execute(&mut *tx)
            .await?;
        }
        tx.commit().await?;
        Ok(())
    }

    pub async fn defaults(&self, origin: &str) -> Result<Option<OriginDefault>, CoreError> {
        let row: Option<(String, String, i16, i16, String, Vec<String>)> = sqlx::query_as(
            "SELECT origin, language, days, budget_level, currency, likely
             FROM origin_defaults WHERE origin = $1",
        )
        .bind(origin)
        .fetch_optional(&self.pool)
        .await?;
        Ok(row.map(
            |(origin, language, days, budget, currency, likely)| OriginDefault {
                origin,
                language,
                days: days as u8,
                budget: level(budget),
                currency,
                likely,
            },
        ))
    }

    /// Up to 10 matches, best first (research.md R4).
    pub async fn search(
        &self,
        q: &Applied,
        likely: &[String],
    ) -> Result<Vec<SearchHit>, CoreError> {
        type Row = (
            String,
            String,
            String,
            Vec<String>,
            i16,
            i16,
            i16,
            Json<DailyCost>,
            bool,
        );
        let wanted: Vec<&str> = q.interests.iter().map(|i| i.as_str()).collect();
        let rows: Vec<Row> = sqlx::query_as(
            "SELECT id, name, country, interests, budget_level, days_min, days_max,
                    details->'daily_cost', id = ANY($4) AS likely
             FROM destinations
             WHERE ($1::smallint IS NULL OR budget_level <= $1)
               AND ($2::smallint IS NULL OR days_min <= $2)
               AND (cardinality($3::text[]) = 0 OR interests && $3)
             ORDER BY cardinality(ARRAY(SELECT unnest(interests) INTERSECT SELECT unnest($3::text[]))) DESC,
                      likely DESC, name
             LIMIT 10",
        )
        .bind(q.budget.map(Budget::level))
        .bind(q.days.map(i16::from))
        .bind(&wanted)
        .bind(likely)
        .fetch_all(&self.pool)
        .await?;
        Ok(rows
            .into_iter()
            .map(
                |(id, name, country, interests, budget, min, max, Json(cost), likely)| {
                    let interests: Vec<Interest> = interests
                        .iter()
                        .filter_map(|i| Interest::parse(i))
                        .collect();
                    let budget = level(budget);
                    // Cost at the traveler's budget, or the destination's own level if none was given.
                    let amount = match q.budget.unwrap_or(budget) {
                        Budget::Budget => cost.budget,
                        Budget::Mid => cost.mid,
                        Budget::High => cost.high,
                    };
                    SearchHit {
                        id,
                        name,
                        country,
                        matching: interests
                            .iter()
                            .copied()
                            .filter(|i| q.interests.contains(i))
                            .collect(),
                        interests,
                        budget,
                        days: DayRangeOut {
                            min: min as u8,
                            max: max as u8,
                        },
                        daily_cost: Cost {
                            amount,
                            currency: cost.currency,
                        },
                        likely_for_origin: likely,
                    }
                },
            )
            .collect())
    }

    /// The full destination as the `get_destination_details` answer, or `None`.
    pub async fn get(&self, id: &str) -> Result<Option<Value>, CoreError> {
        type Row = (
            String,
            String,
            String,
            f64,
            f64,
            Vec<String>,
            i16,
            i16,
            i16,
            Json<Value>,
            String,
        );
        let row: Option<Row> = sqlx::query_as(
            "SELECT id, name, country, lat, lng, interests, budget_level, days_min, days_max, details, source
             FROM destinations WHERE id = $1",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await?;
        Ok(row.map(
            |(id, name, country, lat, lng, interests, budget, min, max, Json(details), source)| {
                let mut out = json!({
                    "id": id, "name": name, "country": country, "lat": lat, "lng": lng,
                    "interests": interests, "budget": level(budget),
                    "days": {"min": min, "max": max}, "source": source,
                });
                if let (Some(out), Value::Object(details)) = (out.as_object_mut(), details) {
                    out.extend(details);
                }
                out
            },
        ))
    }
}

/// Column values are checked by the table constraint; fall back to mid defensively.
fn level(budget_level: i16) -> Budget {
    Budget::from_level(budget_level).unwrap_or(Budget::Mid)
}
