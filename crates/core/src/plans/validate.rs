use std::collections::HashSet;
use std::sync::LazyLock;

use jsonschema::error::ValidationErrorKind;
use jsonschema::Validator;
use serde_json::Value;

use super::model::{FieldError, PlanInput};

/// JSON Schema of `PlanInput`, generated from the Rust types: the single source of plan rules.
pub fn plan_input_schema() -> Value {
    schema_for::<PlanInput>()
}

/// JSON Schema for `T`, inlined (no `$ref`s) so it can be embedded as-is in an MCP tool's
/// input schema. Optional fields are simply left out (nulls are stripped before validation),
/// so the schema says "T" instead of "T or null", and errors point inside nested objects.
pub fn schema_for<T: schemars::JsonSchema>() -> Value {
    let generator = schemars::generate::SchemaSettings::draft2020_12()
        .with(|s| s.inline_subschemas = true)
        .into_generator();
    let mut schema =
        serde_json::to_value(generator.into_root_schema_for::<T>()).expect("schema is JSON");
    drop_null_options(&mut schema);
    schema
}

/// Validates `value` against `T`'s schema (all errors, with paths), then deserializes it.
/// Used for tool inputs so the assistant gets field-level errors (constitution VI).
pub fn parse<T: schemars::JsonSchema + serde::de::DeserializeOwned>(
    value: &Value,
) -> Result<T, Vec<FieldError>> {
    let value = strip_nulls(value.clone());
    let errors = schema_errors(&validator(&schema_for::<T>()), &value);
    if !errors.is_empty() {
        return Err(errors);
    }
    serde_json::from_value(value).map_err(|e| {
        vec![FieldError {
            path: String::new(),
            message: e.to_string(),
        }]
    })
}

pub(crate) fn validator(schema: &Value) -> Validator {
    jsonschema::options()
        .should_validate_formats(true)
        .build(schema)
        .expect("schema compiles")
}

/// `{"type": ["string","null"]}` → `{"type": "string"}`; `{"anyOf": [X, {"type":"null"}]}` → X.
fn drop_null_options(schema: &mut Value) {
    if let Value::Object(map) = schema {
        if let Some(Value::Array(types)) = map.get_mut("type") {
            types.retain(|t| t != "null");
            if types.len() == 1 {
                let only = types.remove(0);
                map.insert("type".into(), only);
            }
        }
        if let Some(Value::Array(any)) = map.get("anyOf") {
            let rest: Vec<_> = any
                .iter()
                .filter(|s| s["type"] != "null")
                .cloned()
                .collect();
            if rest.len() == 1 {
                map.remove("anyOf");
                if let Value::Object(inner) = &rest[0] {
                    map.extend(inner.clone());
                }
            }
        }
        map.values_mut().for_each(drop_null_options);
    } else if let Value::Array(items) = schema {
        items.iter_mut().for_each(drop_null_options);
    }
}

static VALIDATOR: LazyLock<Validator> = LazyLock::new(|| validator(&plan_input_schema()));

/// Checks a plan and returns every problem at once, each with a field path.
pub fn validate(value: &Value) -> Result<PlanInput, Vec<FieldError>> {
    let value = strip_nulls(value.clone());
    let mut errors = schema_errors(&VALIDATOR, &value);
    errors.extend(cross_field_errors(&value));
    if !errors.is_empty() {
        return Err(errors);
    }
    serde_json::from_value(value).map_err(|e| {
        vec![FieldError {
            path: String::new(),
            message: e.to_string(),
        }]
    })
}

/// `null` means "not set" (as in JSON Merge Patch), so drop those keys.
pub(crate) fn strip_nulls(value: Value) -> Value {
    match value {
        Value::Object(map) => Value::Object(
            map.into_iter()
                .filter(|(_, v)| !v.is_null())
                .map(|(k, v)| (k, strip_nulls(v)))
                .collect(),
        ),
        Value::Array(items) => Value::Array(items.into_iter().map(strip_nulls).collect()),
        other => other,
    }
}

/// Every schema violation, each with a dotted field path.
pub(crate) fn schema_errors(validator: &Validator, value: &Value) -> Vec<FieldError> {
    let mut out = Vec::new();
    for err in validator.iter_errors(value) {
        let base = pointer_to_path(err.instance_path().as_str());
        let message = err.to_string();
        match err.kind() {
            ValidationErrorKind::Required { property } => out.push(FieldError {
                path: join(&base, property.as_str().unwrap_or_default()),
                message: "is required".into(),
            }),
            ValidationErrorKind::AdditionalProperties { unexpected } => {
                out.extend(unexpected.iter().map(|name| FieldError {
                    path: join(&base, name),
                    message: "is not an allowed field".into(),
                }))
            }
            _ => out.push(FieldError {
                path: base,
                message,
            }),
        }
    }
    out
}

/// Rules JSON Schema can't express. Works on raw JSON so they report alongside schema errors.
fn cross_field_errors(value: &Value) -> Vec<FieldError> {
    let mut out = Vec::new();
    let err = |path: &str, message: &str| FieldError {
        path: path.into(),
        message: message.into(),
    };
    // Malformed dates are already schema errors; compare only real ones.
    let date = |key: &str| {
        value[key]
            .as_str()
            .and_then(|s| chrono::NaiveDate::parse_from_str(s, "%Y-%m-%d").ok())
    };
    if let (Some(start), Some(end)) = (date("start_date"), date("end_date")) {
        if end < start {
            out.push(err("end_date", "must not be before start_date"));
        }
    }
    if let Some(days) = value["days"].as_array() {
        let mut seen = HashSet::new();
        for (i, day) in days.iter().enumerate() {
            if let Some(index) = day["index"].as_u64() {
                if !seen.insert(index) {
                    out.push(err(
                        &format!("days[{i}].index"),
                        "repeats an earlier day index",
                    ));
                }
            }
        }
    }
    if let Some(t) = value["summary"]["travel_time"].as_str() {
        if t == "P" || t.ends_with('T') {
            out.push(err(
                "summary.travel_time",
                "must be an ISO 8601 duration such as PT6H30M",
            ));
        }
    }
    out
}

/// `/days/0/stops/1/lat` → `days[0].stops[1].lat`
fn pointer_to_path(pointer: &str) -> String {
    let mut path = String::new();
    for seg in pointer.split('/').skip(1) {
        let seg = seg.replace("~1", "/").replace("~0", "~");
        if seg.parse::<usize>().is_ok() {
            path.push_str(&format!("[{seg}]"));
        } else {
            path = join(&path, &seg);
        }
    }
    path
}

fn join(base: &str, field: &str) -> String {
    if base.is_empty() {
        field.to_owned()
    } else {
        format!("{base}.{field}")
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn valid() -> Value {
        json!({
            "title": "Kyoto in autumn",
            "travelers": 2,
            "origin": "TW",
            "language": "zh-TW",
            "start_date": "2026-11-01",
            "end_date": "2026-11-03",
            "summary": {
                "cost_estimate": {"amount": 42000, "currency": "TWD"},
                "travel_time": "PT6H30M",
                "notes": ["Book temples early"]
            },
            "days": [
                {"index": 1, "title": "Arrive", "stops": [
                    {"name": "Kansai Airport", "type": "transport", "lat": 34.43, "lng": 135.23},
                    {"name": "Nishiki Market", "type": "food", "lat": 35.005, "lng": 135.764, "notes": "Lunch"}
                ]},
                {"index": 2, "stops": []}
            ]
        })
    }

    fn paths(errors: &[FieldError]) -> Vec<&str> {
        let mut p: Vec<_> = errors.iter().map(|e| e.path.as_str()).collect();
        p.sort();
        p
    }

    fn errors_for(f: impl FnOnce(&mut Value)) -> Vec<FieldError> {
        let mut v = valid();
        f(&mut v);
        validate(&v).expect_err("should be invalid")
    }

    #[test]
    fn valid_plan_passes() {
        let plan = validate(&valid()).unwrap();
        assert_eq!(plan.days[0].stops.len(), 2);
    }

    #[test]
    fn reports_every_error_with_path() {
        let errors = errors_for(|v| {
            v["title"] = json!("x".repeat(201));
            v["days"][0]["stops"][0]["lat"] = json!(120);
            v["days"][0]["stops"][1]["type"] = json!("museum");
        });
        assert_eq!(
            paths(&errors),
            ["days[0].stops[0].lat", "days[0].stops[1].type", "title"]
        );
        assert!(errors.iter().all(|e| !e.message.is_empty()));
    }

    #[test]
    fn missing_field_names_its_path() {
        let errors = errors_for(|v| {
            v["days"][0]["stops"][0]
                .as_object_mut()
                .unwrap()
                .remove("lat");
        });
        assert_eq!(paths(&errors), ["days[0].stops[0].lat"]);
    }

    #[test]
    fn unknown_field_rejected() {
        let errors = errors_for(|v| v["owner"] = json!("me"));
        assert_eq!(paths(&errors), ["owner"]);
    }

    #[test]
    fn end_before_start() {
        let errors = errors_for(|v| v["end_date"] = json!("2026-10-01"));
        assert_eq!(paths(&errors), ["end_date"]);
    }

    #[test]
    fn invalid_date_format() {
        let errors = errors_for(|v| v["start_date"] = json!("2026-13-45"));
        assert_eq!(paths(&errors), ["start_date"]);
    }

    #[test]
    fn duplicate_day_index() {
        let errors = errors_for(|v| v["days"][1]["index"] = json!(1));
        assert_eq!(paths(&errors), ["days[1].index"]);
    }

    #[test]
    fn bad_travel_time() {
        for bad in ["6 hours", "P", "PT"] {
            let errors = errors_for(|v| v["summary"]["travel_time"] = json!(bad));
            assert_eq!(paths(&errors), ["summary.travel_time"], "{bad}");
        }
    }

    #[test]
    fn size_limits() {
        let stop = json!({"name": "s", "type": "other", "lat": 0, "lng": 0});
        let errors = errors_for(|v| {
            v["days"] = json!((1..=31)
                .map(|i| json!({"index": i, "stops": []}))
                .collect::<Vec<_>>())
        });
        assert_eq!(paths(&errors), ["days"]);
        let errors = errors_for(|v| v["days"][0]["stops"] = json!(vec![stop.clone(); 41]));
        assert_eq!(paths(&errors), ["days[0].stops"]);
        // The maximum itself is fine.
        let mut v = valid();
        v["days"] = json!((1..=30)
            .map(|i| json!({"index": i, "stops": vec![stop.clone(); 40]}))
            .collect::<Vec<_>>());
        validate(&v).unwrap();
    }

    #[test]
    fn empty_days_allowed() {
        let mut v = valid();
        v["days"] = json!([]);
        validate(&v).unwrap();
        v.as_object_mut().unwrap().remove("days");
        validate(&v).unwrap();
    }

    #[test]
    fn schema_has_no_refs() {
        let schema = plan_input_schema().to_string();
        assert!(!schema.contains("$ref"), "{schema}");
    }

    #[test]
    fn not_an_object() {
        let errors = validate(&json!([1, 2])).unwrap_err();
        assert_eq!(paths(&errors), [""]);
    }
}
