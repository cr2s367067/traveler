use std::collections::HashSet;
use std::sync::LazyLock;

use jsonschema::Validator;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::plans::{schema_errors, schema_for, validator, FieldError};

static DATASET: LazyLock<Validator> = LazyLock::new(|| validator(&schema_for::<Dataset>()));

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
#[serde(rename_all = "lowercase")]
pub enum Budget {
    Budget,
    Mid,
    High,
}

impl Budget {
    /// 1 budget, 2 mid, 3 high (the database column).
    pub fn level(self) -> i16 {
        self as i16 + 1
    }

    pub fn from_level(level: i16) -> Option<Self> {
        [Budget::Budget, Budget::Mid, Budget::High]
            .get(usize::try_from(level - 1).ok()?)
            .copied()
    }
}

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
#[serde(rename_all = "lowercase")]
pub enum Interest {
    Food,
    Culture,
    History,
    Nature,
    Outdoors,
    Beach,
    Nightlife,
    Shopping,
    Art,
}

impl Interest {
    pub const ALL: [Interest; 9] = [
        Interest::Food,
        Interest::Culture,
        Interest::History,
        Interest::Nature,
        Interest::Outdoors,
        Interest::Beach,
        Interest::Nightlife,
        Interest::Shopping,
        Interest::Art,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Interest::Food => "food",
            Interest::Culture => "culture",
            Interest::History => "history",
            Interest::Nature => "nature",
            Interest::Outdoors => "outdoors",
            Interest::Beach => "beach",
            Interest::Nightlife => "nightlife",
            Interest::Shopping => "shopping",
            Interest::Art => "art",
        }
    }

    /// Case-insensitive, ignores surrounding spaces.
    pub fn parse(word: &str) -> Option<Self> {
        let word = word.trim().to_lowercase();
        Self::ALL.into_iter().find(|i| i.as_str() == word)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DayRange {
    #[schemars(range(min = 1, max = 30))]
    pub min: u8,
    #[schemars(range(min = 1, max = 30))]
    pub max: u8,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DailyCost {
    #[schemars(range(min = 0))]
    pub budget: f64,
    #[schemars(range(min = 0))]
    pub mid: f64,
    #[schemars(range(min = 0))]
    pub high: f64,
    #[schemars(regex(pattern = r"^[A-Z]{3}$"))]
    pub currency: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Logistics {
    #[schemars(length(min = 1))]
    pub arrival: String,
    #[schemars(length(min = 1))]
    pub getting_around: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Neighbourhood {
    #[schemars(length(min = 1, max = 200))]
    pub name: String,
    #[schemars(length(min = 1))]
    pub description: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DestinationDetails {
    #[schemars(length(min = 1))]
    pub summary: String,
    pub daily_cost: DailyCost,
    pub logistics: Logistics,
    #[schemars(length(min = 1, max = 12), inner(range(min = 1, max = 12)))]
    pub best_months: Vec<u8>,
    #[schemars(length(min = 1))]
    pub seasonal_notes: String,
    #[schemars(length(min = 1))]
    pub neighbourhoods: Vec<Neighbourhood>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Destination {
    #[schemars(regex(pattern = r"^[a-z0-9-]{2,60}$"))]
    pub id: String,
    #[schemars(length(min = 1, max = 200))]
    pub name: String,
    #[schemars(regex(pattern = r"^[A-Z]{2}$"))]
    pub country: String,
    #[schemars(range(min = -90, max = 90))]
    pub lat: f64,
    #[schemars(range(min = -180, max = 180))]
    pub lng: f64,
    #[schemars(length(min = 1))]
    pub interests: Vec<Interest>,
    pub budget: Budget,
    pub days: DayRange,
    pub details: DestinationDetails,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct OriginDefault {
    #[schemars(regex(pattern = r"^(US|JP|TW|EU)$"))]
    pub origin: String,
    #[schemars(regex(pattern = r"^[A-Za-z]{2,3}(-[A-Za-z0-9]{2,8})*$"))]
    pub language: String,
    #[schemars(range(min = 1, max = 30))]
    pub days: u8,
    pub budget: Budget,
    #[schemars(regex(pattern = r"^[A-Z]{3}$"))]
    pub currency: String,
    #[schemars(length(min = 1))]
    pub likely: Vec<String>,
}

/// The curated file `data/travel.json`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Dataset {
    #[schemars(length(min = 1))]
    pub source: String,
    #[schemars(length(min = 1))]
    pub destinations: Vec<Destination>,
    pub origin_defaults: Vec<OriginDefault>,
}

impl Dataset {
    /// Checks the whole file and returns every problem, each naming the entry and field.
    pub fn parse(value: &Value) -> Result<Dataset, Vec<FieldError>> {
        let mut errors = schema_errors(&DATASET, value);
        if errors.is_empty() {
            // Shape is right, so the cross-entry rules can work on typed data.
            let dataset: Dataset = serde_json::from_value(value.clone()).map_err(|e| {
                vec![FieldError {
                    path: String::new(),
                    message: e.to_string(),
                }]
            })?;
            errors = dataset.cross_errors();
            if errors.is_empty() {
                return Ok(dataset);
            }
        }
        // Name the entry, so a long file is easy to fix.
        for e in &mut errors {
            if let Some(id) = entry_id(value, &e.path) {
                e.message = format!("{} (entry {id})", e.message);
            }
        }
        Err(errors)
    }

    fn cross_errors(&self) -> Vec<FieldError> {
        let err = |path: String, message: &str| FieldError {
            path,
            message: message.into(),
        };
        let mut out = Vec::new();
        let mut ids = HashSet::new();
        for (i, d) in self.destinations.iter().enumerate() {
            if !ids.insert(d.id.as_str()) {
                out.push(err(
                    format!("destinations[{i}].id"),
                    "repeats an earlier id",
                ));
            }
            if d.days.min > d.days.max {
                out.push(err(
                    format!("destinations[{i}].days.min"),
                    "must not be above days.max",
                ));
            }
        }
        let mut origins = HashSet::new();
        for (i, o) in self.origin_defaults.iter().enumerate() {
            if !origins.insert(o.origin.as_str()) {
                out.push(err(
                    format!("origin_defaults[{i}].origin"),
                    "repeats an earlier origin",
                ));
            }
            for (j, id) in o.likely.iter().enumerate() {
                if !ids.contains(id.as_str()) {
                    out.push(err(
                        format!("origin_defaults[{i}].likely[{j}]"),
                        "is not a destination id in this file",
                    ));
                }
            }
        }
        out
    }
}

/// `destinations[3].lat` → the id (or origin) of entry 3, when it has one.
fn entry_id(value: &Value, path: &str) -> Option<String> {
    let (list, rest) = path.split_once('[')?;
    let index: usize = rest.split_once(']')?.0.parse().ok()?;
    let entry = &value[list][index];
    entry["id"]
        .as_str()
        .or(entry["origin"].as_str())
        .map(str::to_owned)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    const REAL: &str = include_str!("../../../../data/travel.json");

    fn real() -> Value {
        serde_json::from_str(REAL).unwrap()
    }

    fn errors_for(f: impl FnOnce(&mut Value)) -> Vec<FieldError> {
        let mut v = real();
        f(&mut v);
        Dataset::parse(&v).expect_err("should be invalid")
    }

    fn paths(errors: &[FieldError]) -> Vec<&str> {
        errors.iter().map(|e| e.path.as_str()).collect()
    }

    #[test]
    fn shipped_dataset_is_valid() {
        let d = Dataset::parse(&real()).unwrap();
        assert!(d.destinations.len() >= 20);
        assert_eq!(d.origin_defaults.len(), 4);
    }

    #[test]
    fn unknown_field_names_entry() {
        let errors = errors_for(|v| v["destinations"][1]["rating"] = json!(5));
        assert_eq!(paths(&errors), ["destinations[1].rating"]);
        assert!(
            errors[0].message.contains("kyoto-jp"),
            "{}",
            errors[0].message
        );
    }

    #[test]
    fn out_of_range_and_bad_enum() {
        let errors = errors_for(|v| {
            v["destinations"][0]["lat"] = json!(95);
            v["destinations"][0]["interests"] = json!(["food", "museums"]);
            v["destinations"][0]["details"]["best_months"] = json!([13]);
        });
        let mut p = paths(&errors);
        p.sort();
        assert_eq!(
            p,
            [
                "destinations[0].details.best_months[0]",
                "destinations[0].interests[1]",
                "destinations[0].lat"
            ]
        );
    }

    #[test]
    fn days_min_above_max() {
        let errors = errors_for(|v| v["destinations"][0]["days"] = json!({"min": 9, "max": 3}));
        assert_eq!(paths(&errors), ["destinations[0].days.min"]);
    }

    #[test]
    fn duplicate_destination_id() {
        let errors = errors_for(|v| v["destinations"][3]["id"] = json!("tokyo-jp")); // hokkaido: in no likely list
        assert_eq!(paths(&errors), ["destinations[3].id"]);
    }

    #[test]
    fn likely_must_exist() {
        let errors = errors_for(|v| v["origin_defaults"][0]["likely"][0] = json!("atlantis"));
        assert_eq!(paths(&errors), ["origin_defaults[0].likely[0]"]);
    }

    #[test]
    fn unknown_origin() {
        let errors = errors_for(|v| v["origin_defaults"][0]["origin"] = json!("BR"));
        assert_eq!(paths(&errors), ["origin_defaults[0].origin"]);
    }

    #[test]
    fn interest_parse_is_lenient() {
        assert_eq!(Interest::parse(" Food "), Some(Interest::Food));
        assert_eq!(Interest::parse("museums"), None);
        assert_eq!(Budget::from_level(Budget::High.level()), Some(Budget::High));
        assert_eq!(Budget::from_level(0), None);
    }
}
