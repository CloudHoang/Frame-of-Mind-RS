use std::time::Duration;

use anyhow::{bail, Context, Result};
use reqwest::Client;
use serde::Deserialize;

use crate::core::forecast::{owm_id_to_condition, DailyForecast};

#[derive(Deserialize)]
struct OwmCurrentResp {
    weather: Option<Vec<OwmWeather>>,
    main: Option<OwmMain>,
    wind: Option<OwmWind>,
}

#[derive(Deserialize)]
struct OwmWeather {
    id: u16,
}

#[derive(Deserialize)]
struct OwmMain {
    temp_min: Option<f64>,
    temp_max: Option<f64>,
}

#[derive(Deserialize)]
struct OwmWind {
    /// m/s in metric units
    speed: Option<f64>,
}

pub async fn fetch_today(lat: f64, lon: f64, api_key: &str) -> Result<DailyForecast> {
    let client = Client::builder().timeout(Duration::from_secs(20)).build()?;
    let resp = client
        .get("https://api.openweathermap.org/data/2.5/weather")
        .query(&[
            ("lat", lat.to_string()),
            ("lon", lon.to_string()),
            ("appid", api_key.trim().to_string()),
            ("units", "metric".to_string()),
        ])
        .send()
        .await
        .context("openweathermap request failed")?;
    if !resp.status().is_success() {
        bail!("openweathermap returned HTTP {}", resp.status());
    }
    let body: OwmCurrentResp = resp.json().await.context("invalid openweathermap JSON")?;
    let condition = body
        .weather
        .as_deref()
        .and_then(|w| w.first())
        .and_then(|w| owm_id_to_condition(w.id))
        .map(String::from);
    // Convert m/s -> km/h for DailyForecast consistency
    let wind_kmh = body.wind.and_then(|w| w.speed).map(|ms| ms * 3.6);
    Ok(DailyForecast {
        condition,
        temperature: body.main.as_ref().and_then(|m| m.temp_max),
        templow: body.main.as_ref().and_then(|m| m.temp_min),
        wind_speed: wind_kmh,
    })
}
