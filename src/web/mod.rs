pub mod auth;
pub mod routes_personal;
pub mod routes_system;
pub mod routes_tv;
pub mod sse;

use std::sync::Arc;

use axum::extract::DefaultBodyLimit;
use axum::http::{header, StatusCode, Uri};
use axum::middleware;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, patch, post, put};
use axum::Router;
use rust_embed::RustEmbed;
use tower_http::cors::CorsLayer;

use crate::manager::AppManager;

#[derive(RustEmbed)]
#[folder = "web/dist/"]
struct WebAssets;

async fn static_handler(uri: Uri) -> Response {
    let path = uri.path().trim_start_matches('/');
    let path = if path.is_empty() { "index.html" } else { path };

    if let Some(file) = WebAssets::get(path) {
        let mime = mime_guess::from_path(path).first_or_octet_stream();
        return ([(header::CONTENT_TYPE, mime.as_ref())], file.data).into_response();
    }
    // SPA fallback to index.html for client-side routes
    if let Some(index) = WebAssets::get("index.html") {
        return ([(header::CONTENT_TYPE, "text/html; charset=utf-8")], index.data).into_response();
    }
    (StatusCode::NOT_FOUND, "Web UI assets not built").into_response()
}

pub fn build_router(mgr: Arc<AppManager>) -> Router {
    Router::new()
        // Health & Auth
        .route("/api/health", get(routes_system::health))
        .route("/api/auth/status", get(routes_system::auth_status))
        .route("/api/auth/login", post(routes_system::auth_login))
        .route("/api/auth/logout", post(routes_system::auth_logout))
        // Realtime SSE
        .route("/api/events", get(sse::sse_handler))
        // Multi-TV
        .route("/api/tvs", get(routes_tv::list_tvs).post(routes_tv::create_tv))
        .route("/api/tvs/discover", get(routes_tv::discover_tvs))
        .route(
            "/api/tvs/{id}",
            put(routes_tv::update_tv).delete(routes_tv::delete_tv),
        )
        .route("/api/tvs/{id}/pair", post(routes_tv::pair_tv))
        .route("/api/tvs/{id}/status", get(routes_tv::tv_status))
        .route("/api/tvs/{id}/state", get(routes_tv::tv_state))
        .route("/api/tvs/{id}/settings", patch(routes_tv::patch_settings))
        .route("/api/tvs/{id}/actions/next", post(routes_tv::action_next))
        .route("/api/tvs/{id}/actions/show", post(routes_tv::action_show))
        .route("/api/tvs/{id}/actions/hide", post(routes_tv::action_hide))
        .route(
            "/api/tvs/{id}/actions/favorite",
            post(routes_tv::action_favorite),
        )
        .route(
            "/api/tvs/{id}/actions/unfavorite",
            post(routes_tv::action_unfavorite),
        )
        .route(
            "/api/tvs/{id}/actions/show-next",
            post(routes_tv::action_show_next),
        )
        .route(
            "/api/tvs/{id}/actions/clear-next",
            post(routes_tv::action_clear_next),
        )
        .route(
            "/api/tvs/{id}/actions/forget-recent",
            post(routes_tv::action_forget_recent),
        )
        .route(
            "/api/tvs/{id}/actions/power-off",
            post(routes_tv::action_power_off),
        )
        .route(
            "/api/tvs/{id}/actions/wake",
            post(routes_tv::action_wake),
        )
        // Catalog & Media
        .route("/api/catalog", get(routes_system::get_catalog))
        .route("/api/catalog/refresh", post(routes_system::refresh_catalog))
        .route("/media/images/{file}", get(routes_system::serve_image))
        .route("/media/thumbs/{file}", get(routes_system::serve_thumb))
        // Personal Photos (allow up to 50MB uploads)
        .route(
            "/api/personal",
            get(routes_personal::list_personal)
                .post(routes_personal::upload_personal)
                .layer(DefaultBodyLimit::max(50 * 1024 * 1024)),
        )
        .route(
            "/api/personal/{id}",
            put(routes_personal::update_personal).delete(routes_personal::delete_personal),
        )
        // System, Weather & Notifications
        .route(
            "/api/system/config",
            get(routes_system::get_system_config).put(routes_system::put_system_config),
        )
        .route("/api/weather/search", get(routes_system::weather_search))
        .route("/api/notify/test", post(routes_system::notify_test))
        // Auth middleware + CORS
        .layer(middleware::from_fn_with_state(
            Arc::clone(&mgr),
            auth::auth_middleware,
        ))
        .layer(CorsLayer::permissive())
        // Embedded Web UI fallback
        .fallback(static_handler)
        .with_state(mgr)
}
