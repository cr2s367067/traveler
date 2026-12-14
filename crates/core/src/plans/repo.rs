use std::fmt;
use std::str::FromStr;

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use uuid::Uuid;

use super::{Plan, PlanInput, PlanPage};
use crate::CoreError;

/// Storage for plans. Only `core` implements it (constitution IV).
#[async_trait]
pub trait PlanRepository: Send + Sync {
    async fn insert(&self, input: &PlanInput) -> Result<Plan, CoreError>;
    async fn get(&self, id: Uuid) -> Result<Option<Plan>, CoreError>;
    async fn update(&self, id: Uuid, input: &PlanInput) -> Result<Option<Plan>, CoreError>;
    /// Newest update first. `after` continues from a previous page.
    async fn list(&self, limit: u32, after: Option<Cursor>) -> Result<PlanPage, CoreError>;
}

/// Keyset position in the plan list: the last item's `(updated_at, id)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cursor {
    pub updated_at: DateTime<Utc>,
    pub id: Uuid,
}

impl fmt::Display for Cursor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}", self.updated_at.timestamp_micros(), self.id)
    }
}

impl FromStr for Cursor {
    type Err = CoreError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let bad = || CoreError::InvalidCursor { cursor: s.into() };
        let (micros, id) = s.split_once('.').ok_or_else(bad)?;
        Ok(Cursor {
            updated_at: DateTime::from_timestamp_micros(micros.parse().map_err(|_| bad())?)
                .ok_or_else(bad)?,
            id: id.parse().map_err(|_| bad())?,
        })
    }
}
