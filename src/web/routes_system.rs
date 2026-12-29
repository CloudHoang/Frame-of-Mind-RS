use std::sync::Arc;

use axum::extract::{Path, Query, Request, State};
use axum::http::{header, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::config::{atomic_write_json, NotificationConfig, WeatherConfig};
use crate::manager::AppManager;
use crate::models::ArtworkSummary;
use crate::notify::{telegram, webhook};
use crate::weather::open_meteo::search_city;

use super::auth::{
    hash_password, is_request_authenticated, make_session_token, verify_password, COOKIE_NAME,
};

#[derive(Serialize)]
pub struct SystemConfigView {
    pub language: String,
    pub theme: String,
    pub catalog_url: String,
    pub auth_enabled: bool,
    pub weather: WeatherConfig,
    pub notifications: NotificationConfig,
}

#[derive(Deserialize)]
pub struct SystemConfigUpdate {
    pub language: Option<String>,
    pub theme: Option<String>,
    pub catalog_url: Option<String>,
    pub auth_enabled: Option<bool>,
    pub auth_password: Option<String>,
    pub weather: Option<WeatherConfig>,
    pub notifications: Option<NotificationConfig>,
}

pub async fn health() -> Json<Value> {
    Json(json!({ "ok": true }))
}

pub async fn auth_status(State(mgr): State<Arc<AppManager>>, req: Request) -> Json<Value> {
    let cfg = mgr.config.read().await;
    let enabled = cfg.auth_enabled && cfg.auth_password_hash.is_some();
    let authenticated = !enabled || is_request_authenticated(&req, &cfg.session_secret);
    Json(json!({ "enabled": enabled, "authenticated": authenticated }))
}

#[derive(Deserialize)]
pub struct LoginReq {
    pub password: String,
}

pub async fn auth_login(
    State(mgr): State<Arc<AppManager>>,
    Json(req): Json<LoginReq>,
) -> Response {
    let cfg = mgr.config.read().await;
    let ok = cfg
        .auth_password_hash
        .as_deref()
        .is_some_and(|h| verify_password(&req.password, h));
    if !ok {
        return (StatusCode::UNAUTHORIZED, Json(json!({ "ok": false }))).into_response();
    }
    let token = make_session_token(&cfg.session_secret);
    let cookie = format!("{COOKIE_NAME}={token}; HttpOnly; SameSite=Lax; Path=/; Max-Age=2592000");
    let mut resp = Json(json!({ "ok": true })).into_response();
    if let Ok(val) = HeaderValue::from_str(&cookie) {
        resp.headers_mut().insert(header::SET_COOKIE, val);
    }
    resp
}

pub async fn auth_logout() -> Response {
    let cookie = format!("{COOKIE_NAME}=; HttpOnly; SameSite=Lax; Path=/; Max-Age=0");
    let mut resp = Json(json!({ "ok": true })).into_response();
    if let Ok(val) = HeaderValue::from_str(&cookie) {
        resp.headers_mut().insert(header::SET_COOKIE, val);
    }
    resp
}

pub async fn get_system_config(State(mgr): State<Arc<AppManager>>) -> Json<SystemConfigView> {
    let cfg = mgr.config.read().await;
    Json(SystemConfigView {
        language: cfg.language.clone(),
        theme: cfg.theme.clone(),
        catalog_url: cfg.catalog_url.clone(),
        auth_enabled: cfg.auth_enabled,
        weather: cfg.weather.clone(),
        notifications: cfg.notifications.clone(),
    })
}

pub async fn put_system_config(
    State(mgr): State<Arc<AppManager>>,
    Json(upd): Json<SystemConfigUpdate>,
) -> Result<Json<SystemConfigView>, (StatusCode, String)> {
    let mut catalog_changed = false;
    let mut weather_changed = false;
    let view = {
        let mut cfg = mgr.config.write().await;
        if let Some(lang) = upd.language {
            cfg.language = lang;
        }
        if let Some(theme) = upd.theme {
            cfg.theme = theme;
        }
        if let Some(url) = upd.catalog_url {
            if url != cfg.catalog_url {
                cfg.catalog_url = url;
                catalog_changed = true;
            }
        }
        if let Some(pw) = upd.auth_password.filter(|s| !s.trim().is_empty()) {
            cfg.auth_password_hash = Some(
                hash_password(pw.trim())
                    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?,
            );
        }
        if let Some(en) = upd.auth_enabled {
            cfg.auth_enabled = en;
        }
        if let Some(w) = upd.weather {
            cfg.weather = w;
            weather_changed = true;
        }
        if let Some(n) = upd.notifications {
            cfg.notifications = n;
        }
        atomic_write_json(&mgr.paths.config_file(), &*cfg)
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

        SystemConfigView {
            language: cfg.language.clone(),
            theme: cfg.theme.clone(),
            catalog_url: cfg.catalog_url.clone(),
            auth_enabled: cfg.auth_enabled,
            weather: cfg.weather.clone(),
            notifications: cfg.notifications.clone(),
        }
    };

    if catalog_changed {
        let _ = mgr.refresh_catalog().await;
    }
    if weather_changed {
        mgr.refresh_all_forecasts().await;
    }

    Ok(Json(view))
}

pub async fn get_catalog(State(mgr): State<Arc<AppManager>>) -> Json<Vec<ArtworkSummary>> {
    let lang = mgr.config.read().await.language.clone();
    let works = mgr.all_works_combined().await;
    let list = works
        .iter()
        .map(|a| a.to_summary(&lang, false, &a.tier))
        .collect();
    Json(list)
}

pub async fn refresh_catalog(
    State(mgr): State<Arc<AppManager>>,
) -> Result<Json<Value>, (StatusCode, String)> {
    let count = mgr
        .refresh_catalog()
        .await
        .map_err(|e| (StatusCode::BAD_GATEWAY, e.to_string()))?;
    Ok(Json(json!({ "ok": true, "count": count })))
}

#[derive(Deserialize)]
pub struct SearchQuery {
    pub q: String,
}

pub async fn weather_search(
    Query(query): Query<SearchQuery>,
) -> Result<Json<Value>, (StatusCode, String)> {
    let cities = search_city(&query.q)
        .await
        .map_err(|e| (StatusCode::BAD_GATEWAY, e.to_string()))?;
    Ok(Json(json!(cities)))
}

#[derive(Deserialize)]
pub struct NotifyTestReq {
    pub channel: String,
}

pub async fn notify_test(
    State(mgr): State<Arc<AppManager>>,
    Json(req): Json<NotifyTestReq>,
) -> Json<Value> {
    let notif = mgr.config.read().await.notifications.clone();
    let res = match req.channel.as_str() {
        "telegram" => telegram::send_test(&notif).await,
        "webhook" => webhook::send_test(&notif).await,
        _ => Err(anyhow::anyhow!("Unknown notification channel")),
    };
    match res {
        Ok(msg) => Json(json!({ "ok": true, "message": msg })),
        Err(e) => Json(json!({ "ok": false, "message": e.to_string() })),
    }
}

pub async fn serve_image(
    State(mgr): State<Arc<AppManager>>,
    Path(file): Path<String>,
) -> Response {
    let id = file.trim_end_matches(".jpg");
    if let Some(path) = mgr.resolve_image_path(id).await {
        if let Ok(bytes) = tokio::fs::read(&path).await {
            return (
                [
                    (header::CONTENT_TYPE, "image/jpeg"),
                    (header::CACHE_CONTROL, "public, max-age=604800"),
                ],
                bytes,
            )
                .into_response();
        }
    }
    (StatusCode::NOT_FOUND, "Image not found").into_response()
}

pub async fn serve_thumb(
    State(mgr): State<Arc<AppManager>>,
    Path(file): Path<String>,
) -> Response {
    let id = file.trim_end_matches(".jpg");
    if let Some(path) = mgr.resolve_thumb_path(id).await {
        if let Ok(bytes) = tokio::fs::read(&path).await {
            return (
                [
                    (header::CONTENT_TYPE, "image/jpeg"),
                    (header::CACHE_CONTROL, "public, max-age=604800"),
                ],
                bytes,
            )
                .into_response();
        }
    }
    (StatusCode::NOT_FOUND, "Thumbnail not found").into_response()
}
