pub mod open_meteo;
pub mod openweathermap;

use std::collections::HashSet;

use anyhow::Result;
use serde::{Deserialize, Serialize};

use crate::config::WeatherConfig;
use crate::core::forecast::weather_types;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeoCity {
    pub name: String,
    pub country: String,
    pub country_code: String,
    pub lat: f64,
    pub lon: f64,
    pub admin1: Option<String>,
}

/// Fetch today's weather tags for a TV using the configured weather provider.
pub async fn fetch_today_weather_tags(
    cfg: &WeatherConfig,
    freezing_c: f64,
    hot_c: f64,
) -> Result<HashSet<String>> {
    let day = match cfg.provider.as_str() {
        "disabled" => return Ok(HashSet::new()),
        "openweathermap" if !cfg.owm_api_key.trim().is_empty() => {
            openweathermap::fetch_today(cfg.lat, cfg.lon, &cfg.owm_api_key).await?
        }
        _ => open_meteo::fetch_today(cfg.lat, cfg.lon).await?,
    };
    Ok(weather_types(
        &day,
        Some("°C"),
        Some("km/h"),
        freezing_c,
        hot_c,
    ))
}
