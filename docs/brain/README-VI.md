# Project Brain — Frame of Mind RS (`frame-of-mind-rs`)

[English](README.md) | **Tiếng Việt**

Bảng định tuyến nhanh cho AI Agent & Developer trong bản **Standalone Docker (Rust + Embedded Preact SPA)**:

| Nhóm tác vụ | File & Vị trí |
|---|---|
| **Hằng số & Data Models** (`TV_KEEP=8`, `CACHE_KEEP=24`, `THUMB_KEEP=400`, `TvConfig`, `TvState`, `PowerSchedule`, `Artwork`) | `src/models.rs` |
| **Cấu hình toàn cục & Atomic JSON I/O** (`/data/config.json`, `/data/tvs/*.json`) | `src/config.rs` |
| **Thuật toán chọn tranh (6 bước, weights, conflicts, occasions)** | `src/core/selection.rs`, `tests/selection_tests.rs` |
| **Lịch Âm Việt Nam (Tết, Trung Thu) & Easter** | `src/core/lunar.rs` |
| **Ánh xạ thời tiết (WMO / OWM / Beaufort / Nhiệt độ)** | `src/core/forecast.rs`, `src/weather/` |
| **Phân tích màu CIELAB / K-Means++** | `src/core/colors.rs` |
| **Nguồn Catalog (Remote R2 / Local Folder) & Prune Cache** | `src/catalog/source.rs` |
| **Upload ảnh cá nhân (Fill/Fit 4K, Thumb 480px, Tags)** | `src/catalog/personal.rs`, `src/web/routes_personal.rs` |
| **Samsung The Frame Driver (WSS:8002, Art API v4/legacy, D2D TCP/TLS), SSDP & WoL** | `src/tv/samsung_frame.rs`, `src/tv/discovery.rs`, `src/tv/mod.rs` |
| **Multi-TV Manager, Scheduler (Daily/Power Schedule/1h/24h/15m) & Retry** | `src/manager/mod.rs` |
| **Thông báo Telegram Bot (Skip/Hide inline) & Webhook** | `src/notify/telegram.rs`, `src/notify/webhook.rs` |
| **Axum REST API, SSE & Optional Auth (Argon2/HMAC)** | `src/web/mod.rs`, `src/web/auth.rs`, `src/web/sse.rs`, `src/web/routes_*.rs` |
| **Web Front-end SPA (Preact + TS, VI/EN, Dark/Light)** | `web/src/app.tsx`, `web/src/components/`, `web/src/i18n/`, `web/src/api/` |
| **Docker Multi-Arch (`arm64`/`amd64`) & CI** | `Dockerfile`, `docker-compose.yml`, `.github/workflows/build.yml` |
| **Tài liệu kiến trúc & triển khai** | `README-VI.md`, `docs/architecture-VI.md`, `docs/deployment-VI.md`, `docs/catalog.md` |
| **CLI quản lý kho catalog gốc** | `catalog/`, `tools/fom_tools/` |

## Lệnh kiểm tra nhanh

```bash
cd web && npm ci && npm run build && cd ..
cargo test
cargo clippy --all-targets -- -D warnings
```
