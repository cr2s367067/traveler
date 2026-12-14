use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    Walk,
    Transit,
    Drive,
    Flight,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RouteStop {
    #[serde(default)]
    #[schemars(length(max = 200))]
    pub name: Option<String>,
    #[schemars(range(min = -90, max = 90))]
    pub lat: f64,
    #[schemars(range(min = -180, max = 180))]
    pub lng: f64,
}

/// Input of `get_route`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RouteInput {
    #[schemars(length(min = 2, max = 25))]
    pub stops: Vec<RouteStop>,
    pub mode: Mode,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Span {
    pub distance_km: f64,
    pub minutes: u32,
    /// ISO 8601, e.g. PT1H5M
    pub duration: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Leg {
    pub from: String,
    pub to: String,
    #[serde(flatten)]
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RouteAnswer {
    pub mode: Mode,
    pub estimate: bool,
    pub method: String,
    pub legs: Vec<Leg>,
    pub total: Span,
    pub warnings: Vec<String>,
}

const EARTH_RADIUS_KM: f64 = 6371.0088;
const LONG_WALK_KM: f64 = 10.0;

impl Mode {
    /// (detour factor, average km/h, fixed minutes) — spec Assumptions.
    fn profile(self) -> (f64, f64, u32) {
        match self {
            Mode::Walk => (1.3, 4.5, 0),
            Mode::Transit => (1.4, 30.0, 0),
            Mode::Drive => (1.3, 50.0, 0),
            Mode::Flight => (1.0, 700.0, 120),
        }
    }
}

/// Great-circle distance between two (lat, lng) points in km.
pub fn haversine_km(a: (f64, f64), b: (f64, f64)) -> f64 {
    let (lat1, lat2) = (a.0.to_radians(), b.0.to_radians());
    let dlat = lat2 - lat1;
    let dlng = (b.1 - a.1).to_radians();
    let h = (dlat / 2.0).sin().powi(2) + lat1.cos() * lat2.cos() * (dlng / 2.0).sin().powi(2);
    2.0 * EARTH_RADIUS_KM * h.sqrt().asin()
}

/// Distance and time per leg and in total, from coordinates only (research.md R2).
pub fn route(input: &RouteInput) -> RouteAnswer {
    let (detour, kmh, fixed) = input.mode.profile();
    let label = |i: usize| {
        input.stops[i]
            .name
            .clone()
            .unwrap_or_else(|| format!("stop {}", i + 1))
    };
    let mut legs = Vec::new();
    let mut warnings = Vec::new();
    let (mut total_km, mut total_min) = (0.0, 0);
    for (i, pair) in input.stops.windows(2).enumerate() {
        let km = haversine_km((pair[0].lat, pair[0].lng), (pair[1].lat, pair[1].lng)) * detour;
        let minutes = if km == 0.0 {
            0
        } else {
            (km / kmh * 60.0).ceil() as u32 + fixed
        };
        let (from, to) = (label(i), label(i + 1));
        if input.mode == Mode::Walk && km > LONG_WALK_KM {
            warnings.push(format!(
                "Leg {} ({from} → {to}) is {:.1} km: long for walking; consider transit.",
                i + 1,
                km
            ));
        }
        total_km += km;
        total_min += minutes;
        legs.push(Leg {
            from,
            to,
            span: span(km, minutes),
        });
    }
    let airport = if fixed > 0 {
        " plus 2 h airport time"
    } else {
        ""
    };
    RouteAnswer {
        mode: input.mode,
        estimate: true,
        method: format!(
            "Estimate: straight-line distance × {detour} at an average {kmh} km/h{airport}. Not a timetable; check real schedules."
        ),
        legs,
        total: span(total_km, total_min),
        warnings,
    }
}

fn span(km: f64, minutes: u32) -> Span {
    Span {
        distance_km: (km * 10.0).round() / 10.0,
        minutes,
        duration: iso_duration(minutes),
    }
}

fn iso_duration(minutes: u32) -> String {
    match (minutes / 60, minutes % 60) {
        (0, m) => format!("PT{m}M"),
        (h, 0) => format!("PT{h}H"),
        (h, m) => format!("PT{h}H{m}M"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stop(name: &str, lat: f64, lng: f64) -> RouteStop {
        RouteStop {
            name: Some(name.into()),
            lat,
            lng,
        }
    }

    fn go(mode: Mode, stops: Vec<RouteStop>) -> RouteAnswer {
        route(&RouteInput { stops, mode })
    }

    #[test]
    fn haversine_known_pair() {
        // Taipei 101 → Tokyo Station, great-circle ≈ 2,100 km.
        let d = haversine_km((25.0340, 121.5645), (35.6812, 139.7671));
        assert!((d - 2100.0).abs() < 2100.0 * 0.05, "{d}");
        assert_eq!(haversine_km((10.0, 10.0), (10.0, 10.0)), 0.0);
    }

    #[test]
    fn walk_one_km_is_about_17_minutes() {
        // 0.009° latitude ≈ 1.0 km; × 1.3 detour at 4.5 km/h ≈ 17.3 min → 18 (rounded up).
        let r = go(
            Mode::Walk,
            vec![stop("A", 25.0, 121.5), stop("B", 25.009, 121.5)],
        );
        assert!(r.estimate);
        assert!(
            r.method.contains("estimate") || r.method.contains("Estimate"),
            "{}",
            r.method
        );
        assert_eq!(r.legs.len(), 1);
        assert_eq!((r.legs[0].from.as_str(), r.legs[0].to.as_str()), ("A", "B"));
        assert_eq!(r.legs[0].span.distance_km, 1.3);
        assert_eq!(r.legs[0].span.minutes, 18);
        assert_eq!(r.legs[0].span.duration, "PT18M");
        assert!(r.warnings.is_empty());
    }

    #[test]
    fn route_distance_within_5_percent_sc003() {
        let a = (35.0116, 135.7681);
        let b = (34.6937, 135.5023);
        let expected = haversine_km(a, b) * 1.3;
        let r = go(
            Mode::Drive,
            vec![stop("Kyoto", a.0, a.1), stop("Osaka", b.0, b.1)],
        );
        assert!((r.total.distance_km - expected).abs() <= expected * 0.05);
    }

    #[test]
    fn totals_add_up_and_hours_format() {
        let r = go(
            Mode::Drive,
            vec![
                stop("A", 0.0, 0.0),
                stop("B", 0.0, 0.25),
                stop("C", 0.0, 0.5),
            ],
        );
        assert_eq!(r.legs.len(), 2);
        assert_eq!(
            r.total.minutes,
            r.legs[0].span.minutes + r.legs[1].span.minutes
        );
        assert!(r.total.duration.starts_with("PT1H"), "{}", r.total.duration);
    }

    #[test]
    fn flight_adds_airport_time() {
        let r = go(
            Mode::Flight,
            vec![stop("TPE", 25.08, 121.23), stop("NRT", 35.77, 140.39)],
        );
        // ≈ 2,180 km / 700 km/h ≈ 187 min + 120.
        assert!(
            r.total.minutes > 120 + 150 && r.total.minutes < 120 + 220,
            "{}",
            r.total.minutes
        );
    }

    #[test]
    fn zero_leg_and_unnamed_stops() {
        let unnamed = RouteStop {
            name: None,
            lat: 1.0,
            lng: 1.0,
        };
        let r = go(Mode::Transit, vec![unnamed.clone(), unnamed]);
        assert_eq!(r.legs[0].span.minutes, 0);
        assert_eq!(r.legs[0].span.duration, "PT0M");
        assert_eq!(
            (r.legs[0].from.as_str(), r.legs[0].to.as_str()),
            ("stop 1", "stop 2")
        );
    }

    #[test]
    fn long_walk_warns() {
        let r = go(
            Mode::Walk,
            vec![stop("A", 25.0, 121.5), stop("B", 25.1, 121.5)],
        );
        assert_eq!(r.warnings.len(), 1);
        assert!(r.warnings[0].contains("A → B"), "{}", r.warnings[0]);
    }
}
