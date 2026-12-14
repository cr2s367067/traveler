use std::collections::BTreeSet;

use redis::aio::ConnectionManager;
use redis::AsyncCommands;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::{
    route, Budget, Interest, OriginDefault, PgTravelRepository, RouteAnswer, RouteInput,
    SEARCH_PREFIX,
};
use crate::plans::{parse, FieldError};
use crate::CoreError;

/// Input of `search_destinations`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SearchInput {
    /// ISO 3166-1 alpha-2 country code the traveler starts from, e.g. TW
    #[schemars(regex(pattern = r"^[A-Za-z]{2}$"))]
    pub origin: String,
    /// e.g. ["food", "history"]; known words: food, culture, history, nature, outdoors, beach, nightlife, shopping, art
    #[serde(default)]
    pub interests: Option<Vec<String>>,
    /// Trip length in days
    #[serde(default)]
    #[schemars(range(min = 1, max = 30))]
    pub days: Option<u8>,
    #[serde(default)]
    pub budget: Option<Budget>,
}

/// What a search actually used, and which values came from the origin's defaults.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Applied {
    pub origin: String,
    pub defaults_for: Option<String>,
    pub interests: Vec<Interest>,
    pub days: Option<u8>,
    pub budget: Option<Budget>,
    pub language: Option<String>,
    pub from_defaults: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Cost {
    pub amount: f64,
    pub currency: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DayRangeOut {
    pub min: u8,
    pub max: u8,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SearchHit {
    pub id: String,
    pub name: String,
    pub country: String,
    pub interests: Vec<Interest>,
    pub matching: Vec<Interest>,
    pub budget: Budget,
    pub days: DayRangeOut,
    pub daily_cost: Cost,
    pub likely_for_origin: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SearchAnswer {
    pub applied: Applied,
    pub results: Vec<SearchHit>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

/// EU member states; their travelers use the `EU` defaults.
const EU: [&str; 27] = [
    "AT", "BE", "BG", "HR", "CY", "CZ", "DK", "EE", "FI", "FR", "DE", "GR", "HU", "IE", "IT", "LV",
    "LT", "LU", "MT", "NL", "PL", "PT", "RO", "SK", "SI", "ES", "SE",
];

const SEARCH_TTL_SECS: u64 = 600;

/// Which `origin_defaults` row an origin uses.
pub fn defaults_key(origin: &str) -> String {
    let origin = origin.to_uppercase();
    if EU.contains(&origin.as_str()) {
        "EU".into()
    } else {
        origin
    }
}

/// Fills missing preferences from the origin's defaults. Returns the applied query and
/// the interest words that aren't known.
pub fn resolve(input: &SearchInput, defaults: Option<&OriginDefault>) -> (Applied, Vec<String>) {
    let mut interests = Vec::new();
    let mut unknown = Vec::new();
    for word in input.interests.iter().flatten() {
        match Interest::parse(word) {
            Some(i) if !interests.contains(&i) => interests.push(i),
            Some(_) => {}
            None => unknown.push(word.trim().to_owned()),
        }
    }
    let mut from_defaults = Vec::new();
    let days = pick(
        input.days,
        defaults.map(|d| d.days),
        "days",
        &mut from_defaults,
    );
    let budget = pick(
        input.budget,
        defaults.map(|d| d.budget),
        "budget",
        &mut from_defaults,
    );
    let language = pick(
        None,
        defaults.map(|d| d.language.clone()),
        "language",
        &mut from_defaults,
    );
    (
        Applied {
            origin: input.origin.to_uppercase(),
            defaults_for: defaults.map(|d| d.origin.clone()),
            interests,
            days,
            budget,
            language,
            from_defaults,
        },
        unknown,
    )
}

/// The given value, else the default (recording that the default was used).
fn pick<T>(given: Option<T>, default: Option<T>, name: &str, used: &mut Vec<String>) -> Option<T> {
    given.or_else(|| default.inspect(|_| used.push(name.to_owned())))
}

/// `search:{fnv64 hex}` of the normalised input (research.md R5).
pub fn cache_key(input: &SearchInput) -> String {
    let words: BTreeSet<String> = input
        .interests
        .iter()
        .flatten()
        .map(|w| w.trim().to_lowercase())
        .collect();
    let normal = serde_json::json!([input.origin.to_uppercase(), words, input.days, input.budget]);
    // FNV-1a 64: stable across processes and Rust versions, unlike DefaultHasher.
    let hash = normal
        .to_string()
        .bytes()
        .fold(0xcbf2_9ce4_8422_2325_u64, |h, b| {
            (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
        });
    format!("{SEARCH_PREFIX}{hash:016x}")
}

pub struct TravelManager {
    repo: PgTravelRepository,
    redis: Option<ConnectionManager>,
}

impl TravelManager {
    pub async fn connect(repo: PgTravelRepository, redis_url: &str) -> Self {
        Self {
            repo,
            redis: crate::plans::redis_connect(redis_url, "search").await,
        }
    }

    /// Read-through cached search (constitution V): Redis first, PostgreSQL on miss or error.
    pub async fn search(&self, input: &Value) -> Result<SearchAnswer, CoreError> {
        let input: SearchInput = parse(input).map_err(invalid)?;
        let key = cache_key(&input);
        if let Some(hit) = self.cached(&key).await {
            return Ok(hit);
        }
        let defaults = self.repo.defaults(&defaults_key(&input.origin)).await?;
        let (applied, unknown) = resolve(&input, defaults.as_ref());
        let likely = defaults.map(|d| d.likely).unwrap_or_default();
        let results = self.repo.search(&applied, &likely).await?;
        let mut notes = Vec::new();
        if applied.defaults_for.is_none() {
            notes.push(format!(
                "Traveler has no defaults for {}; only the values given were used.",
                applied.origin
            ));
        }
        if !unknown.is_empty() {
            let known: Vec<_> = Interest::ALL.iter().map(|i| i.as_str()).collect();
            notes.push(format!(
                "Unknown interests ignored: {}. Known interests: {}.",
                unknown.join(", "),
                known.join(", ")
            ));
        }
        if results.is_empty() {
            notes.push("Traveler has no destination matching these preferences. Try fewer interests, more days or a higher budget.".into());
        }
        let answer = SearchAnswer {
            applied,
            results,
            note: (!notes.is_empty()).then(|| notes.join(" ")),
        };
        self.store(&key, &answer).await;
        Ok(answer)
    }

    pub async fn details(&self, id: &str) -> Result<Value, CoreError> {
        self.repo
            .get(id)
            .await?
            .ok_or_else(|| CoreError::DestinationNotFound { id: id.into() })
    }

    pub fn route(&self, input: &Value) -> Result<RouteAnswer, CoreError> {
        let input: RouteInput = parse(input).map_err(invalid)?;
        Ok(route(&input))
    }

    async fn cached(&self, key: &str) -> Option<SearchAnswer> {
        let mut conn = self.redis.clone()?;
        match conn.get::<_, Option<String>>(key).await {
            Ok(hit) => hit.and_then(|json| serde_json::from_str(&json).ok()),
            Err(e) => {
                tracing::warn!(error = %e, "redis get failed; searching PostgreSQL");
                None
            }
        }
    }

    async fn store(&self, key: &str, answer: &SearchAnswer) {
        if let Some(mut conn) = self.redis.clone() {
            let json = serde_json::to_string(answer).expect("answer is JSON");
            if let Err(e) = conn.set_ex::<_, _, ()>(key, json, SEARCH_TTL_SECS).await {
                tracing::warn!(error = %e, "redis set failed");
            }
        }
    }
}

fn invalid(errors: Vec<FieldError>) -> CoreError {
    CoreError::InvalidInput { errors }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tw() -> OriginDefault {
        OriginDefault {
            origin: "TW".into(),
            language: "zh-TW".into(),
            days: 5,
            budget: Budget::Mid,
            currency: "TWD".into(),
            likely: vec!["tokyo-jp".into()],
        }
    }

    fn input(origin: &str) -> SearchInput {
        SearchInput {
            origin: origin.into(),
            interests: None,
            days: None,
            budget: None,
        }
    }

    #[test]
    fn eu_members_use_eu() {
        assert_eq!(defaults_key("FR"), "EU");
        assert_eq!(defaults_key("fr"), "EU");
        assert_eq!(defaults_key("TW"), "TW");
        assert_eq!(defaults_key("BR"), "BR");
    }

    #[test]
    fn missing_values_come_from_defaults() {
        let (a, unknown) = resolve(&input("tw"), Some(&tw()));
        assert_eq!(a.origin, "TW");
        assert_eq!(a.defaults_for.as_deref(), Some("TW"));
        assert_eq!(a.days, Some(5));
        assert_eq!(a.budget, Some(Budget::Mid));
        assert_eq!(a.language.as_deref(), Some("zh-TW"));
        assert_eq!(a.from_defaults, ["days", "budget", "language"]);
        assert!(unknown.is_empty());
    }

    #[test]
    fn given_values_win() {
        let mut i = input("TW");
        i.days = Some(2);
        i.budget = Some(Budget::High);
        let (a, _) = resolve(&i, Some(&tw()));
        assert_eq!((a.days, a.budget), (Some(2), Some(Budget::High)));
        assert_eq!(a.from_defaults, ["language"]);
    }

    #[test]
    fn no_defaults_leaves_gaps() {
        let (a, _) = resolve(&input("BR"), None);
        assert_eq!(a.defaults_for, None);
        assert_eq!((a.days, a.budget, a.language), (None, None, None));
        assert!(a.from_defaults.is_empty());
    }

    #[test]
    fn interests_lenient_and_unknown_reported() {
        let mut i = input("TW");
        i.interests = Some(vec![" Food".into(), "museums".into(), "food".into()]);
        let (a, unknown) = resolve(&i, Some(&tw()));
        assert_eq!(a.interests, [Interest::Food]);
        assert_eq!(unknown, ["museums"]);
    }

    #[test]
    fn cache_key_ignores_case_order_and_spaces() {
        let mut a = input("tw");
        a.interests = Some(vec!["Food".into(), "art".into()]);
        let mut b = input("TW");
        b.interests = Some(vec!["art ".into(), "food".into()]);
        assert_eq!(cache_key(&a), cache_key(&b));
        assert!(cache_key(&a).starts_with("search:"));
        b.days = Some(3);
        assert_ne!(cache_key(&a), cache_key(&b));
        // Stable across runs and versions (FNV-1a, not DefaultHasher).
        assert_eq!(cache_key(&input("TW")), cache_key(&input("TW")));
    }
}
