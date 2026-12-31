use std::fs;
use std::sync::Arc;

use axum::body::Body;
use axum::http::{header, Method, Request, StatusCode};
use image::{Rgb, RgbImage};
use serde_json::json;
use tempfile::tempdir;
use tower::ServiceExt;
use frame_of_mind_rs::catalog::source::sha256_bytes;
use frame_of_mind_rs::config::{atomic_write_json, DataPaths, GlobalConfig};
use frame_of_mind_rs::manager::AppManager;
use frame_of_mind_rs::models::TvConfig;
use frame_of_mind_rs::tv::MockDisplayDriver;
use frame_of_mind_rs::web::build_router;

fn create_local_catalog(dir: &std::path::Path, count: usize) {
    let images_dir = dir.join("images");
    fs::create_dir_all(&images_dir).unwrap();

    let mut works = Vec::new();
    for i in 0..count {
        let id = format!("work-{i:02}");
        let img = RgbImage::from_pixel(64, 36, Rgb([(i * 15 % 255) as u8, 120, 180]));
        let mut jpg = Vec::new();
        let mut enc = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpg, 80);
        enc.encode_image(&img).unwrap();
        let sha = sha256_bytes(&jpg);
        fs::write(images_dir.join(format!("{id}.jpg")), &jpg).unwrap();

        works.push(json!({
            "id": id,
            "title": format!("Artwork {i}"),
            "artist": { "name": format!("Artist {i}") },
            "tier": if i == 0 { "s" } else { "a" },
            "tags": {
                "seasons": [],
                "weather": [],
                "occasions": [],
                "subjects": ["nature"]
            },
            "content": { "nudity": false, "violence": false, "religious": false, "mythology": false },
            "description": { "en": format!("Description {i}") },
            "image": {
                "file": format!("{id}.jpg"),
                "width": 3840,
                "height": 2160,
                "bytes": jpg.len(),
                "sha256": sha
            }
        }));
    }

    let catalog = json!({
        "schema_version": 1,
        "works": works
    });
    fs::write(
        dir.join("catalog.json"),
        serde_json::to_vec_pretty(&catalog).unwrap(),
    )
    .unwrap();
}

async fn setup_test_app(
    catalog_works: usize,
) -> (
    tempfile::TempDir,
    Arc<AppManager>,
    Arc<MockDisplayDriver>,
    axum::Router,
) {
    let dir = tempdir().unwrap();
    let cat_dir = dir.path().join("local_catalog");
    create_local_catalog(&cat_dir, catalog_works);

    let data_dir = dir.path().join("data");
    let paths = DataPaths::new(&data_dir);
    paths.ensure_dirs().unwrap();

    let mut cfg = GlobalConfig {
        catalog_url: cat_dir.to_string_lossy().to_string(),
        ..Default::default()
    };
    cfg.weather.provider = "disabled".to_string();
    atomic_write_json(&paths.config_file(), &cfg).unwrap();

    let driver = Arc::new(MockDisplayDriver::online());
    let mgr = AppManager::new(paths, driver.clone()).await.unwrap();
    let router = build_router(mgr.clone());
    (dir, mgr, driver, router)
}

#[tokio::test]
async fn test_multi_tv_lifecycle_and_tv_keep_cleanup() {
    let (_dir, mgr, driver, app) = setup_test_app(12).await;

    // 1. Create 2 TVs via REST API
    let res1 = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/tvs")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    json!({ "name": "Living Room", "ip": "192.168.1.50" }).to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res1.status(), StatusCode::OK);
    let tv1: TvConfig = serde_json::from_slice(
        &axum::body::to_bytes(res1.into_body(), 1024 * 1024)
            .await
            .unwrap(),
    )
    .unwrap();

    let tv2 = mgr
        .create_tv(TvConfig {
            name: "Bedroom".into(),
            ip: "192.168.1.51".into(),
            ..Default::default()
        })
        .await
        .unwrap();

    assert_eq!(mgr.list_tvs().await.len(), 2);

    // 2. Show 10 distinct artworks on TV1 -> TV_KEEP=8 should delete 2 oldest uploads
    for i in 0..10 {
        mgr.show_artwork(&tv1.id, &format!("work-{i:02}"), true, "test".into())
            .await
            .unwrap();
    }
    assert_eq!(driver.uploaded_count(), 8);
    assert_eq!(driver.deleted_ids().len(), 2);

    // 3. Test queued artwork takes priority on show_next_auto
    mgr.set_queued(&tv2.id, Some("work-05".into())).await.unwrap();
    let chosen = mgr.show_next_auto(&tv2.id).await.unwrap();
    assert_eq!(chosen.as_deref(), Some("work-05"));

    let st2 = mgr.dashboard_state(&tv2.id).await.unwrap();
    assert_eq!(st2.current.as_ref().unwrap().id, "work-05");
    assert_eq!(st2.reason, "chosen in advance");
    assert!(st2.queued.is_none());

    // 4. Test favorite / unfavorite / hide
    mgr.set_favorite(&tv2.id, "work-05", true).await.unwrap();
    assert!(mgr.dashboard_state(&tv2.id).await.unwrap().current.unwrap().favorite);

    mgr.hide_artwork(&tv2.id, "work-05").await.unwrap();
    // Hiding current artwork auto-advances to another work
    assert_ne!(mgr.dashboard_state(&tv2.id).await.unwrap().current.unwrap().id, "work-05");

    // 5. Offline TV sets waiting_for_tv (pending = true)
    driver.set_online(false);
    mgr.show_artwork(&tv1.id, "work-11", true, "offline test".into())
        .await
        .unwrap();
    assert!(mgr.dashboard_state(&tv1.id).await.unwrap().waiting_for_tv);

    // 6. Embedded Web UI serves index.html at /
    let home = app
        .clone()
        .oneshot(Request::builder().uri("/").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(home.status(), StatusCode::OK);
}

#[tokio::test]
async fn test_optional_password_auth() {
    let (_dir, mgr, _driver, app) = setup_test_app(3).await;

    // Default: auth disabled -> /api/tvs succeeds without cookie
    let ok_res = app
        .clone()
        .oneshot(Request::builder().uri("/api/tvs").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(ok_res.status(), StatusCode::OK);

    // Enable auth via PUT /api/system/config
    let enable_res = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::PUT)
                .uri("/api/system/config")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    json!({ "auth_enabled": true, "auth_password": "secret-pass" }).to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(enable_res.status(), StatusCode::OK);

    // Now /api/tvs requires auth -> 401
    let unauth = app
        .clone()
        .oneshot(Request::builder().uri("/api/tvs").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(unauth.status(), StatusCode::UNAUTHORIZED);

    // Login -> gets session cookie
    let login = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/auth/login")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(json!({ "password": "secret-pass" }).to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(login.status(), StatusCode::OK);
    let cookie = login
        .headers()
        .get(header::SET_COOKIE)
        .unwrap()
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap()
        .to_string();

    // Authenticated request succeeds
    let authed = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/tvs")
                .header(header::COOKIE, cookie)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(authed.status(), StatusCode::OK);
    let _ = mgr;
}

#[tokio::test]
async fn test_power_off_schedule_logic_and_enforcement() {
    use chrono::NaiveDate;
    use frame_of_mind_rs::models::PowerSchedule;

    // 1. Overnight schedule 23:00 -> 07:00 on Mon..Fri (1..=5)
    let sched = PowerSchedule {
        enabled: true,
        off_time: "23:00".into(),
        on_time: "07:00".into(),
        days: vec![1, 2, 3, 4, 5],
        wake_on_end: true,
    };
    // Monday 2026-12-28 23:30 -> inside window
    let mon_night = NaiveDate::from_ymd_opt(2026, 12, 28)
        .unwrap()
        .and_hms_opt(23, 30, 0)
        .unwrap();
    assert!(sched.is_off_window(mon_night));
    // Tuesday 2026-12-29 06:30 -> still inside Monday's overnight window
    let tue_early = NaiveDate::from_ymd_opt(2026, 12, 29)
        .unwrap()
        .and_hms_opt(6, 30, 0)
        .unwrap();
    assert!(sched.is_off_window(tue_early));
    // Tuesday 07:00 -> window ended
    let tue_seven = NaiveDate::from_ymd_opt(2026, 12, 29)
        .unwrap()
        .and_hms_opt(7, 0, 0)
        .unwrap();
    assert!(!sched.is_off_window(tue_seven));
    // Saturday 2026-12-26 23:30 -> day 6 not enabled
    let sat_night = NaiveDate::from_ymd_opt(2026, 12, 26)
        .unwrap()
        .and_hms_opt(23, 30, 0)
        .unwrap();
    assert!(!sched.is_off_window(sat_night));

    // 2. End-to-end enforcement with MockDisplayDriver
    let (_dir, mgr, driver, _app) = setup_test_app(3).await;
    let idle = std::time::Duration::from_millis(80);
    let tv = mgr
        .create_tv(TvConfig {
            name: "Bedroom Frame".into(),
            ip: "192.168.1.60".into(),
            power_schedule: PowerSchedule {
                enabled: true,
                // Always-active window covering full day except 1 minute
                off_time: "00:00".into(),
                on_time: "23:59".into(),
                days: vec![1, 2, 3, 4, 5, 6, 7],
                wake_on_end: true,
            },
            ..Default::default()
        })
        .await
        .unwrap();

    // 2a. TV is online and actively used (NOT in Art Mode) -> must NOT power off
    driver.set_online(true);
    driver.set_art_mode(false);
    mgr.check_power_schedules_with_idle(idle).await;
    tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    mgr.check_power_schedules_with_idle(idle).await;
    assert_eq!(driver.power_off_calls(), 0);

    // 2b. TV switches to Art Mode -> starts idle countdown, should NOT power off immediately
    driver.set_art_mode(true);
    driver.set_selected(Some("MY_F0001".into()));
    mgr.check_power_schedules_with_idle(idle).await;
    assert_eq!(driver.power_off_calls(), 0);

    // 2c. User changes artwork in Art Mode before idle timeout -> resets countdown
    tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    driver.set_selected(Some("MY_F0002".into()));
    mgr.check_power_schedules_with_idle(idle).await;
    assert_eq!(driver.power_off_calls(), 0);

    // Even 50ms after artwork change (still < 80ms), should not power off yet
    tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    mgr.check_power_schedules_with_idle(idle).await;
    assert_eq!(driver.power_off_calls(), 0);

    // 2d. After remaining idle in Art Mode past threshold with no changes -> powers off
    tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    mgr.check_power_schedules_with_idle(idle).await;
    assert_eq!(driver.power_off_calls(), 1);

    // Pushing an artwork during power-off window should defer (pending = true) and NOT upload
    mgr.show_artwork(&tv.id, "work-00", true, "during sleep".into())
        .await
        .unwrap();
    let st = mgr.dashboard_state(&tv.id).await.unwrap();
    assert!(st.waiting_for_tv);
    assert!(st.in_power_off_window);
    assert_eq!(driver.uploaded_count(), 0);

    // Disable power-off schedule -> exiting window should trigger wake_to_art_mode + push pending
    mgr.patch_tv_settings(
        &tv.id,
        None,
        None,
        Some(json!({
            "power_schedule": {
                "enabled": false,
                "off_time": "23:00",
                "on_time": "07:00",
                "days": [1, 2, 3, 4, 5, 6, 7],
                "wake_on_end": true
            }
        })),
    )
    .await
    .unwrap();
    mgr.check_power_schedules_with_idle(idle).await;
    assert_eq!(driver.wake_calls(), 1);
    assert_eq!(driver.uploaded_count(), 1);
    assert!(!mgr.dashboard_state(&tv.id).await.unwrap().waiting_for_tv);
}
