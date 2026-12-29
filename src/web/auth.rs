use std::sync::Arc;

use anyhow::Result;
use argon2::password_hash::rand_core::OsRng;
use argon2::password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString};
use argon2::Argon2;
use axum::extract::{Request, State};
use axum::http::{header, StatusCode};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use hmac::{Hmac, Mac};
use sha2::Sha256;

use crate::manager::AppManager;

pub const COOKIE_NAME: &str = "fom_session";

type HmacSha256 = Hmac<Sha256>;

pub fn hash_password(plain: &str) -> Result<String> {
    let salt = SaltString::generate(&mut OsRng);
    let hash = Argon2::default()
        .hash_password(plain.as_bytes(), &salt)
        .map_err(|e| anyhow::anyhow!("argon2 hash error: {e}"))?
        .to_string();
    Ok(hash)
}

pub fn verify_password(plain: &str, hash: &str) -> bool {
    let Ok(parsed) = PasswordHash::new(hash) else {
        return false;
    };
    Argon2::default()
        .verify_password(plain.as_bytes(), &parsed)
        .is_ok()
}

pub fn make_session_token(secret: &str) -> String {
    let mut mac = HmacSha256::new_from_slice(secret.as_bytes()).expect("hmac key");
    mac.update(b"frame-of-mind-authenticated-v1");
    URL_SAFE_NO_PAD.encode(mac.finalize().into_bytes())
}

pub fn is_request_authenticated(req: &Request, secret: &str) -> bool {
    let expected = make_session_token(secret);
    let Some(cookie_hdr) = req.headers().get(header::COOKIE).and_then(|v| v.to_str().ok()) else {
        return false;
    };
    for part in cookie_hdr.split(';') {
        let kv = part.trim();
        if let Some(val) = kv.strip_prefix(&format!("{COOKIE_NAME}=")) {
            if val == expected {
                return true;
            }
        }
    }
    false
}

pub async fn auth_middleware(
    State(mgr): State<Arc<AppManager>>,
    req: Request,
    next: Next,
) -> Response {
    let path = req.uri().path();
    // Always allow auth endpoints, health, and static web shell
    if !path.starts_with("/api/")
        || path.starts_with("/api/auth/")
        || path == "/api/health"
    {
        return next.run(req).await;
    }

    let (enabled, secret) = {
        let cfg = mgr.config.read().await;
        (
            cfg.auth_enabled && cfg.auth_password_hash.is_some(),
            cfg.session_secret.clone(),
        )
    };
    if !enabled || is_request_authenticated(&req, &secret) {
        return next.run(req).await;
    }

    (StatusCode::UNAUTHORIZED, "Authentication required").into_response()
}
