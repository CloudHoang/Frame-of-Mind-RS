use std::collections::HashSet;

pub const WIND_STRONG_KMH: f64 = 39.0; // Beaufort 6, a strong breeze
pub const WIND_CALM_KMH: f64 = 11.0; // Beaufort 2 or less

#[derive(Debug, Clone, Default)]
pub struct DailyForecast {
    pub condition: Option<String>,
    pub temperature: Option<f64>,
    pub templow: Option<f64>,
    pub wind_speed: Option<f64>,
}

pub fn to_celsius(value: f64, unit: Option<&str>) -> f64 {
    match unit {
        Some("°F") | Some("F") => (value - 32.0) * 5.0 / 9.0,
        _ => value,
    }
}

fn wind_to_kmh_factor(unit: Option<&str>) -> f64 {
    match unit.unwrap_or("km/h") {
        "km/h" => 1.0,
        "m/s" => 3.6,
        "mph" => 1.609344,
        "kn" => 1.852,
        "ft/s" => 1.09728,
        _ => 1.0,
    }
}

fn condition_tags(condition: &str) -> &'static [&'static str] {
    match condition {
        "sunny" => &["sunny"],
        "clear-night" => &["clear_night"],
        "rainy" | "pouring" => &["rain"],
        "snowy" => &["snow"],
        "snowy-rainy" => &["snow", "rain"],
        "hail" | "lightning" | "exceptional" => &["storm"],
        "lightning-rainy" => &["storm", "rain"],
        "fog" => &["fog"],
        "windy" | "windy-variant" => &["wind"],
        _ => &[],
    }
}

/// Maps Open-Meteo WMO weather interpretation codes to standard condition strings.
pub fn wmo_code_to_condition(code: u16) -> Option<&'static str> {
    match code {
        0 => Some("sunny"),
        1..=3 => None,
        45 | 48 => Some("fog"),
        51 | 53 | 55 | 56 | 57 | 61 | 63 | 80 | 81 => Some("rainy"),
        65 | 66 | 67 | 82 => Some("pouring"),
        71 | 73 | 75 | 77 | 85 | 86 => Some("snowy"),
        95 => Some("lightning"),
        96 | 99 => Some("lightning-rainy"),
        _ => None,
    }
}

/// Maps OpenWeatherMap weather condition IDs to standard condition strings.
pub fn owm_id_to_condition(id: u16) -> Option<&'static str> {
    match id {
        200..=202 | 230..=232 => Some("lightning-rainy"),
        210..=221 => Some("lightning"),
        300..=321 | 500..=501 | 520..=521 => Some("rainy"),
        502..=504 | 522..=531 => Some("pouring"),
        511 | 611..=616 => Some("snowy-rainy"),
        600..=602 | 620..=622 => Some("snowy"),
        701..=762 => Some("fog"),
        771 | 781 => Some("exceptional"),
        800 => Some("sunny"),
        _ => None,
    }
}

/// Turn a daily forecast into a set of Frame of Mind RS weather tags.
pub fn weather_types(
    day: &DailyForecast,
    temperature_unit: Option<&str>,
    wind_speed_unit: Option<&str>,
    freezing_c: f64,
    hot_c: f64,
) -> HashSet<String> {
    let mut types: HashSet<String> = HashSet::new();

    if let Some(cond) = day.condition.as_deref() {
        for &tag in condition_tags(cond) {
            types.insert(tag.to_string());
        }
    }

    if let Some(wind) = day.wind_speed {
        let kmh = wind * wind_to_kmh_factor(wind_speed_unit);
        let is_wet = types.contains("rain") || types.contains("snow") || types.contains("storm");
        if kmh >= WIND_STRONG_KMH {
            types.insert("wind".to_string());
        } else if kmh <= WIND_CALM_KMH && !is_wet && !types.contains("wind") {
            types.insert("calm".to_string());
        }
    }

    let coldest = day.templow.or(day.temperature);
    if let Some(c) = coldest {
        if to_celsius(c, temperature_unit) <= freezing_c {
            types.insert("freezing".to_string());
        }
    }
    if let Some(h) = day.temperature {
        if to_celsius(h, temperature_unit) >= hot_c {
            types.insert("hot".to_string());
        }
    }

    types
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_conditions_and_units() {
        let day = DailyForecast {
            condition: Some("lightning-rainy".into()),
            temperature: Some(30.0),
            templow: Some(20.0),
            wind_speed: Some(12.0), // m/s -> 43.2 km/h -> wind
        };
        let tags = weather_types(&day, Some("°C"), Some("m/s"), 0.0, 25.0);
        assert!(tags.contains("storm"));
        assert!(tags.contains("rain"));
        assert!(tags.contains("wind"));
        assert!(tags.contains("hot"));
        assert!(!tags.contains("calm"));
    }

    #[test]
    fn test_calm_and_fahrenheit_freezing() {
        let day = DailyForecast {
            condition: Some("sunny".into()),
            temperature: Some(40.0), // 4.44°C
            templow: Some(30.0),     // -1.11°C
            wind_speed: Some(5.0),   // km/h -> calm
        };
        let tags = weather_types(&day, Some("°F"), Some("km/h"), 0.0, 25.0);
        assert!(tags.contains("sunny"));
        assert!(tags.contains("calm"));
        assert!(tags.contains("freezing"));
        assert!(!tags.contains("hot"));
    }

    #[test]
    fn test_wet_prevents_calm() {
        let day = DailyForecast {
            condition: Some("rainy".into()),
            temperature: Some(15.0),
            templow: None,
            wind_speed: Some(2.0),
        };
        let tags = weather_types(&day, Some("°C"), Some("km/h"), 0.0, 25.0);
        assert!(tags.contains("rain"));
        assert!(!tags.contains("calm"));
    }

    #[test]
    fn test_wmo_mapping() {
        assert_eq!(wmo_code_to_condition(0), Some("sunny"));
        assert_eq!(wmo_code_to_condition(45), Some("fog"));
        assert_eq!(wmo_code_to_condition(61), Some("rainy"));
        assert_eq!(wmo_code_to_condition(73), Some("snowy"));
        assert_eq!(wmo_code_to_condition(95), Some("lightning"));
        assert_eq!(wmo_code_to_condition(99), Some("lightning-rainy"));
    }
}
