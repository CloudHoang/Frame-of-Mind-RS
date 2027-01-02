# Changelog

**English** | [Tiếng Việt](CHANGELOG-VI.md)

## [0.1.3] - 2027-01-02

### Fixed
- Allow user-initiated artwork changes (*Next artwork*, *Show now*, *Hide*, Telegram buttons) to push immediately whenever the TV is currently online (e.g. in Art Mode) even during a scheduled power-off window, instead of getting stuck in `waiting_for_tv` (`pending`). Background scheduled rotations still defer during power-off windows.
- Clarify the dashboard schedule badge label (`In scheduled off window`) so it does not contradict the live `TV: Art Mode` status indicator.

## [0.1.2] - 2027-01-02

### Changed
- Upgraded GitHub Actions workflows (`actions/checkout@v7`, `actions/setup-node@v7`, and Docker actions) to Node.js 24-native versions to eliminate Node.js 20 deprecation warnings.

## [0.1.1] - 2027-01-02

### Added
- **Live TV Status Badge**: Displays real-time TV state (*Art Mode*, *TV Active*, *Scheduled Off*, *Off / Offline*) in the top-right dashboard header, with automatic 30s refresh, SSE updates, and click-to-refresh.
- **Multiple Power-Off Schedules per Day**: Configure multiple independent power-off/on time windows per day (e.g. daytime work hours and overnight) with optional labels, per-window enable switches, weekday selectors, and per-window Wake-on-LAN (`wake_on_end`) settings. Fully backward-compatible with legacy single-window configs.

### Fixed
- Only trigger scheduled full power-off after the TV has remained idle in Art Mode for at least 1 minute, avoiding interruptions during active TV viewing or Art Mode browsing.

## [0.1.0] - 2026-12-29

Initial release of **Frame of Mind RS** (package `frame-of-mind-rs`) — completely rewritten in **Rust + Embedded Preact Web UI**, running as a standalone single-container Docker service for **Armbian (`linux/arm64`)** and **`linux/amd64`**, with zero Home Assistant dependencies.

### Added
- **Single Static Rust Binary + Embedded Web UI**: Preact/TypeScript SPA embedded via `rust-embed` (`~28 kB` gzipped), `~15–25 MB` Alpine Docker image, `~10–20 MB` idle RAM.
- **Direct LAN Samsung The Frame Driver**: Native `WSS:8002` client with automatic Art API `v4` (2022+) and `legacy` (2018–2021) detection, D2D TCP/TLS artwork upload, and SSDP LAN discovery.
- **Multi-TV Management**: Manage multiple TVs from one container with independent settings, history, favorites, hidden list, queued artwork, frame style (`Modern` / `Classical`), and catalog mode (`Mixed` / `PersonalOnly` / `CatalogOnly`) while sharing the 4K and thumbnail cache.
- **Power Schedule & Wake-on-LAN**: Configurable full power-off schedules (overnight or weekday-based) with automatic Wake-on-LAN (MAC) and Art Mode recovery.
- **Context-Aware Selection Engine**: 6-step weighted selection by season, weather, palette, subjects, content filters, anti-repeat window, and **8 original occasions + 3 Vietnamese occasions** (*Tết*, *Mid-Autumn Festival*, *Vietnam National Day 2/9*).
- **Weather Providers**: Built-in **Open-Meteo** (default, no API key required, with city search) and optional **OpenWeatherMap**.
- **Personal Photos**: Upload photos up to 50 MB directly from the Web UI with `3840×2160` **Fill / Fit** rendering, `480px` thumbnails, automatic **CIELAB / K-Means++** color analysis, and custom tagging.
- **Notifications**: **Telegram Bot** (daily artwork photo + interactive *Next* / *Hide* inline buttons) and **Generic Webhook** (with optional `webhook_secret`).
- **Security & UX**: Optional password authentication (`AUTH_PASSWORD` or Settings UI, Argon2 hashing), real-time SSE updates, bilingual EN/VI, Dark / Light / System themes, and atomic JSON storage in `/data`.
- **Docker & CI**: Multi-arch `Dockerfile`, `docker-compose.yml`, and GitHub Actions CI workflow (`.github/workflows/build.yml`).
