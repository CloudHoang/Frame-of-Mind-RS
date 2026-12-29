use std::sync::Arc;

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use serde::Deserialize;
use serde_json::{json, Value};

use crate::core::selection::Settings;
use crate::manager::AppManager;
use crate::models::{ApiMode, CatalogMode, FrameStyle, PowerSchedule, TvConfig};
use crate::tv::discovery::discover_samsung_tvs;

#[derive(Deserialize)]
pub struct CreateTvReq {
    pub name: String,
    pub ip: String,
    pub mac: Option<String>,
    pub port: Option<u16>,
    pub api_mode: Option<ApiMode>,
    pub change_time: Option<String>,
    pub freezing_c: Option<f64>,
    pub hot_c: Option<f64>,
    pub catalog_mode: Option<CatalogMode>,
    pub frame_style: Option<FrameStyle>,
    pub power_schedule: Option<PowerSchedule>,
}

pub async fn list_tvs(State(mgr): State<Arc<AppManager>>) -> Json<Vec<TvConfig>> {
    Json(mgr.list_tvs().await)
}

pub async fn create_tv(
    State(mgr): State<Arc<AppManager>>,
    Json(req): Json<CreateTvReq>,
) -> Result<Json<TvConfig>, (StatusCode, String)> {
    let mut cfg = TvConfig {
        name: req.name,
        ip: req.ip,
        mac: req.mac,
        ..Default::default()
    };
    if let Some(p) = req.port {
        cfg.port = p;
    }
    if let Some(m) = req.api_mode {
        cfg.api_mode = m;
    }
    if let Some(ct) = req.change_time {
        cfg.change_time = ct;
    }
    if let Some(fc) = req.freezing_c {
        cfg.freezing_c = fc;
    }
    if let Some(hc) = req.hot_c {
        cfg.hot_c = hc;
    }
    if let Some(cm) = req.catalog_mode {
        cfg.catalog_mode = cm;
    }
    if let Some(fs) = req.frame_style {
        cfg.frame_style = fs;
    }
    if let Some(ps) = req.power_schedule {
        cfg.power_schedule = ps;
    }
    mgr.create_tv(cfg)
        .await
        .map(Json)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))
}

pub async fn update_tv(
    State(mgr): State<Arc<AppManager>>,
    Path(id): Path<String>,
    Json(cfg): Json<TvConfig>,
) -> Result<Json<TvConfig>, (StatusCode, String)> {
    mgr.update_tv(&id, cfg)
        .await
        .map(Json)
        .map_err(|e| (StatusCode::NOT_FOUND, e.to_string()))
}

pub async fn delete_tv(
    State(mgr): State<Arc<AppManager>>,
    Path(id): Path<String>,
) -> Result<Json<Value>, (StatusCode, String)> {
    let ok = mgr
        .delete_tv(&id)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    Ok(Json(json!({ "ok": ok })))
}

pub async fn discover_tvs() -> Result<Json<Value>, (StatusCode, String)> {
    let found = discover_samsung_tvs()
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    Ok(Json(json!(found)))
}

pub async fn pair_tv(
    State(mgr): State<Arc<AppManager>>,
    Path(id): Path<String>,
) -> Result<Json<Value>, (StatusCode, String)> {
    match mgr.pair_tv(&id).await {
        Ok(res) => Ok(Json(json!(res))),
        Err(e) => Ok(Json(json!({
            "ok": false,
            "message": e.to_string()
        }))),
    }
}

pub async fn tv_status(
    State(mgr): State<Arc<AppManager>>,
    Path(id): Path<String>,
) -> Result<Json<Value>, (StatusCode, String)> {
    let st = mgr
        .tv_status(&id)
        .await
        .map_err(|e| (StatusCode::NOT_FOUND, e.to_string()))?;
    Ok(Json(json!(st)))
}

pub async fn tv_state(
    State(mgr): State<Arc<AppManager>>,
    Path(id): Path<String>,
) -> Result<Json<Value>, (StatusCode, String)> {
    let st = mgr
        .dashboard_state(&id)
        .await
        .map_err(|e| (StatusCode::NOT_FOUND, e.to_string()))?;
    Ok(Json(json!(st)))
}

#[derive(Deserialize)]
pub struct ArtworkIdReq {
    pub artwork_id: String,
}

pub async fn action_next(
    State(mgr): State<Arc<AppManager>>,
    Path(id): Path<String>,
) -> Result<Json<Value>, (StatusCode, String)> {
    let chosen = mgr
        .show_next_auto(&id)
        .await
        .map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;
    Ok(Json(json!({ "ok": true, "artwork_id": chosen })))
}

pub async fn action_show(
    State(mgr): State<Arc<AppManager>>,
    Path(id): Path<String>,
    Json(req): Json<ArtworkIdReq>,
) -> Result<Json<Value>, (StatusCode, String)> {
    mgr.show_artwork(&id, &req.artwork_id, true, "chosen manually".to_string())
        .await
        .map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;
    Ok(Json(json!({ "ok": true })))
}

pub async fn action_hide(
    State(mgr): State<Arc<AppManager>>,
    Path(id): Path<String>,
    Json(req): Json<ArtworkIdReq>,
) -> Result<Json<Value>, (StatusCode, String)> {
    mgr.hide_artwork(&id, &req.artwork_id)
        .await
        .map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;
    Ok(Json(json!({ "ok": true })))
}

pub async fn action_favorite(
    State(mgr): State<Arc<AppManager>>,
    Path(id): Path<String>,
    Json(req): Json<ArtworkIdReq>,
) -> Result<Json<Value>, (StatusCode, String)> {
    mgr.set_favorite(&id, &req.artwork_id, true)
        .await
        .map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;
    Ok(Json(json!({ "ok": true })))
}

pub async fn action_unfavorite(
    State(mgr): State<Arc<AppManager>>,
    Path(id): Path<String>,
    Json(req): Json<ArtworkIdReq>,
) -> Result<Json<Value>, (StatusCode, String)> {
    mgr.set_favorite(&id, &req.artwork_id, false)
        .await
        .map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;
    Ok(Json(json!({ "ok": true })))
}

pub async fn action_show_next(
    State(mgr): State<Arc<AppManager>>,
    Path(id): Path<String>,
    Json(req): Json<ArtworkIdReq>,
) -> Result<Json<Value>, (StatusCode, String)> {
    mgr.set_queued(&id, Some(req.artwork_id))
        .await
        .map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;
    Ok(Json(json!({ "ok": true })))
}

pub async fn action_clear_next(
    State(mgr): State<Arc<AppManager>>,
    Path(id): Path<String>,
) -> Result<Json<Value>, (StatusCode, String)> {
    mgr.set_queued(&id, None)
        .await
        .map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;
    Ok(Json(json!({ "ok": true })))
}

pub async fn action_forget_recent(
    State(mgr): State<Arc<AppManager>>,
    Path(id): Path<String>,
) -> Result<Json<Value>, (StatusCode, String)> {
    mgr.forget_recent(&id)
        .await
        .map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;
    Ok(Json(json!({ "ok": true })))
}

pub async fn action_power_off(
    State(mgr): State<Arc<AppManager>>,
    Path(id): Path<String>,
) -> Result<Json<Value>, (StatusCode, String)> {
    mgr.power_off_tv(&id)
        .await
        .map_err(|e| (StatusCode::BAD_GATEWAY, e.to_string()))?;
    Ok(Json(json!({ "ok": true })))
}

pub async fn action_wake(
    State(mgr): State<Arc<AppManager>>,
    Path(id): Path<String>,
) -> Result<Json<Value>, (StatusCode, String)> {
    mgr.wake_tv(&id)
        .await
        .map_err(|e| (StatusCode::BAD_GATEWAY, e.to_string()))?;
    Ok(Json(json!({ "ok": true })))
}

#[derive(Deserialize)]
pub struct PatchSettingsReq {
    pub rotation: Option<bool>,
    pub settings: Option<Settings>,
    pub tv: Option<Value>,
}

pub async fn patch_settings(
    State(mgr): State<Arc<AppManager>>,
    Path(id): Path<String>,
    Json(req): Json<PatchSettingsReq>,
) -> Result<Json<Value>, (StatusCode, String)> {
    mgr.patch_tv_settings(&id, req.rotation, req.settings, req.tv)
        .await
        .map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;
    Ok(Json(json!({ "ok": true })))
}
