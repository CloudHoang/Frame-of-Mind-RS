use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use anyhow::{anyhow, bail, Result};
use chrono::{Local, NaiveDate, NaiveTime};
use rand::thread_rng;
use tokio::sync::{broadcast, Mutex, RwLock, Semaphore};

use crate::catalog::personal::{
    add_personal_photo, delete_personal_photo, load_personal_artworks, update_personal_photo,
    PersonalUpdateMeta, PersonalUploadMeta,
};
use crate::catalog::source::{
    make_thumbnail, prune_cache_images, prune_thumbs, touch_mtime, CatalogSource,
};
use crate::config::{atomic_write_json, read_json_or_default, DataPaths, GlobalConfig};
use crate::core::selection::{
    candidates, choose, everyday_count, season_for, too_few_works, Palette, Selection, Settings,
    Work,
};
use crate::models::{
    Artwork, CandidateItem, CatalogMode, HistoryEntry, RecentItem, TvConfig, TvDashboardState,
    TvRecord, TvState, UploadEntry, RECENT_COUNT, TV_KEEP,
};
use crate::notify::telegram::{answer_callback, poll_updates, TelegramAction};
use crate::notify::send_artwork_changed;
use crate::tv::{DisplayDriver, PairResult, TvStatus};
use crate::weather::fetch_today_weather_tags;

#[derive(Debug, Clone)]
pub enum AppEvent {
    TvUpdated { tv_id: String },
    CatalogUpdated,
}

/// Minimum continuous idle duration in Art Mode before scheduled power-off triggers.
pub const ART_MODE_IDLE_BEFORE_POWER_OFF: Duration = Duration::from_secs(60);

struct TvRuntime {
    record: TvRecord,
    last_error: Option<String>,
    push_lock: Arc<Mutex<()>>,
    last_power_off_window: bool,
    last_power_off_wake_on_end: bool,
    last_power_off_attempt: Option<Instant>,
    art_mode_idle_since: Option<Instant>,
    art_mode_last_artwork: Option<String>,
}

pub struct AppManager {
    pub paths: DataPaths,
    pub driver: Arc<dyn DisplayDriver>,
    pub config: RwLock<GlobalConfig>,
    pub remote_works: RwLock<Vec<Artwork>>,
    pub personal_works: RwLock<Vec<Artwork>>,
    tvs: RwLock<HashMap<String, TvRuntime>>,
    pub events: broadcast::Sender<AppEvent>,
    /// Serialize 4K personal photo uploads to keep peak RAM low on Armbian Android Boxes
    upload_sem: Arc<Semaphore>,
}

impl AppManager {
    pub async fn new(paths: DataPaths, driver: Arc<dyn DisplayDriver>) -> Result<Arc<Self>> {
        paths.ensure_dirs()?;

        let mut cfg: GlobalConfig = read_json_or_default(&paths.config_file())?;
        // Allow env override for AUTH_PASSWORD (enables auth if set)
        if let Ok(env_pw) = std::env::var("AUTH_PASSWORD") {
            if !env_pw.trim().is_empty() {
                cfg.auth_enabled = true;
                cfg.auth_password_hash = Some(crate::web::auth::hash_password(env_pw.trim())?);
            }
        }
        if !paths.config_file().exists() {
            atomic_write_json(&paths.config_file(), &cfg)?;
        }

        let personal = load_personal_artworks(&paths).unwrap_or_default();

        // Load all TV records from /data/tvs/*.json
        let mut tv_map = HashMap::new();
        if let Ok(entries) = fs::read_dir(paths.tvs_dir()) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.extension().and_then(|e| e.to_str()) == Some("json") {
                    if let Ok(raw) = fs::read(&path) {
                        if let Ok(mut rec) = serde_json::from_slice::<TvRecord>(&raw) {
                            rec.state
                                .settings
                                .fill_missing_defaults(Some(&cfg.weather.country_code));
                            let id = rec.config.id.clone();
                            tv_map.insert(
                                id,
                                TvRuntime {
                                    record: rec,
                                    last_error: None,
                                    push_lock: Arc::new(Mutex::new(())),
                                    last_power_off_window: false,
                                    last_power_off_wake_on_end: false,
                                    last_power_off_attempt: None,
                                    art_mode_idle_since: None,
                                    art_mode_last_artwork: None,
                                },
                            );
                        }
                    }
                }
            }
        }

        let (tx, _) = broadcast::channel(64);
        let mgr = Arc::new(Self {
            paths,
            driver,
            config: RwLock::new(cfg),
            remote_works: RwLock::new(Vec::new()),
            personal_works: RwLock::new(personal),
            tvs: RwLock::new(tv_map),
            events: tx,
            upload_sem: Arc::new(Semaphore::new(1)),
        });

        // Initial catalog load (non-fatal if offline at boot; retried by scheduler)
        if let Err(e) = mgr.refresh_catalog().await {
            tracing::warn!(error = %e, "Initial catalog load failed (will retry)");
        }
        // Initial forecast refresh (non-fatal)
        mgr.refresh_all_forecasts().await;

        Ok(mgr)
    }

    pub fn start_background_tasks(self: &Arc<Self>) {
        // 1. Every 30s: check power-off schedules; every 60s: daily change_time catch-up
        let mgr1 = Arc::clone(self);
        tokio::spawn(async move {
            let mut interval = tokio::time::interval(Duration::from_secs(30));
            let mut run_daily = true;
            loop {
                interval.tick().await;
                mgr1.check_power_schedules().await;
                if run_daily {
                    mgr1.check_scheduled_changes().await;
                }
                run_daily = !run_daily;
            }
        });

        // 2. Every 1h: refresh weather forecasts & recompute pools
        let mgr2 = Arc::clone(self);
        tokio::spawn(async move {
            let mut interval = tokio::time::interval(Duration::from_secs(3600));
            interval.tick().await; // skip immediate
            loop {
                interval.tick().await;
                mgr2.refresh_all_forecasts().await;
            }
        });

        // 3. Every 24h: refresh remote/local catalog
        let mgr3 = Arc::clone(self);
        tokio::spawn(async move {
            let mut interval = tokio::time::interval(Duration::from_secs(24 * 3600));
            interval.tick().await;
            loop {
                interval.tick().await;
                if let Err(e) = mgr3.refresh_catalog().await {
                    tracing::warn!(error = %e, "Scheduled catalog refresh failed");
                }
            }
        });

        // 4. Every 15m: retry pending TV pushes
        let mgr4 = Arc::clone(self);
        tokio::spawn(async move {
            let mut interval = tokio::time::interval(Duration::from_secs(15 * 60));
            interval.tick().await;
            loop {
                interval.tick().await;
                mgr4.retry_pending_tvs().await;
            }
        });

        // 5. Telegram inline-button callback long-polling
        let mgr5 = Arc::clone(self);
        tokio::spawn(async move {
            let mut offset: i64 = 0;
            loop {
                let token = mgr5.config.read().await.notifications.telegram_token.trim().to_string();
                if token.is_empty() {
                    tokio::time::sleep(Duration::from_secs(10)).await;
                    continue;
                }
                match poll_updates(&token, &mut offset).await {
                    Ok(actions) => {
                        for action in actions {
                            match action {
                                TelegramAction::Skip { tv_id, callback_id } => {
                                    let res = mgr5.show_next_auto(&tv_id).await;
                                    let msg = if res.is_ok() {
                                        "Switching to next artwork"
                                    } else {
                                        "Failed to switch artwork"
                                    };
                                    answer_callback(&token, &callback_id, msg).await;
                                }
                                TelegramAction::Hide {
                                    tv_id,
                                    artwork_id,
                                    callback_id,
                                } => {
                                    let res = mgr5.hide_artwork(&tv_id, &artwork_id).await;
                                    let msg = if res.is_ok() {
                                        "Hidden artwork & switched"
                                    } else {
                                        "Failed to hide artwork"
                                    };
                                    answer_callback(&token, &callback_id, msg).await;
                                }
                            }
                        }
                    }
                    Err(e) => {
                        tracing::debug!(error = %e, "Telegram getUpdates error");
                        tokio::time::sleep(Duration::from_secs(10)).await;
                    }
                }
            }
        });
    }

    // --- Catalog & Combined Works ---

    pub async fn refresh_catalog(&self) -> Result<usize> {
        let url = self.config.read().await.catalog_url.clone();
        let src = CatalogSource::new(url);
        let works = src.load().await?;
        let count = works.len();
        *self.remote_works.write().await = works;
        let _ = self.events.send(AppEvent::CatalogUpdated);
        Ok(count)
    }

    pub async fn all_works_for_mode(&self, mode: CatalogMode) -> Vec<Artwork> {
        let remote = self.remote_works.read().await;
        let personal = self.personal_works.read().await;
        match mode {
            CatalogMode::CatalogOnly => remote.clone(),
            CatalogMode::PersonalOnly => personal.clone(),
            CatalogMode::Mixed => {
                let mut combined = Vec::with_capacity(remote.len() + personal.len());
                combined.extend(personal.iter().cloned());
                combined.extend(remote.iter().cloned());
                combined
            }
        }
    }

    pub async fn all_works_combined(&self) -> Vec<Artwork> {
        self.all_works_for_mode(CatalogMode::Mixed).await
    }

    pub async fn find_artwork(&self, id: &str) -> Option<Artwork> {
        if let Some(a) = self.personal_works.read().await.iter().find(|w| w.id == id) {
            return Some(a.clone());
        }
        self.remote_works
            .read()
            .await
            .iter()
            .find(|w| w.id == id)
            .cloned()
    }

    /// Resolve path on disk for serving `/media/images/<id>.jpg`
    pub async fn resolve_image_path(&self, id: &str) -> Option<PathBuf> {
        let p = self.paths.personal_images_dir().join(format!("{id}.jpg"));
        if p.exists() {
            return Some(p);
        }
        let c = self.paths.cache_images_dir().join(format!("{id}.jpg"));
        if c.exists() {
            return Some(c);
        }
        // Try on-demand fetch if artwork exists in catalog
        if let Some(art) = self.find_artwork(id).await {
            if !art.is_personal {
                let url = self.config.read().await.catalog_url.clone();
                let src = CatalogSource::new(url);
                if let Ok(path) = src.fetch_image(&art, &self.paths.cache_images_dir()).await {
                    return Some(path);
                }
            }
        }
        None
    }

    /// Resolve path on disk for serving `/media/thumbs/<id>.jpg`
    pub async fn resolve_thumb_path(&self, id: &str) -> Option<PathBuf> {
        let p = self.paths.personal_thumbs_dir().join(format!("{id}.jpg"));
        if p.exists() {
            return Some(p);
        }
        let c = self.paths.cache_thumbs_dir().join(format!("{id}.jpg"));
        if c.exists() {
            return Some(c);
        }
        if let Some(art) = self.find_artwork(id).await {
            if !art.is_personal {
                let url = self.config.read().await.catalog_url.clone();
                let src = CatalogSource::new(url);
                if let Ok(Some(path)) = src.fetch_thumb(&art, &self.paths.cache_thumbs_dir()).await {
                    prune_thumbs(&self.paths.cache_thumbs_dir());
                    return Some(path);
                }
            }
        }
        None
    }

    // --- Personal Photos CRUD ---

    pub async fn upload_personal_photo(
        &self,
        raw_bytes: Vec<u8>,
        meta: PersonalUploadMeta,
    ) -> Result<Artwork> {
        let _permit = self.upload_sem.acquire().await?;
        let paths = self.paths.clone();
        let art = tokio::task::spawn_blocking(move || add_personal_photo(&paths, &raw_bytes, meta))
            .await??;
        self.personal_works.write().await.push(art.clone());
        let _ = self.events.send(AppEvent::CatalogUpdated);
        Ok(art)
    }

    pub async fn edit_personal_photo(
        &self,
        id: &str,
        patch: PersonalUpdateMeta,
    ) -> Result<Option<Artwork>> {
        let updated = update_personal_photo(&self.paths, id, patch)?;
        if let Some(ref u) = updated {
            let mut list = self.personal_works.write().await;
            if let Some(slot) = list.iter_mut().find(|w| w.id == id) {
                *slot = u.clone();
            }
            let _ = self.events.send(AppEvent::CatalogUpdated);
        }
        Ok(updated)
    }

    pub async fn remove_personal_photo(&self, id: &str) -> Result<bool> {
        let removed = delete_personal_photo(&self.paths, id)?;
        if removed {
            self.personal_works.write().await.retain(|w| w.id != id);
            let _ = self.events.send(AppEvent::CatalogUpdated);
        }
        Ok(removed)
    }

    // --- Multi-TV CRUD & Pairing ---

    pub async fn list_tvs(&self) -> Vec<TvConfig> {
        let mut list: Vec<TvConfig> = self
            .tvs
            .read()
            .await
            .values()
            .map(|rt| rt.record.config.clone())
            .collect();
        list.sort_by(|a, b| a.name.cmp(&b.name));
        list
    }

    pub async fn create_tv(&self, mut config: TvConfig) -> Result<TvConfig> {
        if config.id.trim().is_empty() {
            config.id = uuid::Uuid::new_v4().to_string();
        }
        let country = self.config.read().await.weather.country_code.clone();
        let state = TvState {
            settings: Settings::for_country(Some(&country)),
            ..Default::default()
        };
        let rec = TvRecord {
            config: config.clone(),
            state,
        };
        atomic_write_json(&self.paths.tv_file(&config.id), &rec)?;
        self.tvs.write().await.insert(
            config.id.clone(),
            TvRuntime {
                record: rec,
                last_error: None,
                push_lock: Arc::new(Mutex::new(())),
                last_power_off_window: false,
                last_power_off_wake_on_end: false,
                last_power_off_attempt: None,
                art_mode_idle_since: None,
                art_mode_last_artwork: None,
            },
        );
        let _ = self.events.send(AppEvent::TvUpdated {
            tv_id: config.id.clone(),
        });
        Ok(config)
    }

    pub async fn update_tv(&self, tv_id: &str, patch: TvConfig) -> Result<TvConfig> {
        let updated = {
            let mut tvs = self.tvs.write().await;
            let rt = tvs.get_mut(tv_id).ok_or_else(|| anyhow!("TV not found"))?;
            let mut cfg = patch;
            cfg.id = tv_id.to_string();
            if cfg.token.is_none() {
                cfg.token = rt.record.config.token.clone();
            }
            rt.record.config = cfg.clone();
            atomic_write_json(&self.paths.tv_file(tv_id), &rt.record)?;
            cfg
        };
        let _ = self.events.send(AppEvent::TvUpdated {
            tv_id: tv_id.to_string(),
        });
        Ok(updated)
    }

    pub async fn delete_tv(&self, tv_id: &str) -> Result<bool> {
        let existed = self.tvs.write().await.remove(tv_id).is_some();
        if existed {
            let _ = fs::remove_file(self.paths.tv_file(tv_id));
            let _ = self.events.send(AppEvent::TvUpdated {
                tv_id: tv_id.to_string(),
            });
        }
        Ok(existed)
    }

    pub async fn tv_status(&self, tv_id: &str) -> Result<TvStatus> {
        let cfg = self
            .tvs
            .read()
            .await
            .get(tv_id)
            .map(|r| r.record.config.clone())
            .ok_or_else(|| anyhow!("TV not found"))?;
        self.driver.status(&cfg).await
    }

    pub async fn pair_tv(&self, tv_id: &str) -> Result<PairResult> {
        let cfg = self
            .tvs
            .read()
            .await
            .get(tv_id)
            .map(|r| r.record.config.clone())
            .ok_or_else(|| anyhow!("TV not found"))?;
        let res = self.driver.pair(&cfg).await?;
        {
            let mut tvs = self.tvs.write().await;
            if let Some(rt) = tvs.get_mut(tv_id) {
                if let Some(ref tok) = res.token {
                    rt.record.config.token = Some(tok.clone());
                }
                if rt.record.config.mac.is_none() {
                    if let Some(ref mac) = res.mac {
                        rt.record.config.mac = Some(mac.clone());
                    }
                }
                rt.record.config.api_mode = res.api_mode;
                atomic_write_json(&self.paths.tv_file(tv_id), &rt.record)?;
            }
        }
        let _ = self.events.send(AppEvent::TvUpdated {
            tv_id: tv_id.to_string(),
        });
        Ok(res)
    }

    // --- Selection Helpers & Dashboard State ---

    fn is_favorite(state: &TvState, art: &Artwork) -> bool {
        state.favorites.contains(&art.id)
            || (art.tier == "s" && !state.unfavorites.contains(&art.id))
    }

    fn effective_tier(state: &TvState, art: &Artwork) -> String {
        if Self::is_favorite(state, art) {
            "s".to_string()
        } else if art.tier == "s" {
            "a".to_string()
        } else {
            art.tier.clone()
        }
    }

    fn history_map_for_selection(state: &TvState) -> HashMap<String, NaiveDate> {
        let forgotten: HashSet<&str> = state.forgotten.iter().map(|s| s.as_str()).collect();
        let mut map = HashMap::new();
        for entry in &state.history {
            if forgotten.contains(entry.id.as_str()) {
                continue;
            }
            if let Ok(d) = NaiveDate::parse_from_str(&entry.shown_on, "%Y-%m-%d") {
                map.insert(entry.id.clone(), d);
            }
        }
        map
    }

    fn rules_summary(settings: &Settings, forecast: &[String], season: &str) -> Vec<String> {
        let mut rules = Vec::new();
        if settings.season_mode {
            rules.push(format!("season: {season}"));
        }
        if settings.weather_mode && !forecast.is_empty() {
            rules.push(format!("weather: {}", forecast.join(", ")));
        }
        if settings.palette != Palette::Any {
            rules.push(format!("palette: {}", settings.palette.as_str()));
        }
        if settings.selection != Selection::Broad {
            rules.push(format!("selection: {:?}", settings.selection).to_lowercase());
        }
        rules
    }

    pub async fn dashboard_state(&self, tv_id: &str) -> Result<TvDashboardState> {
        let cfg = self.config.read().await.clone();
        let (tv_cfg, state, last_error) = {
            let tvs = self.tvs.read().await;
            let rt = tvs.get(tv_id).ok_or_else(|| anyhow!("TV not found"))?;
            (
                rt.record.config.clone(),
                rt.record.state.clone(),
                rt.last_error.clone(),
            )
        };

        let works = self.all_works_for_mode(tv_cfg.catalog_mode).await;
        let works_by_id: HashMap<&str, &Artwork> =
            works.iter().map(|w| (w.id.as_str(), w)).collect();

        let sel_works: Vec<Work> = works
            .iter()
            .map(|a| a.to_selection_work(&Self::effective_tier(&state, a)))
            .collect();

        let today = Local::now().date_naive();
        let southern = cfg.weather.lat < 0.0;
        let season = season_for(today, southern);
        let forecast_set: HashSet<String> = state.forecast.iter().cloned().collect();
        let history_map = Self::history_map_for_selection(&state);
        let mut exclude: HashSet<String> = state.hidden.iter().cloned().collect();
        if let Some(ref cur) = state.current {
            exclude.insert(cur.clone());
        }
        let hidden_only: HashSet<String> = state.hidden.iter().cloned().collect();

        let everyday = everyday_count(&sel_works, &state.settings, &hidden_only);
        let few_works_warning = too_few_works(everyday, &state.settings);

        let pool = candidates(
            &sel_works,
            &state.settings,
            today,
            season,
            &forecast_set,
            &history_map,
            &exclude,
            Some(&cfg.weather.country_code),
        );

        let mut candidate_items: Vec<CandidateItem> = Vec::new();
        if let Some(p) = pool {
            let chances = p.chances();
            for w in &p.works {
                if let Some(&art) = works_by_id.get(w.id.as_str()) {
                    let pct = chances.get(&w.id).copied().unwrap_or(0.0) * 100.0;
                    candidate_items.push(CandidateItem {
                        id: art.id.clone(),
                        title: art.title.clone(),
                        artist: art.artist.name.clone(),
                        colors: art
                            .colors
                            .as_ref()
                            .map(|c| c.dominant.clone())
                            .unwrap_or_default(),
                        chance: (pct * 10.0).round() / 10.0,
                        thumb_url: format!("/media/thumbs/{}.jpg", art.id),
                    });
                }
            }
            candidate_items.sort_by(|a, b| b.chance.total_cmp(&a.chance));
        }

        // Recently shown (newest first, max RECENT_COUNT = 12)
        let mut recent_items: Vec<RecentItem> = state
            .history
            .iter()
            .rev()
            .filter_map(|h| {
                let art = works_by_id.get(h.id.as_str())?;
                Some(RecentItem {
                    id: art.id.clone(),
                    title: art.title.clone(),
                    artist: art.artist.name.clone(),
                    shown_on: h.shown_on.clone(),
                    favorite: Self::is_favorite(&state, art),
                    colors: art
                        .colors
                        .as_ref()
                        .map(|c| c.dominant.clone())
                        .unwrap_or_default(),
                    thumb_url: format!("/media/thumbs/{}.jpg", art.id),
                })
            })
            .take(RECENT_COUNT)
            .collect();
        recent_items.truncate(RECENT_COUNT);

        let current_summary = state.current.as_deref().and_then(|id| {
            let art = works_by_id.get(id)?;
            Some(art.to_summary(
                &cfg.language,
                Self::is_favorite(&state, art),
                &Self::effective_tier(&state, art),
            ))
        });

        let queued_summary = state.queued.as_deref().and_then(|id| {
            let art = works_by_id.get(id)?;
            Some(art.to_summary(
                &cfg.language,
                Self::is_favorite(&state, art),
                &Self::effective_tier(&state, art),
            ))
        });

        let rules = Self::rules_summary(&state.settings, &state.forecast, season);
        let in_power_off_window = tv_cfg
            .power_schedule
            .is_off_window(Local::now().naive_local());

        Ok(TvDashboardState {
            tv: tv_cfg,
            current: current_summary,
            shown_on: state.shown_on,
            manual: state.manual,
            reason: state.reason,
            forecast: state.forecast,
            rotation: state.rotation,
            waiting_for_tv: state.pending,
            in_power_off_window,
            error: last_error,
            catalogue_size: works.len(),
            everyday_works: everyday,
            few_works_warning,
            rules,
            queued: queued_summary,
            candidates: candidate_items,
            recent: recent_items,
            settings: state.settings,
        })
    }

    // --- Core TV Actions (1:1 parity with FrameManager) ---

    pub async fn show_next_auto(&self, tv_id: &str) -> Result<Option<String>> {
        self.show_next_auto_inner(tv_id, true).await
    }

    async fn show_next_auto_inner(
        &self,
        tv_id: &str,
        allow_during_off_window: bool,
    ) -> Result<Option<String>> {
        let cfg = self.config.read().await.clone();
        let (tv_cfg, state) = {
            let tvs = self.tvs.read().await;
            let rt = tvs.get(tv_id).ok_or_else(|| anyhow!("TV not found"))?;
            (rt.record.config.clone(), rt.record.state.clone())
        };

        let works = self.all_works_for_mode(tv_cfg.catalog_mode).await;
        if works.is_empty() {
            bail!("Catalog is empty");
        }

        // Priority 1: queued artwork
        if let Some(ref qid) = state.queued {
            if works.iter().any(|w| w.id == *qid) && !state.hidden.contains(qid) {
                self.show_artwork_inner(
                    tv_id,
                    qid,
                    false,
                    "chosen in advance".to_string(),
                    allow_during_off_window,
                )
                .await?;
                return Ok(Some(qid.clone()));
            }
        }

        let sel_works: Vec<Work> = works
            .iter()
            .map(|a| a.to_selection_work(&Self::effective_tier(&state, a)))
            .collect();

        let today = Local::now().date_naive();
        let southern = cfg.weather.lat < 0.0;
        let season = season_for(today, southern);
        let forecast_set: HashSet<String> = state.forecast.iter().cloned().collect();
        let history_map = Self::history_map_for_selection(&state);
        let mut exclude: HashSet<String> = state.hidden.iter().cloned().collect();
        if let Some(ref cur) = state.current {
            exclude.insert(cur.clone());
        }

        let choice = {
            let mut rng = thread_rng();
            choose(
                &sel_works,
                &state.settings,
                today,
                season,
                &forecast_set,
                &history_map,
                &exclude,
                Some(&cfg.weather.country_code),
                &mut rng,
            )
        };

        match choice {
            Some(c) => {
                self.show_artwork_inner(tv_id, &c.id, false, c.reason, allow_during_off_window)
                    .await?;
                Ok(Some(c.id))
            }
            None => Ok(None),
        }
    }

    pub async fn show_artwork(
        &self,
        tv_id: &str,
        artwork_id: &str,
        manual: bool,
        reason: String,
    ) -> Result<()> {
        self.show_artwork_inner(tv_id, artwork_id, manual, reason, true)
            .await
    }

    async fn show_artwork_inner(
        &self,
        tv_id: &str,
        artwork_id: &str,
        manual: bool,
        reason: String,
        allow_during_off_window: bool,
    ) -> Result<()> {
        let artwork = self
            .find_artwork(artwork_id)
            .await
            .ok_or_else(|| anyhow!("Artwork {artwork_id} not found"))?;

        // Ensure 4K image exists on disk
        let image_path = if artwork.is_personal {
            self.paths.personal_images_dir().join(&artwork.image.file)
        } else {
            let url = self.config.read().await.catalog_url.clone();
            let src = CatalogSource::new(url);
            let p = src
                .fetch_image(&artwork, &self.paths.cache_images_dir())
                .await?;
            touch_mtime(&p);
            p
        };

        // Ensure thumbnail exists
        let thumb_path = if artwork.is_personal {
            self.paths.personal_thumbs_dir().join(&artwork.image.file)
        } else {
            let tp = self.paths.cache_thumbs_dir().join(format!("{}.jpg", artwork.id));
            if !tp.exists() {
                let url = self.config.read().await.catalog_url.clone();
                let src = CatalogSource::new(url);
                if src.fetch_thumb(&artwork, &self.paths.cache_thumbs_dir()).await.ok().flatten().is_none() {
                    let img_clone = image_path.clone();
                    let tp_clone = tp.clone();
                    let _ = tokio::task::spawn_blocking(move || make_thumbnail(&img_clone, &tp_clone)).await;
                }
            }
            tp
        };

        let today_str = Local::now().date_naive().format("%Y-%m-%d").to_string();
        let (tv_cfg, global_cfg) = {
            let mut tvs = self.tvs.write().await;
            let rt = tvs.get_mut(tv_id).ok_or_else(|| anyhow!("TV not found"))?;
            rt.record.state.current = Some(artwork.id.clone());
            rt.record.state.shown_on = Some(today_str.clone());
            rt.record.state.manual = manual;
            rt.record.state.reason = if reason.is_empty() && manual {
                "chosen manually".to_string()
            } else {
                reason.clone()
            };
            // Maintain insertion-order history (remove old occurrence, push to end)
            rt.record.state.history.retain(|h| h.id != artwork.id);
            rt.record.state.history.push(HistoryEntry {
                id: artwork.id.clone(),
                shown_on: today_str,
            });
            rt.record.state.forgotten.retain(|id| id != &artwork.id);
            if rt.record.state.queued.as_deref() == Some(artwork.id.as_str()) {
                rt.record.state.queued = None;
            }
            atomic_write_json(&self.paths.tv_file(tv_id), &rt.record)?;
            (rt.record.config.clone(), self.config.read().await.clone())
        };

        let _ = self.events.send(AppEvent::TvUpdated {
            tv_id: tv_id.to_string(),
        });

        // Push to TV
        self.push_current_to_tv(tv_id, &artwork, &image_path, allow_during_off_window)
            .await;

        // Send notifications (Telegram + Webhook)
        let notif_reason = if reason.is_empty() && manual {
            "chosen manually"
        } else {
            &reason
        };
        send_artwork_changed(
            &global_cfg.notifications,
            &tv_cfg,
            &artwork,
            notif_reason,
            &global_cfg.language,
            Some(&thumb_path),
        )
        .await;

        Ok(())
    }

    async fn push_current_to_tv(
        &self,
        tv_id: &str,
        artwork: &Artwork,
        image_path: &Path,
        allow_during_off_window: bool,
    ) {
        let (push_lock, tv_cfg, existing_cid) = {
            let tvs = self.tvs.read().await;
            let Some(rt) = tvs.get(tv_id) else {
                return;
            };
            let cid = rt
                .record
                .state
                .uploads
                .iter()
                .find(|u| u.artwork_id == artwork.id)
                .map(|u| u.content_id.clone());
            (
                Arc::clone(&rt.push_lock),
                rt.record.config.clone(),
                cid,
            )
        };

        let _guard = push_lock.lock().await;

        // Respect full power-off schedule for background/automatic pushes:
        // defer during the off window. User-initiated changes are allowed if the TV is currently online.
        if !allow_during_off_window
            && tv_cfg
                .power_schedule
                .is_off_window(Local::now().naive_local())
        {
            let mut tvs = self.tvs.write().await;
            if let Some(rt) = tvs.get_mut(tv_id) {
                rt.record.state.pending = true;
                rt.art_mode_idle_since = None;
                rt.art_mode_last_artwork = None;
                let _ = atomic_write_json(&self.paths.tv_file(tv_id), &rt.record);
            }
            let _ = self.events.send(AppEvent::TvUpdated {
                tv_id: tv_id.to_string(),
            });
            return;
        }

        let online = self
            .driver
            .status(&tv_cfg)
            .await
            .map(|s| s.online)
            .unwrap_or(false);

        if !online {
            let mut tvs = self.tvs.write().await;
            if let Some(rt) = tvs.get_mut(tv_id) {
                rt.record.state.pending = true;
                let _ = atomic_write_json(&self.paths.tv_file(tv_id), &rt.record);
            }
            let _ = self.events.send(AppEvent::TvUpdated {
                tv_id: tv_id.to_string(),
            });
            return;
        }

        let mut pushed_ok = false;
        let mut new_cid: Option<String> = None;
        let mut err_msg: Option<String> = None;

        if let Some(ref cid) = existing_cid {
            match self.driver.select_image(&tv_cfg, cid).await {
                Ok(()) => pushed_ok = true,
                Err(e) => {
                    tracing::warn!(tv = %tv_cfg.name, error = %e, "select_image failed, falling back to upload");
                    let mut tvs = self.tvs.write().await;
                    if let Some(rt) = tvs.get_mut(tv_id) {
                        rt.record.state.uploads.retain(|u| u.artwork_id != artwork.id);
                    }
                }
            }
        }

        if !pushed_ok {
            match self.driver.upload_image(&tv_cfg, image_path).await {
                Ok(cid) => {
                    pushed_ok = true;
                    new_cid = Some(cid);
                }
                Err(e) => {
                    tracing::warn!(tv = %tv_cfg.name, error = %e, "upload_image failed");
                    err_msg = Some(e.to_string());
                }
            }
        }

        // Update state & tidy old uploads exceeding TV_KEEP=8
        let mut to_delete: Vec<String> = Vec::new();
        let mut protected_cache_ids: HashSet<String> = HashSet::new();
        {
            let mut tvs = self.tvs.write().await;
            if let Some(rt) = tvs.get_mut(tv_id) {
                rt.record.state.pending = !pushed_ok;
                rt.last_error = err_msg;
                if pushed_ok {
                    // User or system just changed artwork: reset Art Mode idle countdown
                    rt.art_mode_idle_since = Some(Instant::now());
                    rt.art_mode_last_artwork = None;
                }
                if let Some(cid) = new_cid {
                    rt.record.state.uploads.retain(|u| u.artwork_id != artwork.id);
                    rt.record.state.uploads.push(UploadEntry {
                        artwork_id: artwork.id.clone(),
                        content_id: cid,
                    });
                    while rt.record.state.uploads.len() > TV_KEEP {
                        if let Some(pos) = rt
                            .record
                            .state
                            .uploads
                            .iter()
                            .position(|u| rt.record.state.current.as_deref() != Some(u.artwork_id.as_str()))
                        {
                            let removed = rt.record.state.uploads.remove(pos);
                            to_delete.push(removed.content_id);
                        } else {
                            break;
                        }
                    }
                }
                let _ = atomic_write_json(&self.paths.tv_file(tv_id), &rt.record);
            }
            for rt in tvs.values() {
                if let Some(ref cur) = rt.record.state.current {
                    protected_cache_ids.insert(cur.clone());
                }
            }
        }

        for cid in to_delete {
            let _ = self.driver.delete_image(&tv_cfg, &cid).await;
        }
        prune_cache_images(&self.paths.cache_images_dir(), &protected_cache_ids);
        prune_thumbs(&self.paths.cache_thumbs_dir());

        let _ = self.events.send(AppEvent::TvUpdated {
            tv_id: tv_id.to_string(),
        });
    }

    pub async fn hide_artwork(&self, tv_id: &str, artwork_id: &str) -> Result<()> {
        let was_current = {
            let mut tvs = self.tvs.write().await;
            let rt = tvs.get_mut(tv_id).ok_or_else(|| anyhow!("TV not found"))?;
            rt.record.state.favorites.retain(|id| id != artwork_id);
            if !rt.record.state.hidden.iter().any(|id| id == artwork_id) {
                rt.record.state.hidden.push(artwork_id.to_string());
            }
            if rt.record.state.queued.as_deref() == Some(artwork_id) {
                rt.record.state.queued = None;
            }
            atomic_write_json(&self.paths.tv_file(tv_id), &rt.record)?;
            rt.record.state.current.as_deref() == Some(artwork_id)
        };
        let _ = self.events.send(AppEvent::TvUpdated {
            tv_id: tv_id.to_string(),
        });
        if was_current {
            let _ = self.show_next_auto(tv_id).await;
        }
        Ok(())
    }

    pub async fn set_favorite(&self, tv_id: &str, artwork_id: &str, on: bool) -> Result<()> {
        let art = self.find_artwork(artwork_id).await;
        let is_catalog_s = art.as_ref().is_some_and(|a| a.tier == "s");
        {
            let mut tvs = self.tvs.write().await;
            let rt = tvs.get_mut(tv_id).ok_or_else(|| anyhow!("TV not found"))?;
            if on {
                rt.record.state.hidden.retain(|id| id != artwork_id);
                rt.record.state.unfavorites.retain(|id| id != artwork_id);
                if !is_catalog_s && !rt.record.state.favorites.iter().any(|id| id == artwork_id) {
                    rt.record.state.favorites.push(artwork_id.to_string());
                }
            } else {
                rt.record.state.favorites.retain(|id| id != artwork_id);
                if is_catalog_s && !rt.record.state.unfavorites.iter().any(|id| id == artwork_id) {
                    rt.record.state.unfavorites.push(artwork_id.to_string());
                }
            }
            atomic_write_json(&self.paths.tv_file(tv_id), &rt.record)?;
        }
        let _ = self.events.send(AppEvent::TvUpdated {
            tv_id: tv_id.to_string(),
        });
        Ok(())
    }

    pub async fn set_queued(&self, tv_id: &str, artwork_id: Option<String>) -> Result<()> {
        {
            let mut tvs = self.tvs.write().await;
            let rt = tvs.get_mut(tv_id).ok_or_else(|| anyhow!("TV not found"))?;
            rt.record.state.queued = artwork_id;
            atomic_write_json(&self.paths.tv_file(tv_id), &rt.record)?;
        }
        let _ = self.events.send(AppEvent::TvUpdated {
            tv_id: tv_id.to_string(),
        });
        Ok(())
    }

    pub async fn forget_recent(&self, tv_id: &str) -> Result<()> {
        {
            let mut tvs = self.tvs.write().await;
            let rt = tvs.get_mut(tv_id).ok_or_else(|| anyhow!("TV not found"))?;
            let ids: Vec<String> = rt.record.state.history.iter().map(|h| h.id.clone()).collect();
            for id in ids {
                if !rt.record.state.forgotten.contains(&id) {
                    rt.record.state.forgotten.push(id);
                }
            }
            atomic_write_json(&self.paths.tv_file(tv_id), &rt.record)?;
        }
        let _ = self.events.send(AppEvent::TvUpdated {
            tv_id: tv_id.to_string(),
        });
        Ok(())
    }

    pub async fn patch_tv_settings(
        &self,
        tv_id: &str,
        rotation: Option<bool>,
        settings: Option<Settings>,
        tv_patch: Option<serde_json::Value>,
    ) -> Result<()> {
        {
            let mut tvs = self.tvs.write().await;
            let rt = tvs.get_mut(tv_id).ok_or_else(|| anyhow!("TV not found"))?;
            if let Some(r) = rotation {
                rt.record.state.rotation = r;
            }
            if let Some(s) = settings {
                rt.record.state.settings = s;
            }
            if let Some(serde_json::Value::Object(map)) = tv_patch {
                if let Some(v) = map.get("change_time").and_then(|v| v.as_str()) {
                    rt.record.config.change_time = v.to_string();
                }
                if let Some(v) = map.get("freezing_c").and_then(|v| v.as_f64()) {
                    rt.record.config.freezing_c = v;
                }
                if let Some(v) = map.get("hot_c").and_then(|v| v.as_f64()) {
                    rt.record.config.hot_c = v;
                }
                if let Some(v) = map.get("catalog_mode") {
                    if let Ok(m) = serde_json::from_value::<CatalogMode>(v.clone()) {
                        rt.record.config.catalog_mode = m;
                    }
                }
                if let Some(v) = map.get("frame_style") {
                    if let Ok(f) = serde_json::from_value(v.clone()) {
                        rt.record.config.frame_style = f;
                    }
                }
                if let Some(v) = map.get("power_schedule") {
                    if let Ok(ps) = serde_json::from_value(v.clone()) {
                        rt.record.config.power_schedule = ps;
                    }
                }
            }
            atomic_write_json(&self.paths.tv_file(tv_id), &rt.record)?;
        }
        let _ = self.events.send(AppEvent::TvUpdated {
            tv_id: tv_id.to_string(),
        });
        Ok(())
    }

    // --- Background Jobs ---

    pub async fn refresh_all_forecasts(&self) {
        let cfg = self.config.read().await.clone();
        let tv_list: Vec<(String, f64, f64)> = self
            .tvs
            .read()
            .await
            .values()
            .map(|r| (r.record.config.id.clone(), r.record.config.freezing_c, r.record.config.hot_c))
            .collect();

        for (tv_id, freezing_c, hot_c) in tv_list {
            match fetch_today_weather_tags(&cfg.weather, freezing_c, hot_c).await {
                Ok(tags) => {
                    let mut sorted: Vec<String> = tags.into_iter().collect();
                    sorted.sort();
                    let mut tvs = self.tvs.write().await;
                    if let Some(rt) = tvs.get_mut(&tv_id) {
                        rt.record.state.forecast = sorted;
                        let _ = atomic_write_json(&self.paths.tv_file(&tv_id), &rt.record);
                    }
                    let _ = self.events.send(AppEvent::TvUpdated { tv_id });
                }
                Err(e) => {
                    tracing::debug!(tv_id = %tv_id, error = %e, "Weather fetch failed");
                }
            }
        }
    }

    async fn check_scheduled_changes(&self) {
        let now = Local::now();
        let today_str = now.date_naive().format("%Y-%m-%d").to_string();
        let now_time = now.time();

        let due_ids: Vec<String> = self
            .tvs
            .read()
            .await
            .values()
            .filter_map(|rt| {
                if !rt.record.state.rotation {
                    return None;
                }
                if rt.record.state.current.is_none() {
                    return Some(rt.record.config.id.clone());
                }
                let change_time = NaiveTime::parse_from_str(&rt.record.config.change_time, "%H:%M:%S")
                    .or_else(|_| NaiveTime::parse_from_str(&rt.record.config.change_time, "%H:%M"))
                    .unwrap_or_else(|_| NaiveTime::from_hms_opt(7, 0, 0).unwrap());
                if now_time >= change_time && rt.record.state.shown_on.as_deref() != Some(&today_str) {
                    Some(rt.record.config.id.clone())
                } else {
                    None
                }
            })
            .collect();

        for tv_id in due_ids {
            if let Err(e) = self.show_next_auto_inner(&tv_id, false).await {
                tracing::warn!(tv_id = %tv_id, error = %e, "Scheduled artwork change failed");
            }
        }
    }

    pub async fn power_off_tv(&self, tv_id: &str) -> Result<()> {
        let (push_lock, tv_cfg) = {
            let tvs = self.tvs.read().await;
            let rt = tvs.get(tv_id).ok_or_else(|| anyhow!("TV not found"))?;
            (Arc::clone(&rt.push_lock), rt.record.config.clone())
        };
        let _guard = push_lock.lock().await;
        self.driver.power_off_full(&tv_cfg).await?;
        let _ = self.events.send(AppEvent::TvUpdated {
            tv_id: tv_id.to_string(),
        });
        Ok(())
    }

    pub async fn wake_tv(&self, tv_id: &str) -> Result<()> {
        let (push_lock, tv_cfg) = {
            let mut tvs = self.tvs.write().await;
            let rt = tvs.get_mut(tv_id).ok_or_else(|| anyhow!("TV not found"))?;
            rt.art_mode_idle_since = None;
            rt.art_mode_last_artwork = None;
            (Arc::clone(&rt.push_lock), rt.record.config.clone())
        };
        let _guard = push_lock.lock().await;
        self.driver.wake_to_art_mode(&tv_cfg).await?;
        let _ = self.events.send(AppEvent::TvUpdated {
            tv_id: tv_id.to_string(),
        });
        Ok(())
    }

    /// Enforce per-TV full power-off windows and wake TVs back to Art Mode when the window ends.
    /// During the power-off window, only powers off if the TV is in Art Mode and has remained
    /// idle in Art Mode for at least `ART_MODE_IDLE_BEFORE_POWER_OFF` (1 minute).
    pub async fn check_power_schedules(&self) {
        self.check_power_schedules_with_idle(ART_MODE_IDLE_BEFORE_POWER_OFF)
            .await;
    }

    pub async fn check_power_schedules_with_idle(&self, idle_duration: Duration) {
        struct PowerScheduleSnapshot {
            tv_id: String,
            tv_cfg: TvConfig,
            was_off: bool,
            was_wake_on_end: bool,
            last_attempt: Option<Instant>,
            idle_since: Option<Instant>,
            prev_artwork: Option<String>,
            is_pending: bool,
        }

        let now = Local::now().naive_local();
        let snapshot: Vec<PowerScheduleSnapshot> = self
            .tvs
            .read()
            .await
            .values()
            .map(|rt| PowerScheduleSnapshot {
                tv_id: rt.record.config.id.clone(),
                tv_cfg: rt.record.config.clone(),
                was_off: rt.last_power_off_window,
                was_wake_on_end: rt.last_power_off_wake_on_end,
                last_attempt: rt.last_power_off_attempt,
                idle_since: rt.art_mode_idle_since,
                prev_artwork: rt.art_mode_last_artwork.clone(),
                is_pending: rt.record.state.pending,
            })
            .collect();

        for PowerScheduleSnapshot {
            tv_id,
            tv_cfg,
            was_off,
            was_wake_on_end,
            last_attempt,
            idle_since,
            prev_artwork,
            is_pending,
        } in snapshot
        {
            let is_off = tv_cfg.power_schedule.is_off_window(now);
            if is_off {
                let wake_on_end_now = tv_cfg.power_schedule.active_wake_on_end(now);
                {
                    let mut tvs = self.tvs.write().await;
                    if let Some(rt) = tvs.get_mut(&tv_id) {
                        rt.last_power_off_window = true;
                        rt.last_power_off_wake_on_end = wake_on_end_now;
                    }
                }
                if !was_off {
                    let _ = self.events.send(AppEvent::TvUpdated {
                        tv_id: tv_id.clone(),
                    });
                }

                // Short cooldown right after a power-off attempt so we don't double-send KEY_POWER
                // while the TV is still shutting down.
                if last_attempt.is_some_and(|t| t.elapsed() < idle_duration) {
                    continue;
                }

                let status = match self.driver.status(&tv_cfg).await {
                    Ok(st) => st,
                    Err(e) => {
                        tracing::debug!(tv = %tv_cfg.name, error = %e, "Failed to query TV status during power-off window");
                        continue;
                    }
                };

                if !status.online || !status.art_mode {
                    // TV is either already off or actively being used (not in Art Mode):
                    // never interrupt active usage and reset the idle timer.
                    if idle_since.is_some() || prev_artwork.is_some() {
                        let mut tvs = self.tvs.write().await;
                        if let Some(rt) = tvs.get_mut(&tv_id) {
                            rt.art_mode_idle_since = None;
                            rt.art_mode_last_artwork = None;
                        }
                    }
                    if status.online {
                        tracing::debug!(
                            tv = %tv_cfg.name,
                            "TV is active (not in Art Mode) during power-off window; skipping power-off"
                        );
                    }
                    continue;
                }

                // TV is online and in Art Mode: check for artwork change / activity.
                let artwork_changed = match (&prev_artwork, &status.current_artwork) {
                    (Some(prev), Some(curr)) => prev != curr,
                    _ => false,
                };

                match idle_since {
                    None => {
                        let mut tvs = self.tvs.write().await;
                        if let Some(rt) = tvs.get_mut(&tv_id) {
                            rt.art_mode_idle_since = Some(Instant::now());
                            rt.art_mode_last_artwork = status.current_artwork;
                        }
                        tracing::info!(
                            tv = %tv_cfg.name,
                            idle_secs = idle_duration.as_secs(),
                            "TV is in Art Mode during power-off window; starting idle countdown"
                        );
                    }
                    Some(_) if artwork_changed => {
                        let mut tvs = self.tvs.write().await;
                        if let Some(rt) = tvs.get_mut(&tv_id) {
                            rt.art_mode_idle_since = Some(Instant::now());
                            rt.art_mode_last_artwork = status.current_artwork;
                        }
                        tracing::info!(
                            tv = %tv_cfg.name,
                            "Art Mode activity detected (artwork changed); resetting idle countdown"
                        );
                    }
                    Some(since) => {
                        if let Some(curr) = status.current_artwork {
                            if prev_artwork.is_none() {
                                let mut tvs = self.tvs.write().await;
                                if let Some(rt) = tvs.get_mut(&tv_id) {
                                    rt.art_mode_last_artwork = Some(curr);
                                }
                            }
                        }
                        if since.elapsed() >= idle_duration {
                            tracing::info!(
                                tv = %tv_cfg.name,
                                "TV remained idle in Art Mode past threshold; triggering full power-off"
                            );
                            if let Err(e) = self.power_off_tv(&tv_id).await {
                                tracing::warn!(tv = %tv_cfg.name, error = %e, "Scheduled full power-off failed");
                            }
                            let mut tvs = self.tvs.write().await;
                            if let Some(rt) = tvs.get_mut(&tv_id) {
                                rt.art_mode_idle_since = None;
                                rt.art_mode_last_artwork = None;
                                rt.last_power_off_attempt = Some(Instant::now());
                            }
                        }
                    }
                }
            } else if was_off {
                {
                    let mut tvs = self.tvs.write().await;
                    if let Some(rt) = tvs.get_mut(&tv_id) {
                        rt.last_power_off_window = false;
                        rt.last_power_off_wake_on_end = false;
                        rt.last_power_off_attempt = None;
                        rt.art_mode_idle_since = None;
                        rt.art_mode_last_artwork = None;
                    }
                }
                if was_wake_on_end {
                    if let Err(e) = self.wake_tv(&tv_id).await {
                        tracing::warn!(tv = %tv_cfg.name, error = %e, "Scheduled wake to Art Mode failed");
                    }
                }
                if is_pending {
                    let cur = self
                        .tvs
                        .read()
                        .await
                        .get(&tv_id)
                        .and_then(|rt| rt.record.state.current.clone());
                    if let Some(art_id) = cur {
                        if let Some(art) = self.find_artwork(&art_id).await {
                            if let Some(img_path) = self.resolve_image_path(&art_id).await {
                                self.push_current_to_tv(&tv_id, &art, &img_path, false).await;
                            }
                        }
                    }
                }
                let _ = self.events.send(AppEvent::TvUpdated { tv_id });
            }
        }
    }

    async fn retry_pending_tvs(&self) {
        let pending: Vec<(String, String)> = self
            .tvs
            .read()
            .await
            .values()
            .filter_map(|rt| {
                if rt.record.state.pending {
                    let cur = rt.record.state.current.clone()?;
                    Some((rt.record.config.id.clone(), cur))
                } else {
                    None
                }
            })
            .collect();

        for (tv_id, art_id) in pending {
            if let Some(art) = self.find_artwork(&art_id).await {
                if let Some(img_path) = self.resolve_image_path(&art_id).await {
                    self.push_current_to_tv(&tv_id, &art, &img_path, false).await;
                }
            }
        }
    }
}
