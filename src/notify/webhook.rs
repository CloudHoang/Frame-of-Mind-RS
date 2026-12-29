use std::time::Duration;

use anyhow::{bail, Context, Result};
use reqwest::Client;
use serde_json::json;

use crate::config::NotificationConfig;
use crate::models::{Artwork, TvConfig};

pub async fn send_artwork(
    cfg: &NotificationConfig,
    tv: &TvConfig,
    artwork: &Artwork,
    reason: &str,
    lang: &str,
) -> Result<()> {
    let url = cfg.webhook_url.trim();
    if url.is_empty() {
        bail!("Webhook URL is empty");
    }
    let client = Client::builder().timeout(Duration::from_secs(15)).build()?;
    let payload = json!({
        "event": "artwork_changed",
        "tv_id": tv.id,
        "tv_name": tv.name,
        "reason": reason,
        "artwork": {
            "id": artwork.id,
            "title": artwork.title,
            "artist": artwork.artist.name,
            "date": artwork.date.as_ref().and_then(|d| d.display.as_deref()),
            "description": artwork.description_for(lang),
            "tier": artwork.tier,
            "is_personal": artwork.is_personal
        }
    });
    let mut req = client.post(url).json(&payload);
    if !cfg.webhook_secret.trim().is_empty() {
        req = req.header("X-Webhook-Secret", cfg.webhook_secret.trim());
    }
    let resp = req.send().await.context("webhook request failed")?;
    if !resp.status().is_success() {
        bail!("webhook returned HTTP {}", resp.status());
    }
    Ok(())
}

pub async fn send_test(cfg: &NotificationConfig) -> Result<String> {
    let url = cfg.webhook_url.trim();
    if url.is_empty() {
        bail!("Webhook URL is required");
    }
    let client = Client::builder().timeout(Duration::from_secs(15)).build()?;
    let mut req = client.post(url).json(&json!({
        "event": "test",
        "message": "Frame of Mind standalone webhook test"
    }));
    if !cfg.webhook_secret.trim().is_empty() {
        req = req.header("X-Webhook-Secret", cfg.webhook_secret.trim());
    }
    let resp = req.send().await.context("webhook test failed")?;
    if !resp.status().is_success() {
        bail!("webhook returned HTTP {}", resp.status());
    }
    Ok("Webhook test delivered".to_string())
}
