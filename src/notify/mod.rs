pub mod telegram;
pub mod webhook;

use std::path::Path;

use crate::config::NotificationConfig;
use crate::models::{Artwork, TvConfig};

/// Dispatch notifications (Telegram + Webhook) when a TV switches artwork.
pub async fn send_artwork_changed(
    cfg: &NotificationConfig,
    tv: &TvConfig,
    artwork: &Artwork,
    reason: &str,
    lang: &str,
    thumb_or_image: Option<&Path>,
) {
    if !cfg.telegram_token.trim().is_empty() && !cfg.telegram_chat_id.trim().is_empty() {
        if let Err(e) =
            telegram::send_artwork(cfg, tv, artwork, reason, lang, thumb_or_image).await
        {
            tracing::warn!(tv = %tv.name, error = %e, "Telegram notification failed");
        }
    }
    if !cfg.webhook_url.trim().is_empty() {
        if let Err(e) = webhook::send_artwork(cfg, tv, artwork, reason, lang).await {
            tracing::warn!(tv = %tv.name, error = %e, "Webhook notification failed");
        }
    }
}
