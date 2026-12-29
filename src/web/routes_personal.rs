use std::sync::Arc;

use axum::extract::{Multipart, Path, State};
use axum::http::StatusCode;
use axum::Json;
use serde_json::{json, Value};

use crate::catalog::personal::{PersonalUpdateMeta, PersonalUploadMeta};
use crate::manager::AppManager;
use crate::models::{ArtworkSummary, FitMode};

pub async fn list_personal(State(mgr): State<Arc<AppManager>>) -> Json<Vec<ArtworkSummary>> {
    let lang = mgr.config.read().await.language.clone();
    let list = mgr.personal_works.read().await;
    let summaries = list
        .iter()
        .map(|a| a.to_summary(&lang, false, &a.tier))
        .collect();
    Json(summaries)
}

pub async fn upload_personal(
    State(mgr): State<Arc<AppManager>>,
    mut multipart: Multipart,
) -> Result<Json<ArtworkSummary>, (StatusCode, String)> {
    let mut file_bytes: Option<Vec<u8>> = None;
    let mut meta = PersonalUploadMeta {
        tier: "a".to_string(),
        ..Default::default()
    };

    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?
    {
        let name = field.name().unwrap_or("").to_string();
        if name == "file" {
            let bytes = field
                .bytes()
                .await
                .map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;
            file_bytes = Some(bytes.to_vec());
        } else {
            let text = field
                .text()
                .await
                .map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;
            match name.as_str() {
                "title" => meta.title = text,
                "artist" => meta.artist = text,
                "description" => meta.description = Some(text),
                "fit_mode" => {
                    meta.fit_mode = if text == "fit" {
                        FitMode::Fit
                    } else {
                        FitMode::Fill
                    };
                }
                "matte_color" => meta.matte_color = Some(text),
                "tier" => meta.tier = text,
                "seasons" => {
                    meta.seasons = serde_json::from_str(&text).unwrap_or_default();
                }
                "weather" => {
                    meta.weather = serde_json::from_str(&text).unwrap_or_default();
                }
                "occasions" => {
                    meta.occasions = serde_json::from_str(&text).unwrap_or_default();
                }
                "subjects" => {
                    meta.subjects = serde_json::from_str(&text).unwrap_or_default();
                }
                _ => {}
            }
        }
    }

    let raw = file_bytes.ok_or((StatusCode::BAD_REQUEST, "Missing file field".to_string()))?;
    let art = mgr
        .upload_personal_photo(raw, meta)
        .await
        .map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;
    let lang = mgr.config.read().await.language.clone();
    Ok(Json(art.to_summary(&lang, false, &art.tier)))
}

pub async fn update_personal(
    State(mgr): State<Arc<AppManager>>,
    Path(id): Path<String>,
    Json(patch): Json<PersonalUpdateMeta>,
) -> Result<Json<ArtworkSummary>, (StatusCode, String)> {
    let updated = mgr
        .edit_personal_photo(&id, patch)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .ok_or((StatusCode::NOT_FOUND, "Personal photo not found".to_string()))?;
    let lang = mgr.config.read().await.language.clone();
    Ok(Json(updated.to_summary(&lang, false, &updated.tier)))
}

pub async fn delete_personal(
    State(mgr): State<Arc<AppManager>>,
    Path(id): Path<String>,
) -> Result<Json<Value>, (StatusCode, String)> {
    let ok = mgr
        .remove_personal_photo(&id)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    Ok(Json(json!({ "ok": ok })))
}
