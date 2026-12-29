use std::collections::{BTreeMap, HashMap, HashSet};

use chrono::{Datelike, Duration, NaiveDate, Weekday};
use rand::distributions::WeightedIndex;
use rand::prelude::*;
use serde::{Deserialize, Serialize};

use crate::core::lunar::{easter_sunday, is_vn_mid_autumn, is_vn_tet};

pub const SEASONS: &[&str] = &["spring", "summer", "autumn", "winter"];

pub const WEATHER_TYPES: &[&str] = &[
    "sunny",
    "calm",
    "wind",
    "storm",
    "rain",
    "fog",
    "snow",
    "freezing",
    "hot",
    "clear_night",
];

pub const SUBJECTS: &[&str] = &["nature", "cityscape", "still_life", "people"];

/// All occasions (8 original + 3 Vietnamese occasions).
pub const ALL_OCCASIONS: &[&str] = &[
    "christmas",
    "new_years_eve",
    "easter",
    "kings_day",
    "independence_day",
    "bastille_day",
    "armistice_day",
    "ww2_remembrance",
    "tet",
    "mid_autumn",
    "vn_national_day",
];

pub const MIN_WORKS: usize = 20;
pub const MATCH_WEIGHT: f64 = 5.0;
pub const PALETTE_WEIGHT: f64 = 3.0;

pub fn tier_weight(tier: &str) -> f64 {
    match tier {
        "s" => 2.0,
        "a" => 1.0,
        "b" => 0.5,
        "c" => 0.25,
        _ => 1.0,
    }
}

pub fn conflicts_for(tag: &str) -> &'static [&'static str] {
    match tag {
        "snow" | "freezing" => &["hot"],
        "hot" => &["freezing", "snow"],
        "calm" => &["storm"],
        "storm" => &["calm"],
        _ => &[],
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Selection {
    Curated,
    #[default]
    Broad,
    Everything,
}

impl Selection {
    pub fn allows_tier(self, tier: &str) -> bool {
        match self {
            Selection::Curated => matches!(tier, "s" | "a"),
            Selection::Broad => matches!(tier, "s" | "a" | "b"),
            Selection::Everything => matches!(tier, "s" | "a" | "b" | "c"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Palette {
    #[default]
    Any,
    Warm,
    Cool,
    Light,
    Dark,
}

impl Palette {
    pub fn as_str(self) -> &'static str {
        match self {
            Palette::Any => "any",
            Palette::Warm => "warm",
            Palette::Cool => "cool",
            Palette::Light => "light",
            Palette::Dark => "dark",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Preference {
    #[default]
    Auto,
    Always,
    Never,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Work {
    pub id: String,
    pub seasons: HashSet<String>,
    pub weather: HashSet<String>,
    pub nudity: bool,
    pub violence: bool,
    pub religious: bool,
    pub mythology: bool,
    pub topical: bool,
    pub occasions: HashSet<String>,
    pub subjects: HashSet<String>,
    pub tier: String,
    pub warmth: Option<f64>,
    pub key: Option<f64>,
    pub shadows: Option<f64>,
}

impl Default for Work {
    fn default() -> Self {
        Self {
            id: String::new(),
            seasons: HashSet::new(),
            weather: HashSet::new(),
            nudity: false,
            violence: false,
            religious: false,
            mythology: false,
            topical: false,
            occasions: HashSet::new(),
            subjects: HashSet::new(),
            tier: "a".to_string(),
            warmth: None,
            key: None,
            shadows: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Settings {
    pub season_mode: bool,
    pub weather_mode: bool,
    pub seasons: BTreeMap<String, Preference>,
    pub weather: BTreeMap<String, Preference>,
    pub repeat_days: u32,
    pub allow_nudity: bool,
    pub allow_violence: bool,
    pub allow_religious: bool,
    pub allow_mythology: bool,
    pub occasions: BTreeMap<String, bool>,
    pub occasion_nudity: bool,
    pub occasion_violence: bool,
    pub occasion_religious: bool,
    pub selection: Selection,
    pub palette: Palette,
    pub subjects: BTreeMap<String, bool>,
}

impl Default for Settings {
    fn default() -> Self {
        Self::for_country(None)
    }
}

impl Settings {
    pub fn occasion_defaults(country: Option<&str>) -> BTreeMap<String, bool> {
        let c = country.map(|s| s.to_uppercase());
        let cd = c.as_deref();
        let mut map = BTreeMap::new();
        for &name in ALL_OCCASIONS {
            let on = match name {
                "christmas" | "new_years_eve" => true,
                "easter" => false,
                "kings_day" => cd == Some("NL"),
                "independence_day" => cd == Some("US"),
                "bastille_day" => cd == Some("FR"),
                "armistice_day" => matches!(cd, Some("AU" | "BE" | "CA" | "FR" | "GB" | "NZ")),
                "ww2_remembrance" => matches!(cd, Some("BE" | "FR" | "GB" | "NL")),
                "tet" | "mid_autumn" | "vn_national_day" => cd == Some("VN"),
                _ => false,
            };
            map.insert(name.to_string(), on);
        }
        map
    }

    pub fn for_country(country: Option<&str>) -> Self {
        Self {
            season_mode: true,
            weather_mode: true,
            seasons: SEASONS
                .iter()
                .map(|&s| (s.to_string(), Preference::Auto))
                .collect(),
            weather: WEATHER_TYPES
                .iter()
                .map(|&w| (w.to_string(), Preference::Auto))
                .collect(),
            repeat_days: 60,
            allow_nudity: false,
            allow_violence: false,
            allow_religious: false,
            allow_mythology: true,
            occasions: Self::occasion_defaults(country),
            occasion_nudity: false,
            occasion_violence: false,
            occasion_religious: true,
            selection: Selection::Broad,
            palette: Palette::Any,
            subjects: SUBJECTS.iter().map(|&s| (s.to_string(), true)).collect(),
        }
    }

    /// Ensure any newly added occasion/season/weather/subject keys exist with defaults.
    pub fn fill_missing_defaults(&mut self, country: Option<&str>) {
        for &s in SEASONS {
            self.seasons.entry(s.to_string()).or_insert(Preference::Auto);
        }
        for &w in WEATHER_TYPES {
            self.weather.entry(w.to_string()).or_insert(Preference::Auto);
        }
        for &s in SUBJECTS {
            self.subjects.entry(s.to_string()).or_insert(true);
        }
        for (k, v) in Self::occasion_defaults(country) {
            self.occasions.entry(k).or_insert(v);
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Choice {
    pub id: String,
    pub reason: String,
    pub pool_size: usize,
}

#[derive(Debug, Clone)]
pub struct Pool {
    pub works: Vec<Work>,
    pub weights: Vec<f64>,
    pub reasons: Vec<String>,
}

impl Pool {
    pub fn chances(&self) -> HashMap<String, f64> {
        let total: f64 = self.weights.iter().sum();
        if total <= 0.0 {
            return HashMap::new();
        }
        self.works
            .iter()
            .zip(self.weights.iter())
            .map(|(w, &wt)| (w.id.clone(), wt / total))
            .collect()
    }
}

/// Return the occasions that fall on a date, in a country where the date depends on it.
pub fn occasions_on(day: NaiveDate, country: Option<&str>) -> HashSet<String> {
    let mut found = HashSet::new();
    let easter = easter_sunday(day.year());
    let delta = (day - easter).num_days();
    if (-2..=1).contains(&delta) {
        found.insert("easter".to_string());
    }
    if day.month() == 12 && (24..=26).contains(&day.day()) {
        found.insert("christmas".to_string());
    }
    if day.month() == 12 && day.day() == 31 {
        found.insert("new_years_eve".to_string());
    }
    // King's Day: 27 April, or 26 April when 27th is Sunday
    let mut kings = NaiveDate::from_ymd_opt(day.year(), 4, 27).unwrap();
    if kings.weekday() == Weekday::Sun {
        kings = NaiveDate::from_ymd_opt(day.year(), 4, 26).unwrap();
    }
    if day == kings {
        found.insert("kings_day".to_string());
    }
    if day.month() == 7 && day.day() == 4 {
        found.insert("independence_day".to_string());
    }
    if day.month() == 7 && day.day() == 14 {
        found.insert("bastille_day".to_string());
    }
    if day.month() == 11 && day.day() == 11 {
        found.insert("armistice_day".to_string());
    }
    let is_nl = country.is_some_and(|c| c.eq_ignore_ascii_case("NL"));
    if day.month() == 5 && ((is_nl && matches!(day.day(), 4 | 5)) || (!is_nl && day.day() == 8)) {
        found.insert("ww2_remembrance".to_string());
    }
    // Vietnamese occasions
    if is_vn_tet(day) {
        found.insert("tet".to_string());
    }
    if is_vn_mid_autumn(day) {
        found.insert("mid_autumn".to_string());
    }
    if day.month() == 9 && day.day() == 2 {
        found.insert("vn_national_day".to_string());
    }
    found
}

/// Return the meteorological season for a date.
pub fn season_for(day: NaiveDate, southern: bool) -> &'static str {
    let mut index = ((day.month() % 12) / 3) as usize; // Dec-Feb 0, Mar-May 1, Jun-Aug 2, Sep-Nov 3
    if southern {
        index = (index + 2) % 4;
    }
    ["winter", "spring", "summer", "autumn"][index]
}

pub fn palette_matches(works: &[Work], palette: Palette) -> HashSet<String> {
    let (share, high) = match palette {
        Palette::Any => return HashSet::new(),
        Palette::Warm => (0.25, true),
        Palette::Cool => (0.25, false),
        Palette::Light => (0.25, true),
        Palette::Dark => (0.15, false),
    };

    let mut scored: Vec<(f64, &str)> = works
        .iter()
        .filter_map(|w| {
            let v = match palette {
                Palette::Warm | Palette::Cool => w.warmth,
                Palette::Light => w.shadows,
                Palette::Dark => w.key,
                Palette::Any => None,
            };
            v.map(|val| (val, w.id.as_str()))
        })
        .collect();

    if scored.is_empty() {
        return HashSet::new();
    }

    scored.sort_by(|a, b| {
        if high {
            b.0.total_cmp(&a.0).then_with(|| b.1.cmp(a.1))
        } else {
            a.0.total_cmp(&b.0).then_with(|| a.1.cmp(b.1))
        }
    });

    // Python round() ties to even; for typical sizes standard round().max(1.0) matches closely.
    let take_idx = ((scored.len() as f64) * share).round().max(1.0) as usize - 1;
    let cutoff = scored[take_idx.min(scored.len() - 1)].0;

    scored
        .into_iter()
        .filter(|&(v, _)| if high { v >= cutoff } else { v <= cutoff })
        .map(|(_, id)| id.to_string())
        .collect()
}

fn permitted<'a>(works: &'a [Work], settings: &Settings, excluded: &HashSet<String>) -> Vec<&'a Work> {
    let never_seasons: HashSet<&str> = settings
        .seasons
        .iter()
        .filter(|(_, &p)| p == Preference::Never)
        .map(|(s, _)| s.as_str())
        .collect();
    let never_weather: HashSet<&str> = settings
        .weather
        .iter()
        .filter(|(_, &p)| p == Preference::Never)
        .map(|(w, _)| w.as_str())
        .collect();
    let hidden_subjects: HashSet<&str> = settings
        .subjects
        .iter()
        .filter(|(_, &on)| !on)
        .map(|(s, _)| s.as_str())
        .collect();

    works
        .iter()
        .filter(|w| {
            !excluded.contains(&w.id)
                && !w.seasons.iter().any(|s| never_seasons.contains(s.as_str()))
                && !w.weather.iter().any(|wt| never_weather.contains(wt.as_str()))
                && settings.selection.allows_tier(&w.tier)
                && !w.subjects.iter().any(|s| hidden_subjects.contains(s.as_str()))
        })
        .collect()
}

fn content_ok(work: &Work, settings: &Settings) -> bool {
    (settings.allow_nudity || !work.nudity)
        && (settings.allow_violence || !work.violence)
        && (settings.allow_religious || !work.religious)
        && (settings.allow_mythology || !work.mythology)
}

pub fn everyday_count(works: &[Work], settings: &Settings, exclude: &HashSet<String>) -> usize {
    permitted(works, settings, exclude)
        .into_iter()
        .filter(|w| w.occasions.is_empty() && content_ok(w, settings))
        .count()
}

pub fn too_few_works(count: usize, settings: &Settings) -> bool {
    count < (settings.repeat_days as usize).max(MIN_WORKS)
}

fn unrepeated(
    pool: Vec<Work>,
    weights: Vec<f64>,
    reasons: Vec<String>,
    history: &HashMap<String, NaiveDate>,
    today: NaiveDate,
    repeat_days: u32,
) -> Pool {
    let cutoff = today - Duration::days(repeat_days as i64);
    let min_date = NaiveDate::MIN;

    let fresh_indices: Vec<usize> = pool
        .iter()
        .enumerate()
        .filter(|(_, w)| history.get(&w.id).copied().unwrap_or(min_date) <= cutoff)
        .map(|(i, _)| i)
        .collect();

    if !fresh_indices.is_empty() {
        let chosen_works = fresh_indices.iter().map(|&i| pool[i].clone()).collect();
        let chosen_weights = fresh_indices.iter().map(|&i| weights[i]).collect();
        return Pool {
            works: chosen_works,
            weights: chosen_weights,
            reasons,
        };
    }

    let oldest = pool
        .iter()
        .map(|w| history.get(&w.id).copied().unwrap_or(min_date))
        .min()
        .unwrap_or(min_date);

    let oldest_indices: Vec<usize> = pool
        .iter()
        .enumerate()
        .filter(|(_, w)| history.get(&w.id).copied().unwrap_or(min_date) == oldest)
        .map(|(i, _)| i)
        .collect();

    let chosen_works = oldest_indices.iter().map(|&i| pool[i].clone()).collect();
    let chosen_weights = oldest_indices.iter().map(|&i| weights[i]).collect();
    Pool {
        works: chosen_works,
        weights: chosen_weights,
        reasons,
    }
}

#[allow(clippy::too_many_arguments)]
pub fn candidates(
    works: &[Work],
    settings: &Settings,
    today: NaiveDate,
    season: &str,
    forecast: &HashSet<String>,
    history: &HashMap<String, NaiveDate>,
    exclude: &HashSet<String>,
    country: Option<&str>,
) -> Option<Pool> {
    let in_palette = palette_matches(works, settings.palette);
    let weight_of = |w: &Work| -> f64 {
        tier_weight(&w.tier) * if in_palette.contains(&w.id) { PALETTE_WEIGHT } else { 1.0 }
    };

    let never_seasons: HashSet<&str> = settings
        .seasons
        .iter()
        .filter(|(_, &p)| p == Preference::Never)
        .map(|(s, _)| s.as_str())
        .collect();
    let never_weather: HashSet<&str> = settings
        .weather
        .iter()
        .filter(|(_, &p)| p == Preference::Never)
        .map(|(w, _)| w.as_str())
        .collect();

    // 1. Never always wins
    let base = permitted(works, settings, exclude);

    // 2. Occasions take over on their day
    let today_occasions: HashSet<String> = occasions_on(today, country)
        .into_iter()
        .filter(|o| settings.occasions.get(o).copied().unwrap_or(false))
        .collect();

    if !today_occasions.is_empty() {
        let festive: Vec<Work> = base
            .iter()
            .copied()
            .filter(|w| {
                w.occasions.iter().any(|o| today_occasions.contains(o))
                    && (settings.allow_nudity || settings.occasion_nudity || !w.nudity)
                    && (settings.allow_violence || settings.occasion_violence || !w.violence)
                    && (settings.allow_religious || settings.occasion_religious || !w.religious)
                    && (settings.allow_mythology || !w.mythology)
            })
            .cloned()
            .collect();
        if !festive.is_empty() {
            let mut names: Vec<String> = festive
                .iter()
                .flat_map(|w| w.occasions.iter().filter(|o| today_occasions.contains(*o)).cloned())
                .collect::<HashSet<_>>()
                .into_iter()
                .collect();
            names.sort();
            let weights: Vec<f64> = festive.iter().map(weight_of).collect();
            return Some(unrepeated(festive, weights, names, history, today, settings.repeat_days));
        }
    }

    let mut allowed: Vec<&Work> = base.into_iter().filter(|w| content_ok(w, settings)).collect();
    if allowed.is_empty() {
        return None;
    }

    let ordinary: Vec<&Work> = allowed.iter().copied().filter(|w| w.occasions.is_empty()).collect();
    if !ordinary.is_empty() {
        allowed = ordinary;
    }

    let mut reasons: Vec<String> = Vec::new();

    // 3. Season sets the pool
    let mut pool = allowed;
    if settings.season_mode {
        let mut wanted: HashSet<&str> = HashSet::new();
        wanted.insert(season);
        for (s, &p) in &settings.seasons {
            if p == Preference::Always {
                wanted.insert(s.as_str());
            }
        }
        for s in &never_seasons {
            wanted.remove(s);
        }
        let in_season: Vec<&Work> = pool
            .iter()
            .copied()
            .filter(|w| w.seasons.is_empty() || w.seasons.iter().any(|s| wanted.contains(s.as_str())))
            .collect();
        if !in_season.is_empty() {
            pool = in_season;
            reasons.push(season.to_string());
        }
    }

    // 4. Weather adjusts odds & filters topical / conflicts
    let mut active: HashSet<String> = HashSet::new();
    if settings.weather_mode {
        for f in forecast {
            if !never_weather.contains(f.as_str()) {
                active.insert(f.clone());
            }
        }
        for (t, &p) in &settings.weather {
            if p == Preference::Always && !never_weather.contains(t.as_str()) {
                active.insert(t.clone());
            }
        }
        let untopical: Vec<&Work> = pool
            .iter()
            .copied()
            .filter(|w| !w.topical || w.weather.iter().any(|wt| active.contains(wt)))
            .collect();
        if !untopical.is_empty() {
            pool = untopical;
        }
        if !active.is_empty() {
            let fitting: Vec<&Work> = pool
                .iter()
                .copied()
                .filter(|w| {
                    !w.weather
                        .iter()
                        .any(|tag| conflicts_for(tag).iter().any(|&c| active.contains(c)))
                })
                .collect();
            if !fitting.is_empty() {
                pool = fitting;
            }
        }
    }

    let final_works: Vec<Work> = pool.into_iter().cloned().collect();
    let weights: Vec<f64> = final_works
        .iter()
        .map(|w| {
            let weather_boost = if w.weather.iter().any(|wt| active.contains(wt)) {
                MATCH_WEIGHT
            } else {
                1.0
            };
            weight_of(w) * weather_boost
        })
        .collect();

    Some(unrepeated(
        final_works,
        weights,
        reasons,
        history,
        today,
        settings.repeat_days,
    ))
}

#[allow(clippy::too_many_arguments)]
pub fn choose<R: Rng + ?Sized>(
    works: &[Work],
    settings: &Settings,
    today: NaiveDate,
    season: &str,
    forecast: &HashSet<String>,
    history: &HashMap<String, NaiveDate>,
    exclude: &HashSet<String>,
    country: Option<&str>,
    rng: &mut R,
) -> Option<Choice> {
    let pool = candidates(works, settings, today, season, forecast, history, exclude, country)?;
    let dist = WeightedIndex::new(&pool.weights).ok()?;
    let chosen = &pool.works[dist.sample(rng)];

    let mut reasons = pool.reasons.clone();
    if palette_matches(works, settings.palette).contains(&chosen.id) {
        reasons.push(format!("{} palette", settings.palette.as_str()));
    }
    if settings.weather_mode && !forecast.is_empty() {
        let mut matched: Vec<String> = chosen
            .weather
            .iter()
            .filter(|wt| forecast.contains(*wt))
            .cloned()
            .collect();
        if !matched.is_empty() {
            matched.sort();
            reasons.push(format!("matches the forecast: {}", matched.join(", ")));
        }
    }

    let reason = if reasons.is_empty() {
        "any".to_string()
    } else {
        reasons.join("; ")
    };

    Some(Choice {
        id: chosen.id.clone(),
        reason,
        pool_size: pool.works.len(),
    })
}
