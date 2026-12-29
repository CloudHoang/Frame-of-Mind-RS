<p align="center">
  <img src="docs/brand/banner.svg" alt="Frame of Mind RS" width="100%" />
</p>

<p align="center">
  <strong>English</strong> | <a href="README-VI.md">Tiếng Việt</a>
</p>

> **Standalone · Rust-powered · Single-Container Docker**
>
> Automatically selects and displays a daily 4K (`3840×2160`) artwork or personal photo on **Samsung The Frame TVs (Art Mode)** — completely rebuilt in **Rust with an embedded Web UI**, running independently in a **single ultra-light Docker container (~15–25 MB)**.

> [!TIP]
> **Want Home Assistant / HACS integration?** Please support and use the original **[Frame of Mind](https://github.com/fjwillemsen/frame-of-mind)** repository by **fjwillemsen**.

---

## Why Frame of Mind RS?

Built from the ground up on the concept and artwork catalog of [Frame of Mind](https://github.com/fjwillemsen/frame-of-mind), this edition focuses on three goals:

- **Truly Standalone**: Self-contained service that communicates directly with Samsung The Frame TVs over your local network (`WSS:8002` + Art Mode API) without requiring external smart-home hubs or cloud tokens.
- **Rebuilt in Rust for Efficiency**: A single static Rust binary with an embedded Preact Web UI (`~28 kB` gzipped). The Docker image is only `~15–25 MB` and idles at `~10–20 MB` RAM — ideal for **Armbian Android Boxes (`linux/arm64`)**, **Raspberry Pi**, and `linux/amd64` servers or NAS devices.
- **One-Minute Docker Setup**: Start with a single `docker compose up -d`. All state is stored cleanly inside `/data` as atomic crash-safe JSON files designed to survive sudden power loss.

---

## Key Features

- **Broad Samsung The Frame Compatibility**: Automatically detects both **newer models (2022+, Art API v4+)** and **older models (2018–2021, Legacy)**, with automatic **SSDP LAN discovery** or manual IP entry.
- **Multi-TV Management**: Control multiple Samsung The Frame TVs from one container; each TV keeps its own settings, history, favorites, hidden list, queued artwork, frame style (**Modern / Classical**), and catalog mode while sharing a common 4K & thumbnail cache.
- **Power Schedule & Wake-on-LAN**: Schedule full TV power-off windows (overnight or by weekday) and automatically wake the TV via **Wake-on-LAN (MAC)** back into Art Mode when the window ends.
- **Context-Aware Artwork Selection**:
  - Matches the current **season** (Northern/Southern hemisphere), **weather forecast** (**Open-Meteo** free by default with city search, or optional **OpenWeatherMap**), weather conflict rules, **Selection tier** (`Curated` / `Broad` / `Everything`), color palette (**Warm / Cool / Light / Dark**), subjects (**Nature / Cityscape / Still Life / People**), content filters, and anti-repeat window (`repeat_days`).
  - Includes all **8 original occasions** plus **3 Vietnamese occasions** (*Tết* Lunar New Year, *Mid-Autumn Festival*, and *Vietnam National Day 2/9*).
- **Personal Photo Uploads via Web UI**: Upload photos up to `50 MB` each, choose **Fill** (crop to 16:9 4K) or **Fit** (preserve full frame with border color), auto-generate `480px` thumbnails and **CIELAB / K-Means++** color profiles, add tags, and pick between **Mixed / Personal Only / Catalog Only** modes. *(Tip: you can also download additional 4K artworks formatted for Samsung The Frame from [reframed.gallery](https://www.reframed.gallery/).)*
- **Modern Real-Time Web UI**: Embedded Preact + TypeScript SPA with live **SSE** updates, bilingual **English / Vietnamese**, **Dark / Light / System** themes, and optional password protection (`AUTH_PASSWORD`, hashed with Argon2).
- **Daily Interactive Notifications**:
  - **Telegram Bot**: Sends the daily artwork image with interactive inline buttons (*Next Artwork* / *Hide Permanently*).
  - **Generic Webhook**: Dispatches JSON payloads (with optional `webhook_secret`) for external automations.

---

## Screenshots

<p align="center">
  <img src="docs/screenshots/gallery-dark.jpg" alt="Frame of Mind RS Web UI (Dark Mode)" width="100%" />
</p>

---

## Quick Start with Docker Compose

Pre-built multi-arch images (`linux/amd64` for x86_64 PC/NAS and `linux/arm64` for Armbian/Raspberry Pi) are published to **GitHub Container Registry** — no local Rust compilation required.

### 1. Run in 3 commands (no `git` required)

```bash
mkdir -p frame-of-mind-rs && cd frame-of-mind-rs
curl -fsSLO https://raw.githubusercontent.com/CloudHoang/Frame-of-Mind-RS/main/docker-compose.yml
docker compose up -d
```

*(Prefer `wget`? Replace the `curl` line with `wget -qO docker-compose.yml https://raw.githubusercontent.com/CloudHoang/Frame-of-Mind-RS/main/docker-compose.yml`.)*

Open your browser at:

```text
http://<your-host-ip>:8080
```

### 2. Example `docker-compose.yml`

```yaml
services:
  frame-of-mind-rs:
    image: ghcr.io/cloudhoang/frame-of-mind-rs:latest
    # Uncomment to build locally from source instead:
    # build: .
    container_name: frame-of-mind-rs
    restart: unless-stopped
    # Host networking enables SSDP LAN discovery, direct D2D TCP artwork uploads,
    # and Wake-on-LAN broadcasts to Samsung The Frame TVs.
    network_mode: host
    environment:
      - TZ=Asia/Ho_Chi_Minh
      - PORT=8080
      - DATA_DIR=/data
      # Optional: set a password to protect the Web UI
      # - AUTH_PASSWORD=your-secret-password
      - RUST_LOG=frame_of_mind_rs=info,tower_http=warn
    volumes:
      - ./data:/data
      # Optional: mount a self-hosted local catalog directory
      # - ./published:/catalog:ro
```

### 3. Environment Variables

| Variable | Default | Description |
|---|---|---|
| `PORT` | `8080` | HTTP port for the Web UI and REST API |
| `DATA_DIR` | `/data` | Directory storing `config.json`, `tvs/*.json`, `personal/`, and `cache/` |
| `TZ` | `Asia/Ho_Chi_Minh` | Timezone used for daily rotation, power schedules, and occasions |
| `AUTH_PASSWORD` | *(empty)* | When set, enables password login to protect the Web UI |
| `RUST_LOG` | `frame_of_mind_rs=info,tower_http=warn` | Log level filter (use `frame_of_mind_rs=debug` to inspect Samsung WebSocket frames) |

> **Docker Networking Note**: `network_mode: host` is enabled by default so **SSDP LAN discovery**, **D2D TCP/TLS** image uploads, and **Wake-on-LAN** packets work reliably on your LAN. If you prefer `bridge` mode, see the [Deployment & Operations Guide](docs/deployment.md).

---

## First-Time Samsung The Frame Pairing

1. Turn on your Samsung The Frame TV and verify it is on the **same LAN** as your Docker host.
2. Open the Web UI → **TV Management** → click **Scan LAN** (or enter the IP manually, port `8002`, `API Mode: Auto`) → **Save**.
3. Click **Pair** → an authorization prompt for *Frame of Mind RS* will appear on the TV screen → press **Allow** with your remote.
4. The pairing token and detected Art API version (`v4` or `legacy`) are automatically saved to `/data/tvs/<id>.json`.
5. *(Optional)* Enter the TV's **MAC address** if you want to use **Power Schedule** with Wake-on-LAN.

---

## Documentation

| Guide | Description |
|---|---|
| [Deployment & Operations (`docs/deployment.md`)](docs/deployment.md) | Docker setup for Armbian / Raspberry Pi / Linux, `host` vs `bridge` networking, Nginx reverse proxy (SSE), Wake-on-LAN, Telegram Bot, Webhook, backups, and troubleshooting |
| [System Architecture (`docs/architecture.md`)](docs/architecture.md) | Rust + Embedded Preact architecture, 6-step selection engine, Samsung Art Mode protocol, `/data` layout, and REST API / SSE overview |
| [Catalog Format (`docs/catalog.md`)](docs/catalog.md) | YAML schema for the 261 curated artworks and tagging rules (seasons, weather, occasions, content) |
| [Licensing & Sources (`docs/licensing.md`)](docs/licensing.md) | Public-domain status, museum reproduction rights, and repository licenses |
| [Catalog CLI Tools (`tools/README.md`)](tools/README.md) | Using the `fom` CLI to validate, analyze colors, and self-host or publish the catalog to R2 |
| [Codebase Map (`docs/brain/README.md`)](docs/brain/README.md) | Quick module routing table for developers and AI agents |

---

## Local Development & Testing

Requirements: **Rust** (stable) and **Node.js 22+**.

```bash
# 1. Build the Web UI (embedded into the Rust binary via rust-embed)
cd web && npm ci && npm run build && cd ..

# 2. Run all Rust unit and integration tests
cargo test

# 3. Run Clippy lints
cargo clippy --all-targets -- -D warnings

# 4. Run locally in development mode
DATA_DIR=./data PORT=8080 cargo run

# 5. Build multi-arch Docker image (AMD64 + ARM64 for Armbian / Raspberry Pi)
docker buildx build --platform linux/amd64,linux/arm64 -t frame-of-mind-rs:latest .
```

## Repository Layout

- `src/` — Rust backend (`core/`, `catalog/`, `weather/`, `tv/`, `notify/`, `manager/`, `web/`).
- `web/` — Preact + TypeScript + Vite frontend (statically embedded via `rust-embed`).
- `tests/` — Rust unit and integration test suites.
- `catalog/` & `tools/` — Metadata for the 261 curated artworks and the `fom` publishing CLI.
- `docs/` — Deployment, architecture, catalog, and licensing documentation.

## Credits & Attribution

This project is based on the original concept, context-aware selection logic, and curated artwork metadata of **[Frame of Mind](https://github.com/fjwillemsen/frame-of-mind)** by **fjwillemsen**, rebuilt from scratch in Rust + Preact as a standalone Docker edition.

## Copyright Disclaimer

- This software only provides a technical tool for displaying artworks from external/local catalogs or user-uploaded photos on Samsung The Frame TVs.
- Although the default catalog aims to include public-domain works, copyright laws and reproduction rights vary by jurisdiction and may change over time.
- **Users are solely responsible** for verifying the copyright status, licensing terms, and legal compliance of any artworks, catalog sources, or personal images they download, host, upload, or display using this project.
- The maintainers of **Frame of Mind RS** make no warranties regarding the legal status of any images and assume **no liability** for any copyright infringement, claims, or legal issues arising from the use of this software or any displayed content.

## License

- Code: **MIT License** ([LICENSE](LICENSE))
- Catalog metadata & descriptions: **CC0 1.0** ([catalog/LICENSE](catalog/LICENSE))
