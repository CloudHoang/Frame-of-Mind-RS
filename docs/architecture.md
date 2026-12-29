# System Architecture — Frame of Mind RS

**English** | [Tiếng Việt](architecture-VI.md)

This document describes the architecture of **Frame of Mind RS** (`frame-of-mind-rs`), the standalone **Rust + Embedded Preact Docker** edition replacing the legacy Python / Home Assistant (HACS) integration.

---

## 1. High-Level Overview

The entire application compiles into a **single static Rust binary** (`musl`-linked in the Alpine Docker image) with the pre-built Preact Web UI (`web/dist/`) embedded via `rust-embed`.

```mermaid
flowchart LR
    Browser["Web UI (Preact + TS)\nSSE + REST API"] <--> Axum["Axum HTTP Server\n(src/web/)"]
    Axum <--> Manager["AppManager\nMulti-TV & Scheduler\n(src/manager/)"]
    Manager --> Selection["Selection Engine\n6-step + Lunar\n(src/core/)"]
    Manager --> Weather["Weather Client\nOpen-Meteo / OWM\n(src/weather/)"]
    Manager --> Catalog["Catalog & Personal\nRemote / Local / 4K\n(src/catalog/)"]
    Manager --> TV["Samsung Frame Driver\nWSS:8002 + D2D + SSDP + WoL\n(src/tv/)"]
    Manager --> Notify["Notifications\nTelegram Bot / Webhook\n(src/notify/)"]
    Manager <--> Storage[("Atomic JSON Storage\n/data/")]
```

### Core Design Principles

- **No External Database**: All configuration and per-TV state live as plain JSON files under `DATA_DIR` (`/data`), written atomically (write to `.tmp` → `fsync()` → `rename()`) to prevent corruption during sudden power loss on SBCs like Armbian boxes or Raspberry Pis.
- **Zero Home Assistant Dependency**: Communicates directly with Samsung The Frame TVs over LAN via secure WebSocket (`WSS:8002`), D2D TCP/TLS sockets for 4K image transfer, SSDP multicast for discovery, and UDP Magic Packets for Wake-on-LAN.
- **ARM64 Resource Efficiency**: Release builds enable `opt-level = "z"`, `lto = true`, `codegen-units = 1`, `strip = true`, and `panic = "abort"`, keeping the final Alpine image around `15–25 MB` and idle RAM around `10–20 MB`.

---

## 2. Module Layout (`src/`)

| Module | Responsibility |
|---|---|
| `src/main.rs` | Initializes tracing (`RUST_LOG`), reads `DATA_DIR` and `PORT`, boots `AppManager`, background tasks, and the Axum HTTP server |
| `src/config.rs` | Manages `GlobalConfig` (`/data/config.json`), `DataPaths`, and atomic JSON/binary file I/O |
| `src/models.rs` | Shared constants (`TV_KEEP = 8`, `CACHE_KEEP = 24`, `THUMB_KEEP = 400`, `THUMB_WIDTH = 480`, `RECENT_COUNT = 12`) and DTOs (`TvConfig`, `TvState`, `PowerSchedule`, `Artwork`) |
| `src/core/` | Pure, I/O-free domain logic: 6-step selection engine (`selection.rs`), Vietnamese lunar calendar & Easter (`lunar.rs`), weather mapping (`forecast.rs`), CIELAB/K-Means++ color analysis (`colors.rs`) |
| `src/catalog/` | Remote R2 / local folder catalog fetcher & cache pruning (`source.rs`); personal photo 4K Fill/Fit rendering & thumbnailing (`personal.rs`) |
| `src/weather/` | Forecast clients for **Open-Meteo** (default, free) and **OpenWeatherMap** |
| `src/tv/` | Samsung The Frame driver (`samsung_frame.rs`) supporting Art API `v4` (2022+) and `legacy` (2018–2021), SSDP LAN discovery (`discovery.rs`), and Wake-on-LAN |
| `src/notify/` | Interactive Telegram Bot (`telegram.rs`) and HTTP Webhook (`webhook.rs`) notifiers |
| `src/manager/` | Multi-TV coordinator, daily rotation scheduler, power-off/wake scheduler, periodic weather/catalog refresh, and offline retry handling |
| `src/web/` | Axum REST API, Server-Sent Events (`/api/events`), Argon2/HMAC auth middleware (`auth.rs`), and embedded SPA static asset handler |

---

## 3. Choosing the day's work

The selection engine lives in `src/core/selection.rs` and preserves Frame of Mind's context-aware logic while adding Vietnamese lunar occasions and personal photo modes:

1. **Source & Content Filtering**:
   - Filters candidates by the TV's `catalog_mode` (`mixed`, `personal_only`, `catalog_only`).
   - Excludes hidden works (`hidden`), disabled subjects (`nature`, `cityscape`, `still_life`, `people`), and disabled content flags (`nudity`, `violence`, `religious`, `mythology`).
   - Applies the configured **Selection tier**: `Curated` (`s`, `a`), `Broad` (`s`, `a`, `b`), or `Everything` (`s`, `a`, `b`, `c`).
2. **Queued Artwork & Occasions**:
   - If a user manually queued an artwork (`queued`), it takes immediate priority.
   - Checks whether today matches an enabled occasion:
     - **8 original occasions**: `christmas`, `new_years_eve`, `easter`, `kings_day`, `independence_day`, `bastille_day`, `armistice_day`, `ww2_remembrance`.
     - **3 Vietnamese occasions**: `tet` (Lunar New Year), `mid_autumn` (15th day of the 8th lunar month), `vn_national_day` (September 2).
   - Artworks tagged with `occasions` are only shown on their matching occasion and never on ordinary days.
3. **Anti-Repeat Window (`repeat_days`)**:
   - Excludes recently shown artworks from `history` unless the user triggers *Allow recently shown again* (`forget-recent`) or the candidate pool drops below `MIN_WORKS = 20`.
4. **Season & Weather Matching**:
   - Determines the active season from latitude (`lat`) for Northern or Southern hemisphere.
   - Removes artworks whose weather tags conflict with today's forecast (e.g., `snow`/`freezing` conflicts with `hot`; `storm` conflicts with `calm`).
   - Works marked `topical: true` are only eligible when their weather tag is actually forecast today.
5. **Weighted Random Selection**:
   - Base tier weights: `s = 2.0`, `a = 1.0`, `b = 0.5`, `c = 0.25` (favorited works are promoted to `s`).
   - Multiplies by `MATCH_WEIGHT = 5.0` for season/weather matches and `PALETTE_WEIGHT = 3.0` for palette matches (`warm`, `cool`, `light`, `dark`).
6. **TV Storage & Disk Cache Pruning**:
   - Retains at most `TV_KEEP = 8` app-uploaded artworks on each TV (FIFO eviction so TV storage never fills up).
   - Automatically prunes `/data/cache/` to at most `CACHE_KEEP = 24` 4K images and `THUMB_KEEP = 400` `480px` thumbnails.

---

## 4. On-Disk Storage Layout (`/data`)

```text
/data
├── config.json              # Global settings: language, theme, catalog_url, auth, weather, notifications
├── tvs/
│   └── <tv-uuid>.json       # Per-TV config & state (IP, MAC, token, history, favorites, settings, power_schedule)
├── personal/
│   ├── catalog.json         # Personal photo metadata & CIELAB color analysis
│   ├── images/              # Rendered 3840×2160 JPEG personal photos
│   └── thumbs/              # 480px thumbnails for the Web UI
└── cache/
    ├── images/              # Cached 4K catalog artworks (max 24)
    └── thumbs/              # Cached 480px thumbnails (max 400)
```

---

## 5. REST API & Real-Time SSE Overview

All `/api/` endpoints (except `/api/health` and `/api/auth/*`) are automatically protected when password authentication is enabled (`AUTH_PASSWORD` or Settings UI).

- **System & Authentication**:
  - `GET /api/health` — Container liveness check (used by Docker `HEALTHCHECK`)
  - `GET /api/auth/status`, `POST /api/auth/login`, `POST /api/auth/logout`
  - `GET /api/events` — **SSE** stream pushing live TV status, rotation progress, and weather updates to the Web UI
  - `GET / PUT /api/system/config`, `GET /api/weather/search`, `POST /api/notify/test`
- **Multi-TV Management & Actions**:
  - `GET / POST /api/tvs`, `GET /api/tvs/discover`, `PUT / DELETE /api/tvs/{id}`
  - `POST /api/tvs/{id}/pair`, `GET /api/tvs/{id}/status`, `GET /api/tvs/{id}/state`
  - `PATCH /api/tvs/{id}/settings`
  - `POST /api/tvs/{id}/actions/{next|show|hide|favorite|unfavorite|show-next|clear-next|forget-recent|power-off|wake}`
- **Catalog, Media & Personal Photos**:
  - `GET /api/catalog`, `POST /api/catalog/refresh`
  - `GET /media/images/{file}`, `GET /media/thumbs/{file}`
  - `GET / POST /api/personal` (`50 MB` body limit), `PUT / DELETE /api/personal/{id}`
