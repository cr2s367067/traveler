use std::sync::Arc;

use serde_json::Value;
use uuid::Uuid;

use super::{validate, Cursor, FieldError, Plan, PlanPage, PlanRepository};
use crate::CoreError;

const READ_ONLY: [&str; 4] = ["id", "schema_version", "created_at", "updated_at"];

/// Plan rules and use cases. The only write path for plans (constitution II).
pub struct PlanManager {
    repo: Arc<dyn PlanRepository>,
    site_url: String,
}

impl PlanManager {
    pub fn new(repo: Arc<dyn PlanRepository>, site_url: impl Into<String>) -> Self {
        Self {
            repo,
            site_url: site_url.into().trim_end_matches('/').to_owned(),
        }
    }

    /// Link to the plan on the local site.
    pub fn url(&self, id: Uuid) -> String {
        format!("{}/plans/{id}", self.site_url)
    }

    pub async fn save(&self, plan: &Value) -> Result<Plan, CoreError> {
        let input = validate(plan).map_err(invalid)?;
        self.repo.insert(&input).await
    }

    pub async fn get(&self, id: &str) -> Result<Plan, CoreError> {
        let uuid = parse_id(id)?;
        self.repo.get(uuid).await?.ok_or_else(|| not_found(id))
    }

    /// Applies `changes` as a JSON Merge Patch, then validates the whole result.
    pub async fn update(&self, id: &str, changes: &Value) -> Result<Plan, CoreError> {
        let current = self.get(id).await?;
        let Some(fields) = changes.as_object() else {
            return Err(invalid(vec![error("", "changes must be a JSON object")]));
        };
        let locked: Vec<_> = READ_ONLY
            .iter()
            .filter(|k| fields.contains_key(**k))
            .map(|k| error(k, "cannot be changed"))
            .collect();
        if !locked.is_empty() {
            return Err(invalid(locked));
        }
        let mut doc = serde_json::to_value(&current.input).expect("plan input is JSON");
        json_patch::merge(&mut doc, changes);
        let input = validate(&doc).map_err(invalid)?;
        self.repo
            .update(current.id, &input)
            .await?
            .ok_or_else(|| not_found(id))
    }

    /// Newest first. `limit` defaults to 20 and is capped at 100.
    pub async fn list(
        &self,
        limit: Option<u32>,
        cursor: Option<&str>,
    ) -> Result<PlanPage, CoreError> {
        let limit = limit.unwrap_or(20).clamp(1, 100);
        let after = cursor.map(str::parse::<Cursor>).transpose()?;
        self.repo.list(limit, after).await
    }
}

/// A malformed id can't match any plan, so it gets the same answer as an unknown one.
fn parse_id(id: &str) -> Result<Uuid, CoreError> {
    Uuid::parse_str(id).map_err(|_| not_found(id))
}

fn not_found(id: &str) -> CoreError {
    CoreError::PlanNotFound { id: id.into() }
}

fn invalid(errors: Vec<FieldError>) -> CoreError {
    CoreError::InvalidPlan { errors }
}

fn error(path: &str, message: &str) -> FieldError {
    FieldError {
        path: path.into(),
        message: message.into(),
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use std::sync::Mutex;

    use async_trait::async_trait;
    use chrono::Utc;
    use serde_json::json;

    use super::*;
    use crate::plans::{Cursor, PlanInput, SCHEMA_VERSION};

    #[derive(Default)]
    struct FakeRepo(Mutex<HashMap<Uuid, Plan>>);

    #[async_trait]
    impl PlanRepository for FakeRepo {
        async fn insert(&self, input: &PlanInput) -> Result<Plan, CoreError> {
            let now = Utc::now();
            let plan = Plan {
                id: Uuid::new_v4(),
                schema_version: SCHEMA_VERSION,
                input: input.clone(),
                created_at: now,
                updated_at: now,
            };
            self.0.lock().unwrap().insert(plan.id, plan.clone());
            Ok(plan)
        }
        async fn get(&self, id: Uuid) -> Result<Option<Plan>, CoreError> {
            Ok(self.0.lock().unwrap().get(&id).cloned())
        }
        async fn update(&self, id: Uuid, input: &PlanInput) -> Result<Option<Plan>, CoreError> {
            let mut map = self.0.lock().unwrap();
            Ok(map.get_mut(&id).map(|p| {
                p.input = input.clone();
                p.updated_at = Utc::now();
                p.clone()
            }))
        }
        async fn list(&self, _: u32, _: Option<Cursor>) -> Result<PlanPage, CoreError> {
            unreachable!()
        }
    }

    fn plan_json() -> Value {
        json!({
            "title": "Kyoto", "travelers": 2, "origin": "TW", "language": "zh-TW",
            "start_date": "2026-11-01",
            "summary": {"notes": ["a"]},
            "days": [{"index": 1, "stops": [{"name": "Gion", "type": "sightseeing", "lat": 35.0, "lng": 135.77}]}]
        })
    }

    async fn saved() -> (PlanManager, Plan) {
        let m = PlanManager::new(Arc::new(FakeRepo::default()), "http://127.0.0.1:5173/");
        let p = m.save(&plan_json()).await.unwrap();
        (m, p)
    }

    fn invalid_paths(r: Result<Plan, CoreError>) -> Vec<String> {
        match r {
            Err(CoreError::InvalidPlan { errors }) => {
                errors.into_iter().map(|e: FieldError| e.path).collect()
            }
            other => panic!("expected InvalidPlan, got {other:?}"),
        }
    }

    #[tokio::test]
    async fn url_joins_site_and_id() {
        let (m, p) = saved().await;
        assert_eq!(m.url(p.id), format!("http://127.0.0.1:5173/plans/{}", p.id));
    }

    #[tokio::test]
    async fn merge_replaces_field() {
        let (m, p) = saved().await;
        let u = m
            .update(&p.id.to_string(), &json!({"title": "Kyoto 2"}))
            .await
            .unwrap();
        assert_eq!(u.input.title, "Kyoto 2");
        assert_eq!(u.input.days, p.input.days);
    }

    #[tokio::test]
    async fn merge_null_clears_optional() {
        let (m, p) = saved().await;
        let u = m
            .update(
                &p.id.to_string(),
                &json!({"start_date": null, "summary": null}),
            )
            .await
            .unwrap();
        assert_eq!(u.input.start_date, None);
        assert_eq!(u.input.summary, None);
    }

    #[tokio::test]
    async fn merge_replaces_list_whole() {
        let (m, p) = saved().await;
        let u = m
            .update(
                &p.id.to_string(),
                &json!({"days": [{"index": 1, "stops": []}, {"index": 2, "stops": []}]}),
            )
            .await
            .unwrap();
        assert_eq!(u.input.days.len(), 2);
        assert!(u.input.days[0].stops.is_empty());
    }

    #[tokio::test]
    async fn read_only_fields_rejected() {
        let (m, p) = saved().await;
        for key in ["id", "schema_version", "created_at", "updated_at"] {
            let r = m.update(&p.id.to_string(), &json!({ key: "x" })).await;
            assert_eq!(invalid_paths(r), [key]);
        }
    }

    #[tokio::test]
    async fn invalid_result_changes_nothing() {
        let (m, p) = saved().await;
        let r = m.update(&p.id.to_string(), &json!({"travelers": 0})).await;
        assert_eq!(invalid_paths(r), ["travelers"]);
        assert_eq!(m.get(&p.id.to_string()).await.unwrap(), p);
    }

    #[tokio::test]
    async fn unknown_or_malformed_id_not_found() {
        let (m, _) = saved().await;
        for id in [Uuid::new_v4().to_string(), "not-a-uuid".into()] {
            assert!(matches!(
                m.get(&id).await,
                Err(CoreError::PlanNotFound { .. })
            ));
            assert!(matches!(
                m.update(&id, &json!({"title": "x"})).await,
                Err(CoreError::PlanNotFound { .. })
            ));
        }
    }

    #[tokio::test]
    async fn save_invalid_is_invalid_plan() {
        let m = PlanManager::new(Arc::new(FakeRepo::default()), "http://x");
        let r = m.save(&json!({"title": ""})).await;
        assert!(invalid_paths(r).contains(&"title".to_string()));
    }
}
