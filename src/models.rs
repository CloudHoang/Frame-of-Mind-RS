use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};

use crate::core::colors::{ColorAnalysis, DominantColor};
use crate::core::selection::{Settings, Work};

pub const DEFAULT_CATALOG_URL: &str = "https://fjwillemsen.com/frame-of-mind";
pub const DEFAULT_CHANGE_TIME: &str = "07:00:00";
pub const DEFAULT_FREEZING_C: f64 = 0.0;
pub const DEFAULT_HOT_C: f64 = 25.0;
pub const TV_KEEP: usize = 8;
pub const CACHE_KEEP: usize = 24;
pub const THUMB_KEEP: usize = 400;
pub const THUMB_WIDTH: u32 = 480;
pub const RECENT_COUNT: usize = 12;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ApiMode {
    #[default]
    Auto,
    V4,
    Legacy,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum CatalogMode {
    #[default]
    Mixed,
    PersonalOnly,
    CatalogOnly,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum FrameStyle {
    #[default]
    Modern,
    Classical,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum FitMode {
    #[default]
    Fill,
    Fit,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct PowerScheduleWindow {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    pub enabled: bool,
    /// Start of full power-off window ("HH:MM", e.g. "23:00")
    pub off_time: String,
    /// End of full power-off window ("HH:MM", e.g. "07:00")
    pub on_time: String,
    /// Active ISO weekdays: 1=Mon .. 7=Sun
    pub days: Vec<u8>,
    /// Wake TV via WoL + resume Art Mode when this window ends
    pub wake_on_end: bool,
}

impl Default for PowerScheduleWindow {
    fn default() -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            label: None,
            enabled: true,
            off_time: "23:00".to_string(),
            on_time: "07:00".to_string(),
            days: vec![1, 2, 3, 4, 5, 6, 7],
            wake_on_end: true,
        }
    }
}

impl PowerScheduleWindow {
    /// Returns true if `now` falls inside this full power-off window.
    /// Supports both same-day windows (e.g. 09:00..17:00) and overnight windows (e.g. 23:00..07:00).
    pub fn is_active(&self, now: chrono::NaiveDateTime) -> bool {
        use chrono::{Datelike, NaiveTime};

        if !self.enabled || self.days.is_empty() {
            return false;
        }
        let parse = |s: &str| {
            NaiveTime::parse_from_str(s.trim(), "%H:%M:%S")
                .or_else(|_| NaiveTime::parse_from_str(s.trim(), "%H:%M"))
                .ok()
        };
        let (Some(start), Some(end)) = (parse(&self.off_time), parse(&self.on_time)) else {
            return false;
        };
        if start == end {
            return false;
        }

        let t = now.time();
        let today_iso = now.date().weekday().number_from_monday() as u8;
        let yesterday_iso = if today_iso == 1 { 7 } else { today_iso - 1 };

        if start < end {
            // Same-day window (e.g. 08:30 -> 17:30)
            self.days.contains(&today_iso) && t >= start && t < end
        } else {
            // Overnight window (e.g. 23:00 -> 07:00)
            (t >= start && self.days.contains(&today_iso))
                || (t < end && self.days.contains(&yesterday_iso))
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct PowerSchedule {
    pub enabled: bool,
    /// Legacy single-window start ("HH:MM", e.g. "23:00"), used when `windows` is `None`.
    pub off_time: String,
    /// Legacy single-window end ("HH:MM", e.g. "07:00"), used when `windows` is `None`.
    pub on_time: String,
    /// Legacy active ISO weekdays: 1=Mon .. 7=Sun, used when `windows` is `None`.
    pub days: Vec<u8>,
    /// Legacy wake-on-end flag, used when `windows` is `None`.
    pub wake_on_end: bool,
    /// Multiple power-off windows per day. When `Some`, supersedes the legacy single-window fields.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub windows: Option<Vec<PowerScheduleWindow>>,
}

impl Default for PowerSchedule {
    fn default() -> Self {
        Self {
            enabled: false,
            off_time: "23:00".to_string(),
            on_time: "07:00".to_string(),
            days: vec![1, 2, 3, 4, 5, 6, 7],
            wake_on_end: true,
            windows: None,
        }
    }
}

impl PowerSchedule {
    /// Returns the effective list of power-off windows (falling back to legacy fields when `windows` is `None`).
    pub fn effective_windows(&self) -> Vec<PowerScheduleWindow> {
        match &self.windows {
            Some(list) => list.clone(),
            None => vec![PowerScheduleWindow {
                id: "default".to_string(),
                label: None,
                enabled: true,
                off_time: self.off_time.clone(),
                on_time: self.on_time.clone(),
                days: self.days.clone(),
                wake_on_end: self.wake_on_end,
            }],
        }
    }

    /// Returns true if `now` falls inside any enabled power-off window.
    pub fn is_off_window(&self, now: chrono::NaiveDateTime) -> bool {
        if !self.enabled {
            return false;
        }
        self.effective_windows().iter().any(|w| w.is_active(now))
    }

    /// Returns true if any currently active power-off window has `wake_on_end` enabled.
    pub fn active_wake_on_end(&self, now: chrono::NaiveDateTime) -> bool {
        if !self.enabled {
            return false;
        }
        self.effective_windows()
            .iter()
            .any(|w| w.is_active(now) && w.wake_on_end)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct TvConfig {
    pub id: String,
    pub name: String,
    pub ip: String,
    pub mac: Option<String>,
    pub port: u16,
    pub token: Option<String>,
    pub api_mode: ApiMode,
    pub change_time: String,
    pub freezing_c: f64,
    pub hot_c: f64,
    pub catalog_mode: CatalogMode,
    pub frame_style: FrameStyle,
    pub power_schedule: PowerSchedule,
}

impl Default for TvConfig {
    fn default() -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            name: "Samsung The Frame".to_string(),
            ip: String::new(),
            mac: None,
            port: 8002,
            token: None,
            api_mode: ApiMode::Auto,
            change_time: DEFAULT_CHANGE_TIME.to_string(),
            freezing_c: DEFAULT_FREEZING_C,
            hot_c: DEFAULT_HOT_C,
            catalog_mode: CatalogMode::Mixed,
            frame_style: FrameStyle::Modern,
            power_schedule: PowerSchedule::default(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub id: String,
    pub shown_on: String, // YYYY-MM-DD
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UploadEntry {
    pub artwork_id: String,
    pub content_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct TvState {
    pub current: Option<String>,
    pub shown_on: Option<String>,
    pub manual: bool,
    pub reason: String,
    pub forecast: Vec<String>,
    pub rotation: bool,
    pub pending: bool,
    /// Ordered oldest -> newest (matching Python dict insertion order)
    pub history: Vec<HistoryEntry>,
    /// FIFO queue of uploads owned by us on the TV
    pub uploads: Vec<UploadEntry>,
    pub hidden: Vec<String>,
    pub forgotten: Vec<String>,
    pub queued: Option<String>,
    pub favorites: Vec<String>,
    pub unfavorites: Vec<String>,
    pub settings: Settings,
}

impl Default for TvState {
    fn default() -> Self {
        Self {
            current: None,
            shown_on: None,
            manual: false,
            reason: String::new(),
            forecast: Vec::new(),
            rotation: true,
            pending: false,
            history: Vec::new(),
            uploads: Vec::new(),
            hidden: Vec::new(),
            forgotten: Vec::new(),
            queued: None,
            favorites: Vec::new(),
            unfavorites: Vec::new(),
            settings: Settings::default(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TvRecord {
    pub config: TvConfig,
    pub state: TvState,
}

// --- Catalog / Artwork DTOs ---

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ArtistInfo {
    pub name: String,
    pub born: Option<i32>,
    pub died: Option<i32>,
    pub nationality: Option<String>,
}

impl ArtistInfo {
    pub fn life(&self) -> Option<String> {
        match (self.born, self.died) {
            (Some(b), Some(d)) => Some(format!("{b}–{d}")),
            (Some(b), None) => Some(format!("b. {b}")),
            (None, Some(d)) => Some(format!("d. {d}")),
            (None, None) => None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DateInfo {
    pub display: Option<String>,
    pub year: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CollectionInfo {
    pub institution: Option<String>,
    pub accession_number: Option<String>,
    pub url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct RightsInfo {
    pub artwork: Option<String>,
    pub reproduction: Option<String>,
    pub license_url: Option<String>,
    pub credit: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ThumbInfo {
    pub file: String,
    pub bytes: Option<u64>,
    pub sha256: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ImageInfo {
    pub file: String,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub bytes: Option<u64>,
    pub sha256: Option<String>,
    pub thumb: Option<ThumbInfo>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TagsInfo {
    #[serde(default)]
    pub seasons: Vec<String>,
    #[serde(default)]
    pub weather: Vec<String>,
    #[serde(default)]
    pub occasions: Vec<String>,
    #[serde(default)]
    pub subjects: Vec<String>,
    #[serde(default)]
    pub topical: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ContentInfo {
    #[serde(default)]
    pub nudity: bool,
    #[serde(default)]
    pub violence: bool,
    #[serde(default)]
    pub religious: bool,
    #[serde(default)]
    pub mythology: bool,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Artwork {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub artist: ArtistInfo,
    #[serde(default)]
    pub date: Option<DateInfo>,
    pub medium: Option<String>,
    pub collection: Option<CollectionInfo>,
    pub rights: Option<RightsInfo>,
    pub colors: Option<ColorAnalysis>,
    #[serde(default = "default_tier")]
    pub tier: String,
    #[serde(default)]
    pub tags: TagsInfo,
    #[serde(default)]
    pub content: ContentInfo,
    #[serde(default)]
    pub description: HashMap<String, String>,
    pub image: ImageInfo,
    #[serde(default)]
    pub is_personal: bool,
    #[serde(default)]
    pub fit_mode: Option<FitMode>,
    #[serde(default)]
    pub matte_color: Option<String>,
    #[serde(default)]
    pub created_at: Option<String>,
}

fn default_tier() -> String {
    "a".to_string()
}

impl Artwork {
    pub fn description_for(&self, lang: &str) -> Option<String> {
        let short = lang.split(['-', '_']).next().unwrap_or("en");
        self.description
            .get(short)
            .or_else(|| self.description.get("en"))
            .or_else(|| self.description.values().next())
            .cloned()
    }

    pub fn to_selection_work(&self, effective_tier: &str) -> Work {
        Work {
            id: self.id.clone(),
            seasons: self.tags.seasons.iter().cloned().collect::<HashSet<_>>(),
            weather: self.tags.weather.iter().cloned().collect::<HashSet<_>>(),
            nudity: self.content.nudity,
            violence: self.content.violence,
            religious: self.content.religious,
            mythology: self.content.mythology,
            topical: self.tags.topical,
            occasions: self.tags.occasions.iter().cloned().collect::<HashSet<_>>(),
            subjects: self.tags.subjects.iter().cloned().collect::<HashSet<_>>(),
            tier: effective_tier.to_string(),
            warmth: self.colors.as_ref().map(|c| c.warmth),
            key: self.colors.as_ref().map(|c| c.key),
            shadows: self.colors.as_ref().map(|c| c.shadows),
        }
    }

    pub fn to_summary(&self, lang: &str, favorite: bool, effective_tier: &str) -> ArtworkSummary {
        ArtworkSummary {
            id: self.id.clone(),
            title: self.title.clone(),
            artist: self.artist.name.clone(),
            artist_life: self.artist.life(),
            date: self.date.as_ref().and_then(|d| d.display.clone()),
            medium: self.medium.clone(),
            collection: self.collection.as_ref().and_then(|c| c.institution.clone()),
            collection_url: self.collection.as_ref().and_then(|c| c.url.clone()),
            credit: self.rights.as_ref().and_then(|r| r.credit.clone()),
            description: self.description_for(lang),
            tier: effective_tier.to_string(),
            favorite,
            is_personal: self.is_personal,
            colors: self
                .colors
                .as_ref()
                .map(|c| c.dominant.clone())
                .unwrap_or_default(),
            seasons: self.tags.seasons.clone(),
            weather: self.tags.weather.clone(),
            occasions: self.tags.occasions.clone(),
            subjects: self.tags.subjects.clone(),
            image_url: format!("/media/images/{}.jpg", self.id),
            thumb_url: format!("/media/thumbs/{}.jpg", self.id),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CatalogIndex {
    pub schema_version: u32,
    pub generated: Option<String>,
    pub works: Vec<Artwork>,
}

// --- Frontend API Response DTOs ---

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArtworkSummary {
    pub id: String,
    pub title: String,
    pub artist: String,
    pub artist_life: Option<String>,
    pub date: Option<String>,
    pub medium: Option<String>,
    pub collection: Option<String>,
    pub collection_url: Option<String>,
    pub credit: Option<String>,
    pub description: Option<String>,
    pub tier: String,
    pub favorite: bool,
    pub is_personal: bool,
    pub colors: Vec<DominantColor>,
    pub seasons: Vec<String>,
    pub weather: Vec<String>,
    pub occasions: Vec<String>,
    pub subjects: Vec<String>,
    pub image_url: String,
    pub thumb_url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CandidateItem {
    pub id: String,
    pub title: String,
    pub artist: String,
    pub colors: Vec<DominantColor>,
    pub chance: f64,
    pub thumb_url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecentItem {
    pub id: String,
    pub title: String,
    pub artist: String,
    pub shown_on: String,
    pub favorite: bool,
    pub colors: Vec<DominantColor>,
    pub thumb_url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TvDashboardState {
    pub tv: TvConfig,
    pub current: Option<ArtworkSummary>,
    pub shown_on: Option<String>,
    pub manual: bool,
    pub reason: String,
    pub forecast: Vec<String>,
    pub rotation: bool,
    pub waiting_for_tv: bool,
    pub in_power_off_window: bool,
    pub error: Option<String>,
    pub catalogue_size: usize,
    pub everyday_works: usize,
    pub few_works_warning: bool,
    pub rules: Vec<String>,
    pub queued: Option<ArtworkSummary>,
    pub candidates: Vec<CandidateItem>,
    pub recent: Vec<RecentItem>,
    pub settings: Settings,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiscoveredTv {
    pub ip: String,
    pub name: String,
    pub model: Option<String>,
    pub mac: Option<String>,
}
