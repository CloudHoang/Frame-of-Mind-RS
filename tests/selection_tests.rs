use std::collections::{HashMap, HashSet};

use chrono::{Duration, NaiveDate};
use rand::rngs::StdRng;
use rand::SeedableRng;
use frame_of_mind_rs::core::selection::{
    candidates, choose, everyday_count, occasions_on, palette_matches, season_for, too_few_works,
    Palette, Preference, Selection, Settings, Work,
};

fn today() -> NaiveDate {
    NaiveDate::from_ymd_opt(2027, 1, 15).unwrap()
}

fn sset(items: &[&str]) -> HashSet<String> {
    items.iter().map(|s| s.to_string()).collect()
}

fn mk(id: &str, seasons: &[&str], weather: &[&str]) -> Work {
    Work {
        id: id.into(),
        seasons: sset(seasons),
        weather: sset(weather),
        ..Default::default()
    }
}

fn sample_works() -> Vec<Work> {
    vec![
        mk("skaters", &["winter"], &["freezing"]),
        mk("snowfield", &["winter"], &["snow"]),
        mk("harbour", &[], &[]),
        mk("poppies", &["summer"], &["sunny", "hot"]),
        mk("storm", &["summer"], &["storm"]),
        mk("blossom", &["spring"], &[]),
    ]
}

fn run_counts(
    settings: &Settings,
    season: &str,
    forecast: &HashSet<String>,
    history: &HashMap<String, NaiveDate>,
    exclude: &HashSet<String>,
) -> HashMap<String, usize> {
    let mut rng = StdRng::seed_from_u64(1);
    let works = sample_works();
    let mut counts = HashMap::new();
    for _ in 0..400 {
        let c = choose(&works, settings, today(), season, forecast, history, exclude, None, &mut rng)
            .expect("should choose");
        *counts.entry(c.id).or_insert(0) += 1;
    }
    counts
}

fn ids(pool: &frame_of_mind_rs::core::selection::Pool) -> HashSet<String> {
    pool.works.iter().map(|w| w.id.clone()).collect()
}

#[test]
fn test_season_for() {
    let cases = [
        ((2027, 1, 1), false, "winter"),
        ((2027, 3, 1), false, "spring"),
        ((2027, 8, 31), false, "summer"),
        ((2027, 11, 30), false, "autumn"),
        ((2027, 12, 1), false, "winter"),
        ((2027, 1, 1), true, "summer"),
        ((2027, 7, 1), true, "winter"),
    ];
    for ((y, m, d), southern, expected) in cases {
        assert_eq!(season_for(NaiveDate::from_ymd_opt(y, m, d).unwrap(), southern), expected);
    }
}

#[test]
fn test_season_and_weather_rules() {
    let empty = HashSet::new();
    let empty_h = HashMap::new();
    let s = Settings::default();

    let c = run_counts(&s, "winter", &empty, &empty_h, &empty);
    assert_eq!(c.keys().cloned().collect::<HashSet<_>>(), sset(&["skaters", "snowfield", "harbour"]));

    let s_off = Settings {
        season_mode: false,
        ..Default::default()
    };
    let c2 = run_counts(&s_off, "winter", &empty, &empty_h, &empty);
    assert_eq!(c2.len(), 6);

    let mut s_always = Settings::default();
    s_always.seasons.insert("spring".into(), Preference::Always);
    assert!(run_counts(&s_always, "winter", &empty, &empty_h, &empty).contains_key("blossom"));

    let mut s_never = Settings::default();
    s_never.seasons.insert("winter".into(), Preference::Never);
    assert_eq!(
        run_counts(&s_never, "winter", &empty, &empty_h, &empty)
            .keys()
            .cloned()
            .collect::<HashSet<_>>(),
        sset(&["harbour"])
    );

    let mut s_nw = Settings::default();
    s_nw.weather.insert("freezing".into(), Preference::Never);
    assert!(!run_counts(&s_nw, "winter", &sset(&["freezing"]), &empty_h, &empty).contains_key("skaters"));

    let boosted = run_counts(&s, "winter", &sset(&["freezing"]), &empty_h, &empty);
    assert!(boosted["skaters"] > 2 * boosted["harbour"]);

    let s_woff = Settings {
        weather_mode: false,
        ..Default::default()
    };
    let unboosted = run_counts(&s_woff, "winter", &sset(&["freezing"]), &empty_h, &empty);
    assert!(unboosted["skaters"] < 2 * unboosted["harbour"]);

    // Contradictions excluded
    let hot = run_counts(&s_off, "summer", &sset(&["hot"]), &empty_h, &empty);
    assert_eq!(
        hot.keys().cloned().collect::<HashSet<_>>(),
        sset(&["harbour", "poppies", "storm", "blossom"])
    );

    // Weather never empties pool
    let only_snow = vec![mk("snowfield", &[], &["snow"])];
    let mut rng = StdRng::seed_from_u64(1);
    let ch = choose(&only_snow, &s, today(), "summer", &sset(&["hot"]), &empty_h, &empty, None, &mut rng).unwrap();
    assert_eq!(ch.id, "snowfield");
}

#[test]
fn test_history_and_exclusions() {
    let empty = HashSet::new();
    let s = Settings::default();

    let mut history = HashMap::new();
    history.insert("skaters".into(), today() - Duration::days(3));
    history.insert("snowfield".into(), today() - Duration::days(100));
    let c = run_counts(&s, "winter", &empty, &history, &empty);
    assert_eq!(c.keys().cloned().collect::<HashSet<_>>(), sset(&["snowfield", "harbour"]));

    // Fallback to oldest
    let mut history2 = HashMap::new();
    history2.insert("skaters".into(), today() - Duration::days(1));
    history2.insert("snowfield".into(), today() - Duration::days(5));
    history2.insert("harbour".into(), today() - Duration::days(2));
    let c2 = run_counts(&s, "winter", &empty, &history2, &empty);
    assert_eq!(c2.keys().cloned().collect::<HashSet<_>>(), sset(&["snowfield"]));

    // Exclude
    let c3 = run_counts(&s, "winter", &empty, &HashMap::new(), &sset(&["harbour"]));
    assert!(!c3.contains_key("harbour"));
}

#[test]
fn test_topical_and_content() {
    let empty = HashSet::new();
    let empty_h = HashMap::new();
    let mut rng = StdRng::seed_from_u64(1);

    let ws = vec![
        Work { id: "a".into(), nudity: true, ..Default::default() },
        Work { id: "b".into(), ..Default::default() },
    ];
    assert_eq!(choose(&ws, &Settings::default(), today(), "winter", &empty, &empty_h, &empty, None, &mut rng).unwrap().id, "b");
    assert!(choose(&[Work { id: "v".into(), violence: true, ..Default::default() }], &Settings::default(), today(), "winter", &empty, &empty_h, &empty, None, &mut rng).is_none());

    let topical = vec![
        Work { id: "rainy-street".into(), weather: sset(&["rain"]), topical: true, ..Default::default() },
        Work { id: "harbour".into(), ..Default::default() },
    ];
    let pool_sun = candidates(&topical, &Settings::default(), today(), "winter", &sset(&["sunny"]), &empty_h, &empty, None).unwrap();
    assert_eq!(ids(&pool_sun), sset(&["harbour"]));

    let pool_rain = candidates(&topical, &Settings::default(), today(), "winter", &sset(&["rain"]), &empty_h, &empty, None).unwrap();
    assert_eq!(ids(&pool_rain), sset(&["rainy-street", "harbour"]));
}

#[test]
fn test_occasions_western_and_vietnamese() {
    assert_eq!(occasions_on(NaiveDate::from_ymd_opt(2026, 12, 25).unwrap(), None), sset(&["christmas"]));
    assert_eq!(occasions_on(NaiveDate::from_ymd_opt(2026, 12, 31).unwrap(), None), sset(&["new_years_eve"]));
    assert_eq!(occasions_on(NaiveDate::from_ymd_opt(2025, 4, 26).unwrap(), None), sset(&["kings_day"]));
    assert_eq!(occasions_on(NaiveDate::from_ymd_opt(2027, 5, 4).unwrap(), Some("NL")), sset(&["ww2_remembrance"]));
    assert_eq!(occasions_on(NaiveDate::from_ymd_opt(2027, 5, 8).unwrap(), Some("NL")), HashSet::new());
    assert_eq!(occasions_on(NaiveDate::from_ymd_opt(2027, 5, 8).unwrap(), Some("GB")), sset(&["ww2_remembrance"]));

    // Vietnamese occasions
    assert!(occasions_on(NaiveDate::from_ymd_opt(2026, 2, 17).unwrap(), Some("VN")).contains("tet"));
    assert!(occasions_on(NaiveDate::from_ymd_opt(2026, 9, 25).unwrap(), Some("VN")).contains("mid_autumn"));
    assert!(occasions_on(NaiveDate::from_ymd_opt(2026, 9, 2).unwrap(), Some("VN")).contains("vn_national_day"));

    let vn_defaults = Settings::occasion_defaults(Some("VN"));
    assert!(vn_defaults["tet"]);
    assert!(vn_defaults["mid_autumn"]);
    assert!(vn_defaults["vn_national_day"]);
    assert!(!vn_defaults["kings_day"]);
}

#[test]
fn test_tiers_subjects_palette_and_everyday_count() {
    let empty = HashSet::new();
    let empty_h = HashMap::new();

    let tiered = vec![
        Work { id: "s1".into(), tier: "s".into(), ..Default::default() },
        Work { id: "a1".into(), tier: "a".into(), ..Default::default() },
        Work { id: "b1".into(), tier: "b".into(), ..Default::default() },
        Work { id: "c1".into(), tier: "c".into(), ..Default::default() },
    ];
    let mut s = Settings {
        selection: Selection::Curated,
        ..Default::default()
    };
    assert_eq!(ids(&candidates(&tiered, &s, today(), "winter", &empty, &empty_h, &empty, None).unwrap()), sset(&["s1", "a1"]));
    s.selection = Selection::Everything;
    let ch = candidates(&tiered, &s, today(), "winter", &empty, &empty_h, &empty, None).unwrap().chances();
    assert!((ch["s1"] - 2.0 * ch["a1"]).abs() < 1e-9);
    assert!((ch["a1"] - 2.0 * ch["b1"]).abs() < 1e-9);
    assert!((ch["a1"] - 4.0 * ch["c1"]).abs() < 1e-9);

    // Palette
    let coloured: Vec<Work> = (0..20)
        .map(|i| Work {
            id: format!("w{i}"),
            warmth: Some(-1.0 + (i as f64) / 10.0),
            key: Some((i as f64) / 20.0),
            shadows: Some((i as f64) / 20.0),
            ..Default::default()
        })
        .collect();
    assert_eq!(palette_matches(&coloured, Palette::Warm), sset(&["w15", "w16", "w17", "w18", "w19"]));
    assert_eq!(palette_matches(&coloured, Palette::Cool), sset(&["w0", "w1", "w2", "w3", "w4"]));
    assert_eq!(palette_matches(&coloured, Palette::Light), sset(&["w15", "w16", "w17", "w18", "w19"]));
    assert_eq!(palette_matches(&coloured, Palette::Dark), sset(&["w0", "w1", "w2"]));

    // Everyday count & too_few_works
    assert!(too_few_works(50, &Settings { repeat_days: 60, ..Default::default() }));
    assert!(!too_few_works(61, &Settings { repeat_days: 60, ..Default::default() }));
    assert!(too_few_works(15, &Settings { repeat_days: 7, ..Default::default() }));
    assert!(!too_few_works(25, &Settings { repeat_days: 7, ..Default::default() }));
    assert_eq!(everyday_count(&coloured, &Settings::default(), &sset(&["w0"])), 19);
}
