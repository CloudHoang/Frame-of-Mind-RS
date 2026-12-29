# Project Brain — Frame of Mind RS (`frame-of-mind-rs`)

**English** | [Tiếng Việt](README-VI.md)

Quick module routing table for developers and AI agents working on the **Standalone Docker (Rust + Embedded Preact SPA)** edition:

| Area | Files & Locations |
|---|---|
| **Constants & Data Models** (`TV_KEEP=8`, `CACHE_KEEP=24`, `THUMB_KEEP=400`, `TvConfig`, `TvState`, `PowerSchedule`, `Artwork`) | `src/models.rs` |
| **Global Config & Atomic JSON I/O** (`/data/config.json`, `/data/tvs/*.json`) | `src/config.rs` |
| **Selection Engine (6 steps, weights, conflicts, occasions)** | `src/core/selection.rs`, `tests/selection_tests.rs` |
| **Vietnamese Lunar Calendar (Tết, Mid-Autumn) & Easter** | `src/core/lunar.rs` |
| **Weather Mapping (WMO / OWM / Beaufort / Temperature)** | `src/core/forecast.rs`, `src/weather/` |
| **CIELAB / K-Means++ Color Analysis** | `src/core/colors.rs` |
| **Catalog Source (Remote R2 / Local Folder) & Cache Pruning** | `src/catalog/source.rs` |
| **Personal Photo Uploads (Fill/Fit 4K, 480px Thumbs, Tags)** | `src/catalog/personal.rs`, `src/web/routes_personal.rs` |
| **Samsung The Frame Driver (WSS:8002, Art API v4/legacy, D2D TCP/TLS), SSDP & WoL** | `src/tv/samsung_frame.rs`, `src/tv/discovery.rs`, `src/tv/mod.rs` |
| **Multi-TV Manager, Scheduler (Daily / Power Schedule / 1h / 24h / 15m) & Retry** | `src/manager/mod.rs` |
| **Notifications: Telegram Bot (Skip/Hide inline) & Webhook** | `src/notify/telegram.rs`, `src/notify/webhook.rs` |
| **Axum REST API, SSE & Optional Auth (Argon2/HMAC)** | `src/web/mod.rs`, `src/web/auth.rs`, `src/web/sse.rs`, `src/web/routes_*.rs` |
| **Embedded Web Front-end SPA (Preact + TS, EN/VI, Dark/Light)** | `web/src/app.tsx`, `web/src/components/`, `web/src/i18n/`, `web/src/api/` |
| **Multi-Arch Docker (`arm64`/`amd64`) & CI** | `Dockerfile`, `docker-compose.yml`, `.github/workflows/build.yml` |
| **Architecture & Deployment Docs** | `README.md`, `docs/architecture.md`, `docs/deployment.md`, `docs/catalog.md` |
| **Curated Catalog CLI Tools** | `catalog/`, `tools/fom_tools/` |

## Quick Verification Commands

```bash
cd web && npm ci && npm run build && cd ..
cargo test
cargo clippy --all-targets -- -D warnings
```
