use std::time::Duration;

use anyhow::{bail, Context, Result};
use reqwest::Client;
use serde::Deserialize;

use crate::core::forecast::{wmo_code_to_condition, DailyForecast};

use super::GeoCity;

#[derive(Deserialize)]
struct OpenMeteoResp {
    daily: Option<OpenMeteoDaily>,
}

#[derive(Deserialize)]
struct OpenMeteoDaily {
    weather_code: Vec<Option<u16>>,
    temperature_2m_max: Vec<Option<f64>>,
    temperature_2m_min: Vec<Option<f64>>,
    wind_speed_10m_max: Vec<Option<f64>>,
}

pub async fn fetch_today(lat: f64, lon: f64) -> Result<DailyForecast> {
    let client = Client::builder().timeout(Duration::from_secs(20)).build()?;
    let url = format!(
        "https://api.open-meteo.com/v1/forecast?latitude={lat}&longitude={lon}&daily=weather_code,temperature_2m_max,temperature_2m_min,wind_speed_10m_max&timezone=auto&forecast_days=1"
    );
    let resp = client
        .get(&url)
        .send()
        .await
        .context("open-meteo request failed")?;
    if !resp.status().is_success() {
        bail!("open-meteo returned HTTP {}", resp.status());
    }
    let body: OpenMeteoResp = resp.json().await.context("invalid open-meteo JSON")?;
    let Some(daily) = body.daily else {
        return Ok(DailyForecast::default());
    };
    let code = daily.weather_code.first().copied().flatten();
    let condition = code.and_then(wmo_code_to_condition).map(String::from);
    Ok(DailyForecast {
        condition,
        temperature: daily.temperature_2m_max.first().copied().flatten(),
        templow: daily.temperature_2m_min.first().copied().flatten(),
        wind_speed: daily.wind_speed_10m_max.first().copied().flatten(),
    })
}

#[derive(Deserialize)]
struct GeoResp {
    results: Option<Vec<GeoItem>>,
}

#[derive(Deserialize)]
struct GeoItem {
    name: String,
    country: Option<String>,
    country_code: Option<String>,
    latitude: f64,
    longitude: f64,
    admin1: Option<String>,
}

pub async fn search_city(query: &str) -> Result<Vec<GeoCity>> {
    let q = query.trim();
    if q.is_empty() {
        return Ok(Vec::new());
    }
    let client = Client::builder().timeout(Duration::from_secs(15)).build()?;
    let resp = client
        .get("https://geocoding-api.open-meteo.com/v1/search")
        .query(&[("name", q), ("count", "8"), ("format", "json")])
        .send()
        .await
        .context("open-meteo geocoding failed")?;
    if !resp.status().is_success() {
        bail!("open-meteo geocoding returned HTTP {}", resp.status());
    }
    let body: GeoResp = resp.json().await?;
    Ok(body
        .results
        .unwrap_or_default()
        .into_iter()
        .map(|g| GeoCity {
            name: g.name,
            country: g.country.unwrap_or_default(),
            country_code: g.country_code.unwrap_or_default(),
            lat: g.latitude,
            lon: g.longitude,
            admin1: g.admin1,
        })
        .collect())
}
