use std::fs;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use anyhow::{anyhow, bail, Context, Result};
use async_trait::async_trait;
use base64::engine::general_purpose::STANDARD as BASE64;
use base64::Engine;
use futures_util::{SinkExt, StreamExt};
use reqwest::Client;
use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::pki_types::{CertificateDer, ServerName, UnixTime};
use rustls::{DigitallySignedStruct, SignatureScheme};
use serde::Deserialize;
use serde_json::{json, Value};
use tokio::io::AsyncWriteExt;
use tokio::net::TcpStream;
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::{connect_async_tls_with_config, Connector};

use crate::models::{ApiMode, TvConfig};

use super::{DisplayDriver, PairResult, TvStatus};

const APP_NAME: &str = "Frame of Mind RS";

/// Accept Samsung TV's self-signed TLS certificate on LAN port 8002.
#[derive(Debug)]
struct NoCertVerification;

impl ServerCertVerifier for NoCertVerification {
    fn verify_server_cert(
        &self,
        _end_entity: &CertificateDer<'_>,
        _intermediates: &[CertificateDer<'_>],
        _server_name: &ServerName<'_>,
        _ocsp_response: &[u8],
        _now: UnixTime,
    ) -> Result<ServerCertVerified, rustls::Error> {
        Ok(ServerCertVerified::assertion())
    }

    fn verify_tls12_signature(
        &self,
        _message: &[u8],
        _cert: &CertificateDer<'_>,
        _dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        Ok(HandshakeSignatureValid::assertion())
    }

    fn verify_tls13_signature(
        &self,
        _message: &[u8],
        _cert: &CertificateDer<'_>,
        _dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        Ok(HandshakeSignatureValid::assertion())
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        vec![
            SignatureScheme::RSA_PKCS1_SHA256,
            SignatureScheme::RSA_PKCS1_SHA384,
            SignatureScheme::RSA_PKCS1_SHA512,
            SignatureScheme::ECDSA_NISTP256_SHA256,
            SignatureScheme::ECDSA_NISTP384_SHA384,
            SignatureScheme::RSA_PSS_SHA256,
            SignatureScheme::RSA_PSS_SHA384,
            SignatureScheme::RSA_PSS_SHA512,
            SignatureScheme::ED25519,
        ]
    }
}

#[allow(deprecated)]
fn tls_connector() -> Connector {
    let provider = rustls::crypto::ring::default_provider();
    let cfg = rustls::ClientConfig::builder_with_provider(Arc::new(provider))
        .with_safe_default_protocol_versions()
        .expect("tls versions")
        .dangerous()
        .with_custom_certificate_verifier(Arc::new(NoCertVerification))
        .with_no_client_auth();
    Connector::Rustls(Arc::new(cfg))
}

#[derive(Deserialize)]
struct RestApiV2 {
    device: Option<RestDevice>,
}

#[derive(Deserialize)]
struct RestDevice {
    #[serde(rename = "PowerState")]
    power_state: Option<String>,
    #[serde(rename = "modelName")]
    model_name: Option<String>,
    #[serde(rename = "FrameTVSupport")]
    frame_tv_support: Option<String>,
    #[serde(rename = "wifiMac")]
    wifi_mac: Option<String>,
}

#[derive(Debug, Default, Clone)]
pub struct SamsungFrameDriver;

impl SamsungFrameDriver {
    fn ws_url(tv: &TvConfig, channel: &str) -> String {
        let name_b64 = BASE64.encode(APP_NAME);
        let scheme = if tv.port == 8001 { "ws" } else { "wss" };
        let mut url = format!("{scheme}://{}:{}/api/v2/channels/{channel}?name={name_b64}", tv.ip, tv.port);
        if let Some(tok) = tv.token.as_deref().filter(|t| !t.trim().is_empty()) {
            url.push_str(&format!("&token={}", tok.trim()));
        }
        url
    }

    async fn connect_channel(
        tv: &TvConfig,
        channel: &str,
        timeout_secs: u64,
    ) -> Result<(
        tokio_tungstenite::WebSocketStream<
            tokio_tungstenite::MaybeTlsStream<TcpStream>,
        >,
        Option<String>,
    )> {
        if tv.ip.trim().is_empty() {
            bail!("TV IP address is not configured");
        }
        let url = Self::ws_url(tv, channel);
        let connector = if tv.port == 8001 {
            None
        } else {
            Some(tls_connector())
        };
        let (mut ws, _) = tokio::time::timeout(
            Duration::from_secs(timeout_secs),
            connect_async_tls_with_config(&url, None, false, connector),
        )
        .await
        .context("WebSocket connect timed out")?
        .with_context(|| format!("WebSocket connect to {} failed", tv.ip))?;

        // Wait for ms.channel.connect (which may include a new pairing token)
        let deadline = tokio::time::Instant::now() + Duration::from_secs(timeout_secs);
        let mut token = None;
        while tokio::time::Instant::now() < deadline {
            let rem = deadline.saturating_duration_since(tokio::time::Instant::now());
            match tokio::time::timeout(rem, ws.next()).await {
                Ok(Some(Ok(Message::Text(txt)))) => {
                    tracing::debug!(tv = %tv.ip, msg = %txt, "TV WS handshake frame");
                    if let Ok(val) = serde_json::from_str::<Value>(&txt) {
                        let ev = val.get("event").and_then(|v| v.as_str()).unwrap_or("");
                        if ev == "ms.channel.connect" {
                            token = val
                                .pointer("/data/token")
                                .and_then(|v| v.as_str())
                                .map(String::from);
                            return Ok((ws, token));
                        } else if ev == "ms.channel.unauthorized" {
                            bail!("TV rejected connection (unauthorized) — please re-pair and press Allow on TV");
                        } else if ev == "ms.channel.timeOut" {
                            bail!("TV pairing timed out — please press Allow on TV screen");
                        }
                    }
                }
                Ok(Some(Ok(Message::Ping(p)))) => {
                    let _ = ws.send(Message::Pong(p)).await;
                }
                Ok(Some(Err(e))) => bail!("TV WebSocket error: {e}"),
                Ok(None) => bail!("TV closed WebSocket during handshake"),
                Err(_) => break,
                _ => {}
            }
        }
        Ok((ws, token))
    }

    async fn send_art_request(
        ws: &mut tokio_tungstenite::WebSocketStream<
            tokio_tungstenite::MaybeTlsStream<TcpStream>,
        >,
        payload: Value,
    ) -> Result<()> {
        let msg = json!({
            "method": "ms.channel.emit",
            "params": {
                "event": "art_app_request",
                "to": "host",
                "data": payload.to_string()
            }
        });
        tracing::debug!(payload = %payload, "Sending art_app_request");
        ws.send(Message::Text(msg.to_string().into())).await?;
        Ok(())
    }

    async fn read_art_event(
        ws: &mut tokio_tungstenite::WebSocketStream<
            tokio_tungstenite::MaybeTlsStream<TcpStream>,
        >,
        expected_events: &[&str],
        timeout_secs: u64,
    ) -> Result<Value> {
        let deadline = tokio::time::Instant::now() + Duration::from_secs(timeout_secs);
        while tokio::time::Instant::now() < deadline {
            let rem = deadline.saturating_duration_since(tokio::time::Instant::now());
            match tokio::time::timeout(rem, ws.next()).await {
                Ok(Some(Ok(Message::Text(txt)))) => {
                    tracing::debug!(msg = %txt, "TV Art WS frame");
                    let Ok(outer) = serde_json::from_str::<Value>(&txt) else {
                        continue;
                    };
                    if outer.get("event").and_then(|v| v.as_str()) != Some("d2d_service_message") {
                        continue;
                    }
                    let Some(inner_str) = outer.get("data").and_then(|v| v.as_str()) else {
                        continue;
                    };
                    let Ok(inner) = serde_json::from_str::<Value>(inner_str) else {
                        continue;
                    };
                    let ev = inner.get("event").and_then(|v| v.as_str()).unwrap_or("");
                    if ev == "error" {
                        let details = inner
                            .get("error_detail")
                            .or_else(|| inner.get("error_code"))
                            .map(|v| v.to_string())
                            .unwrap_or_else(|| inner.to_string());
                        bail!("Samsung Art API error: {details}");
                    }
                    if expected_events.is_empty() || expected_events.contains(&ev) {
                        return Ok(inner);
                    }
                }
                Ok(Some(Ok(Message::Ping(p)))) => {
                    let _ = ws.send(Message::Pong(p)).await;
                }
                Ok(Some(Err(e))) => bail!("Art WS read error: {e}"),
                Ok(None) => bail!("Art WS closed unexpectedly"),
                Err(_) => break,
                _ => {}
            }
        }
        bail!(
            "Timed out waiting for Samsung Art event {:?}",
            expected_events
        )
    }

    async fn detect_api_mode(
        ws: &mut tokio_tungstenite::WebSocketStream<
            tokio_tungstenite::MaybeTlsStream<TcpStream>,
        >,
        configured: ApiMode,
    ) -> ApiMode {
        if configured != ApiMode::Auto {
            return configured;
        }
        let req_id = uuid::Uuid::new_v4().to_string();
        let req = json!({
            "request": "get_api_version",
            "id": req_id
        });
        if Self::send_art_request(ws, req).await.is_ok() {
            if let Ok(resp) = Self::read_art_event(ws, &["api_version", "get_api_version"], 4).await
            {
                if let Some(ver) = resp.get("version").and_then(|v| v.as_str()) {
                    if let Some(major) = ver.split('.').next().and_then(|s| s.parse::<u32>().ok()) {
                        return if major >= 4 {
                            ApiMode::V4
                        } else {
                            ApiMode::Legacy
                        };
                    }
                }
            }
        }
        ApiMode::V4
    }

    async fn rest_status(tv: &TvConfig) -> Result<(bool, bool, Option<String>)> {
        if tv.ip.trim().is_empty() {
            return Ok((false, false, None));
        }
        let client = Client::builder().timeout(Duration::from_secs(4)).build()?;
        let url = format!("http://{}:8001/api/v2/", tv.ip.trim());
        let resp = match client.get(&url).send().await {
            Ok(r) if r.status().is_success() => r,
            _ => return Ok((false, false, None)),
        };
        let info: RestApiV2 = resp.json().await.unwrap_or(RestApiV2 { device: None });
        let power = info
            .device
            .as_ref()
            .and_then(|d| d.power_state.as_deref())
            .unwrap_or("unknown");
        let is_frame = info
            .device
            .as_ref()
            .and_then(|d| d.frame_tv_support.as_deref())
            .is_some_and(|v| v.eq_ignore_ascii_case("true"));
        let model = info.device.as_ref().and_then(|d| d.model_name.clone());
        // Samsung The Frame responds to Art Mode even in standby when FrameTVSupport is true
        let online =
            power.eq_ignore_ascii_case("on") || (is_frame && power.eq_ignore_ascii_case("standby"));
        Ok((online, is_frame, model))
    }

    /// Query actual Art Mode status (and current artwork content_id when in Art Mode)
    /// via the `com.samsung.art-app` WebSocket channel.
    /// Fails safe to `(false, None)` on error/timeout so we never power off an active TV.
    async fn query_art_mode_info(tv: &TvConfig) -> (bool, Option<String>) {
        let Ok((mut ws, _)) = Self::connect_channel(tv, "com.samsung.art-app", 5).await else {
            tracing::debug!(tv = %tv.name, ip = %tv.ip, "Art WS connect failed while checking Art Mode status");
            return (false, None);
        };

        let status_req = json!({
            "request": "get_artmode_status",
            "id": uuid::Uuid::new_v4().to_string()
        });
        if Self::send_art_request(&mut ws, status_req).await.is_err() {
            return (false, None);
        }
        let Ok(resp) =
            Self::read_art_event(&mut ws, &["artmode_status", "get_artmode_status"], 5).await
        else {
            tracing::debug!(tv = %tv.name, ip = %tv.ip, "Timed out reading get_artmode_status");
            return (false, None);
        };

        let in_art_mode = resp
            .get("value")
            .or_else(|| resp.get("status"))
            .and_then(|v| v.as_str())
            .is_some_and(|s| s.eq_ignore_ascii_case("on"));

        if !in_art_mode {
            return (false, None);
        }

        let current_req = json!({
            "request": "get_current_artwork",
            "id": uuid::Uuid::new_v4().to_string()
        });
        let current_artwork = if Self::send_art_request(&mut ws, current_req).await.is_ok() {
            Self::read_art_event(&mut ws, &["get_current_artwork", "current_artwork"], 4)
                .await
                .ok()
                .and_then(|v| {
                    v.get("content_id")
                        .and_then(|c| c.as_str())
                        .map(String::from)
                })
        } else {
            None
        };

        (true, current_artwork)
    }
}

#[async_trait]
impl DisplayDriver for SamsungFrameDriver {
    async fn status(&self, tv: &TvConfig) -> Result<TvStatus> {
        let (online, is_frame, model) = Self::rest_status(tv).await?;
        let (art_mode, current_artwork) = if online && is_frame {
            Self::query_art_mode_info(tv).await
        } else {
            (false, None)
        };
        Ok(TvStatus {
            online,
            art_mode,
            current_artwork,
            model,
            api_mode: tv.api_mode,
        })
    }

    async fn pair(&self, tv: &TvConfig) -> Result<PairResult> {
        // Fetch wifiMac from REST API v2 if available
        let mut discovered_mac = None;
        if let Ok(client) = Client::builder().timeout(Duration::from_secs(4)).build() {
            let url = format!("http://{}:8001/api/v2/", tv.ip.trim());
            if let Ok(resp) = client.get(&url).send().await {
                if let Ok(info) = resp.json::<RestApiV2>().await {
                    discovered_mac = info.device.and_then(|d| d.wifi_mac);
                }
            }
        }

        // Connect to samsung.remote.control first (triggers Allow dialog & returns token)
        let (_remote_ws, token) =
            Self::connect_channel(tv, "samsung.remote.control", 25).await?;

        // Detect Art API version on com.samsung.art-app
        let mut tv_with_tok = tv.clone();
        if let Some(ref t) = token {
            tv_with_tok.token = Some(t.clone());
        }
        let detected = match Self::connect_channel(&tv_with_tok, "com.samsung.art-app", 10).await {
            Ok((mut art_ws, _)) => Self::detect_api_mode(&mut art_ws, tv.api_mode).await,
            Err(_) => tv.api_mode,
        };

        Ok(PairResult {
            ok: true,
            message: "Paired with Samsung The Frame".to_string(),
            token: token.or_else(|| tv.token.clone()),
            mac: discovered_mac.or_else(|| tv.mac.clone()),
            api_mode: detected,
        })
    }

    async fn upload_image(&self, tv: &TvConfig, image_path: &Path) -> Result<String> {
        let bytes = fs::read(image_path)
            .with_context(|| format!("failed to read image {}", image_path.display()))?;
        let file_size = bytes.len();

        let (mut ws, _) = Self::connect_channel(tv, "com.samsung.art-app", 12).await?;
        let mode = Self::detect_api_mode(&mut ws, tv.api_mode).await;

        let req_id = uuid::Uuid::new_v4().to_string();
        let conn_id = rand::random::<u32>();
        let date_str = chrono::Local::now().format("%Y:%m:%d %H:%M:%S").to_string();

        let req = match mode {
            ApiMode::Legacy => json!({
                "request": "send_image",
                "file_type": "jpg",
                "request_id": req_id,
                "id": req_id,
                "conn_info": {
                    "d2d_mode": "socket",
                    "connection_id": conn_id,
                    "id": req_id
                },
                "image_date": date_str,
                "matte_id": "none",
                "file_size": file_size
            }),
            _ => json!({
                "request": "send_image",
                "file_type": "jpg",
                "request_id": req_id,
                "id": req_id,
                "conn_info": {
                    "d2d_mode": "socket",
                    "connection_id": conn_id,
                    "id": req_id
                },
                "image_date": date_str,
                "matte_id": "none",
                "portrait_matte_id": "none",
                "file_size": file_size
            }),
        };

        Self::send_art_request(&mut ws, req).await?;
        let ready = Self::read_art_event(&mut ws, &["ready_to_use"], 15).await?;
        let conn_info: Value = match ready.get("conn_info") {
            Some(Value::String(s)) => serde_json::from_str(s)
                .with_context(|| format!("invalid conn_info JSON string: {s}"))?,
            Some(obj @ Value::Object(_)) => obj.clone(),
            _ => bail!("missing conn_info in ready_to_use: {ready}"),
        };
        tracing::info!(tv = %tv.name, conn_info = %conn_info, "Samsung D2D ready_to_use");

        let d2d_ip = conn_info
            .get("ip")
            .and_then(|v| v.as_str())
            .filter(|s| !s.is_empty())
            .unwrap_or(&tv.ip);
        let d2d_port = conn_info
            .get("port")
            .and_then(|v| {
                v.as_u64()
                    .or_else(|| v.as_str().and_then(|s| s.parse::<u64>().ok()))
            })
            .ok_or_else(|| anyhow!("missing port in conn_info: {conn_info}"))?
            as u16;
        let sec_key = conn_info
            .get("key")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        let secured = conn_info
            .get("secured")
            .and_then(|v| {
                v.as_bool()
                    .or_else(|| v.as_str().map(|s| s.eq_ignore_ascii_case("true")))
            })
            .unwrap_or(false);

        // Build D2D socket header + JPEG payload
        let header = json!({
            "num": 0,
            "total": 1,
            "fileLength": file_size,
            "fileName": "dummy",
            "fileType": "jpg",
            "secKey": sec_key,
            "version": "0.0.1"
        })
        .to_string();
        let header_bytes = header.as_bytes();
        let header_len = (header_bytes.len() as u32).to_be_bytes();

        let addr = format!("{d2d_ip}:{d2d_port}");
        let tcp = tokio::time::timeout(Duration::from_secs(10), TcpStream::connect(&addr))
            .await
            .context("D2D TCP connect timed out")?
            .with_context(|| format!("D2D TCP connect to {addr} failed"))?;

        if secured {
            #[allow(deprecated)]
            let provider = rustls::crypto::ring::default_provider();
            let cfg = rustls::ClientConfig::builder_with_provider(Arc::new(provider))
                .with_safe_default_protocol_versions()?
                .dangerous()
                .with_custom_certificate_verifier(Arc::new(NoCertVerification))
                .with_no_client_auth();
            let connector = tokio_rustls_connect(cfg, d2d_ip, tcp).await?;
            let mut tls_stream = connector;
            tls_stream.write_all(&header_len).await?;
            tls_stream.write_all(header_bytes).await?;
            tls_stream.write_all(&bytes).await?;
            tls_stream.flush().await?;
        } else {
            let mut stream = tcp;
            stream.write_all(&header_len).await?;
            stream.write_all(header_bytes).await?;
            stream.write_all(&bytes).await?;
            stream.flush().await?;
        }

        // Wait for image_added event carrying content_id
        let added = Self::read_art_event(&mut ws, &["image_added"], 30).await?;
        let content_id = added
            .get("content_id")
            .and_then(|v| v.as_str())
            .ok_or_else(|| anyhow!("missing content_id in image_added event"))?
            .to_string();

        // Explicitly select the newly uploaded image so it shows immediately
        let _ = Self::send_art_request(
            &mut ws,
            json!({
                "request": "select_image",
                "content_id": content_id,
                "category_id": "MY-C0002",
                "show": true,
                "id": uuid::Uuid::new_v4().to_string()
            }),
        )
        .await;

        Ok(content_id)
    }

    async fn select_image(&self, tv: &TvConfig, content_id: &str) -> Result<()> {
        let (mut ws, _) = Self::connect_channel(tv, "com.samsung.art-app", 12).await?;
        let req = json!({
            "request": "select_image",
            "content_id": content_id,
            "category_id": "MY-C0002",
            "show": true,
            "id": uuid::Uuid::new_v4().to_string()
        });
        Self::send_art_request(&mut ws, req).await?;
        let _ = Self::read_art_event(&mut ws, &["image_selected", "select_image"], 10).await?;
        Ok(())
    }

    async fn delete_image(&self, tv: &TvConfig, content_id: &str) -> Result<()> {
        let (mut ws, _) = Self::connect_channel(tv, "com.samsung.art-app", 12).await?;
        let req = json!({
            "request": "delete_image_list",
            "content_id_list": [{ "content_id": content_id }],
            "id": uuid::Uuid::new_v4().to_string()
        });
        Self::send_art_request(&mut ws, req).await?;
        let _ = Self::read_art_event(&mut ws, &["image_deleted", "delete_image_list"], 10).await;
        Ok(())
    }

    /// Full power off (deep standby): hold KEY_POWER continuously (repeated Press every 200ms
    /// for 4.2s, then Release) so 2022-2026 Tizen Frame TVs shut down completely instead of
    /// toggling Art Mode.
    async fn power_off_full(&self, tv: &TvConfig) -> Result<()> {
        let (mut ws, _) = Self::connect_channel(tv, "samsung.remote.control", 10).await?;

        let press = json!({
            "method": "ms.remote.control",
            "params": {
                "Cmd": "Press",
                "DataOfCmd": "KEY_POWER",
                "Option": "false",
                "TypeOfRemote": "SendRemoteKey"
            }
        })
        .to_string();

        // Keep sending Press every 200ms for 4.2s (21 ticks) so Tizen 2024-2026 registers a true long-press
        for _ in 0..21 {
            if ws.send(Message::Text(press.clone().into())).await.is_err() {
                break;
            }
            tokio::time::sleep(Duration::from_millis(200)).await;
        }

        let release = json!({
            "method": "ms.remote.control",
            "params": {
                "Cmd": "Release",
                "DataOfCmd": "KEY_POWER",
                "Option": "false",
                "TypeOfRemote": "SendRemoteKey"
            }
        });
        let _ = ws.send(Message::Text(release.to_string().into())).await;
        tracing::info!(tv = %tv.name, ip = %tv.ip, "Sent full power-off (4.2s continuous KEY_POWER hold)");
        Ok(())
    }

    /// Wake TV from deep standby via Wake-on-LAN (MAC) and enable Art Mode so default
    /// Art Mode + motion sensor behavior resumes.
    async fn wake_to_art_mode(&self, tv: &TvConfig) -> Result<()> {
        if let Some(mac) = tv.mac.as_deref().filter(|m| !m.trim().is_empty()) {
            send_wol_magic_packet(mac).await?;
            tracing::info!(tv = %tv.name, mac = %mac, "Sent Wake-on-LAN magic packet");
        }

        // Wait up to 12 seconds for TV network stack to come online
        let mut online = false;
        for _ in 0..6 {
            if let Ok((is_online, _, _)) = Self::rest_status(tv).await {
                if is_online {
                    online = true;
                    break;
                }
            }
            tokio::time::sleep(Duration::from_secs(2)).await;
        }

        if online {
            if let Ok((mut ws, _)) = Self::connect_channel(tv, "com.samsung.art-app", 10).await {
                let req = json!({
                    "request": "set_artmode_status",
                    "value": "on",
                    "id": uuid::Uuid::new_v4().to_string()
                });
                let _ = Self::send_art_request(&mut ws, req).await;
                let _ = Self::read_art_event(&mut ws, &["artmode_status", "set_artmode_status"], 6).await;
                tracing::info!(tv = %tv.name, "Resumed Art Mode after power-off window");
            }
        }
        Ok(())
    }
}

/// Send Wake-on-LAN magic packet (6x 0xFF + 16x MAC) to UDP broadcast 255.255.255.255:9.
async fn send_wol_magic_packet(mac: &str) -> Result<()> {
    let hex_clean: String = mac
        .chars()
        .filter(|c| c.is_ascii_hexdigit())
        .collect();
    if hex_clean.len() != 12 {
        bail!("Invalid MAC address for Wake-on-LAN: {mac}");
    }
    let mut mac_bytes = [0u8; 6];
    for i in 0..6 {
        mac_bytes[i] = u8::from_str_radix(&hex_clean[i * 2..i * 2 + 2], 16)?;
    }
    let mut packet = [0xFFu8; 102];
    for i in 0..16 {
        let start = 6 + i * 6;
        packet[start..start + 6].copy_from_slice(&mac_bytes);
    }

    let socket = tokio::net::UdpSocket::bind("0.0.0.0:0").await?;
    socket.set_broadcast(true)?;
    for _ in 0..3 {
        socket.send_to(&packet, "255.255.255.255:9").await?;
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
    Ok(())
}

/// TLS client helper for secured D2D upload sockets (Samsung The Frame 2022+).
async fn tokio_rustls_connect(
    cfg: rustls::ClientConfig,
    ip: &str,
    tcp: TcpStream,
) -> Result<tokio_rustls::client::TlsStream<TcpStream>> {
    let connector = tokio_rustls::TlsConnector::from(Arc::new(cfg));
    let server_name = ServerName::try_from(ip.to_string())
        .or_else(|_| ServerName::try_from("samsung.local".to_string()))?;
    let tls_stream = connector.connect(server_name, tcp).await?;
    Ok(tls_stream)
}
