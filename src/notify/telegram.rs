use std::fs;
use std::path::Path;
use std::time::Duration;

use anyhow::{bail, Context, Result};
use reqwest::multipart::{Form, Part};
use reqwest::Client;
use serde::Deserialize;
use serde_json::json;

use crate::config::NotificationConfig;
use crate::models::{Artwork, TvConfig};

pub async fn send_artwork(
    cfg: &NotificationConfig,
    tv: &TvConfig,
    artwork: &Artwork,
    reason: &str,
    lang: &str,
    image_path: Option<&Path>,
) -> Result<()> {
    let token = cfg.telegram_token.trim();
    let chat_id = cfg.telegram_chat_id.trim();
    if token.is_empty() || chat_id.is_empty() {
        bail!("Telegram token or chat_id is empty");
    }

    let mut lines = vec![format!("🖼 *{}*", escape_md(&artwork.title))];
    let mut artist_line = artwork.artist.name.clone();
    if let Some(life) = artwork.artist.life() {
        artist_line.push_str(&format!(" ({life})"));
    }
    lines.push(escape_md(&artist_line));
    if let Some(date) = artwork.date.as_ref().and_then(|d| d.display.as_deref()) {
        lines.push(escape_md(date));
    }
    if let Some(desc) = artwork.description_for(lang) {
        let short: String = desc.chars().take(400).collect();
        lines.push(String::new());
        lines.push(escape_md(&short));
    }
    if !reason.is_empty() {
        lines.push(format!("\n_{}: {}_", escape_md(&tv.name), escape_md(reason)));
    }
    let caption = lines.join("\n");

    let reply_markup = json!({
        "inline_keyboard": [[
            {
                "text": if lang == "vi" { "⏭ Đổi tranh khác" } else { "⏭ Skip" },
                "callback_data": format!("skip:{}", tv.id)
            },
            {
                "text": if lang == "vi" { "🚫 Ẩn vĩnh viễn" } else { "🚫 Never show again" },
                "callback_data": format!("hide:{}:{}", tv.id, artwork.id)
            }
        ]]
    });

    let client = Client::builder().timeout(Duration::from_secs(30)).build()?;
    if let Some(path) = image_path.filter(|p| p.exists()) {
        let bytes = fs::read(path)?;
        let url = format!("https://api.telegram.org/bot{token}/sendPhoto");
        let form = Form::new()
            .text("chat_id", chat_id.to_string())
            .text("caption", caption)
            .text("parse_mode", "MarkdownV2")
            .text("reply_markup", reply_markup.to_string())
            .part("photo", Part::bytes(bytes).file_name("artwork.jpg"));
        let resp = client.post(&url).multipart(form).send().await?;
        if !resp.status().is_success() {
            let txt = resp.text().await.unwrap_or_default();
            bail!("Telegram sendPhoto failed: {txt}");
        }
    } else {
        let url = format!("https://api.telegram.org/bot{token}/sendMessage");
        let resp = client
            .post(&url)
            .json(&json!({
                "chat_id": chat_id,
                "text": caption,
                "parse_mode": "MarkdownV2",
                "reply_markup": reply_markup
            }))
            .send()
            .await?;
        if !resp.status().is_success() {
            let txt = resp.text().await.unwrap_or_default();
            bail!("Telegram sendMessage failed: {txt}");
        }
    }
    Ok(())
}

pub async fn send_test(cfg: &NotificationConfig) -> Result<String> {
    let token = cfg.telegram_token.trim();
    let chat_id = cfg.telegram_chat_id.trim();
    if token.is_empty() || chat_id.is_empty() {
        bail!("Telegram token and chat_id are required");
    }
    let client = Client::builder().timeout(Duration::from_secs(15)).build()?;
    let url = format!("https://api.telegram.org/bot{token}/sendMessage");
    let resp = client
        .post(&url)
        .json(&json!({
            "chat_id": chat_id,
            "text": "Frame of Mind standalone: Telegram notifications are connected!"
        }))
        .send()
        .await
        .context("Telegram test request failed")?;
    if !resp.status().is_success() {
        let txt = resp.text().await.unwrap_or_default();
        bail!("Telegram API error: {txt}");
    }
    Ok("Telegram test message sent".to_string())
}

#[derive(Debug, Clone)]
pub enum TelegramAction {
    Skip { tv_id: String, callback_id: String },
    Hide { tv_id: String, artwork_id: String, callback_id: String },
}

#[derive(Deserialize)]
struct UpdatesResp {
    ok: bool,
    result: Option<Vec<TgUpdate>>,
}

#[derive(Deserialize)]
struct TgUpdate {
    update_id: i64,
    callback_query: Option<TgCallback>,
}

#[derive(Deserialize)]
struct TgCallback {
    id: String,
    data: Option<String>,
}

/// Poll Telegram Bot getUpdates once and return parsed Skip/Hide actions.
pub async fn poll_updates(token: &str, offset: &mut i64) -> Result<Vec<TelegramAction>> {
    let client = Client::builder().timeout(Duration::from_secs(35)).build()?;
    let url = format!("https://api.telegram.org/bot{token}/getUpdates");
    let resp = client
        .get(&url)
        .query(&[("timeout", "25"), ("offset", &offset.to_string())])
        .send()
        .await?;
    if !resp.status().is_success() {
        bail!("getUpdates HTTP {}", resp.status());
    }
    let body: UpdatesResp = resp.json().await?;
    if !body.ok {
        return Ok(Vec::new());
    }
    let mut actions = Vec::new();
    for upd in body.result.unwrap_or_default() {
        *offset = upd.update_id + 1;
        if let Some(cb) = upd.callback_query {
            if let Some(data) = cb.data {
                let parts: Vec<&str> = data.splitn(3, ':').collect();
                match parts.as_slice() {
                    ["skip", tv_id] => actions.push(TelegramAction::Skip {
                        tv_id: (*tv_id).to_string(),
                        callback_id: cb.id,
                    }),
                    ["hide", tv_id, art_id] => actions.push(TelegramAction::Hide {
                        tv_id: (*tv_id).to_string(),
                        artwork_id: (*art_id).to_string(),
                        callback_id: cb.id,
                    }),
                    _ => {}
                }
            }
        }
    }
    Ok(actions)
}

pub async fn answer_callback(token: &str, callback_id: &str, text: &str) {
    let Ok(client) = Client::builder().timeout(Duration::from_secs(10)).build() else {
        return;
    };
    let url = format!("https://api.telegram.org/bot{token}/answerCallbackQuery");
    let _ = client
        .post(&url)
        .json(&json!({
            "callback_query_id": callback_id,
            "text": text
        }))
        .send()
        .await;
}

fn escape_md(input: &str) -> String {
    let mut out = String::with_capacity(input.len() + 8);
    for ch in input.chars() {
        if matches!(
            ch,
            '_' | '*' | '[' | ']' | '(' | ')' | '~' | '`' | '>' | '#' | '+' | '-' | '=' | '|' | '{' | '}' | '.' | '!'
        ) {
            out.push('\\');
        }
        out.push(ch);
    }
    out
}
