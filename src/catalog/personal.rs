use std::collections::HashMap;
use std::fs;

use anyhow::{Context, Result};
use chrono::Utc;
use image::imageops::FilterType;
use image::{DynamicImage, Rgb, RgbImage};
use serde::{Deserialize, Serialize};

use crate::config::{atomic_write_bytes, atomic_write_json, read_json_or_default, DataPaths};
use crate::core::colors::analyze_image;
use crate::models::{
    ArtistInfo, Artwork, ContentInfo, FitMode, ImageInfo, TagsInfo, ThumbInfo, THUMB_WIDTH,
};

use super::source::sha256_bytes;

pub const TARGET_W: u32 = 3840;
pub const TARGET_H: u32 = 2160;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PersonalUploadMeta {
    pub title: String,
    pub artist: String,
    pub description: Option<String>,
    pub fit_mode: FitMode,
    pub matte_color: Option<String>,
    pub tier: String,
    pub seasons: Vec<String>,
    pub weather: Vec<String>,
    pub occasions: Vec<String>,
    pub subjects: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PersonalUpdateMeta {
    pub title: Option<String>,
    pub artist: Option<String>,
    pub description: Option<String>,
    pub tier: Option<String>,
    pub seasons: Option<Vec<String>>,
    pub weather: Option<Vec<String>>,
    pub occasions: Option<Vec<String>>,
    pub subjects: Option<Vec<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
struct PersonalStore {
    works: Vec<Artwork>,
}

pub fn load_personal_artworks(paths: &DataPaths) -> Result<Vec<Artwork>> {
    let store: PersonalStore = read_json_or_default(&paths.personal_catalog_file())?;
    Ok(store.works)
}

fn save_personal_artworks(paths: &DataPaths, works: &[Artwork]) -> Result<()> {
    let store = PersonalStore {
        works: works.to_vec(),
    };
    atomic_write_json(&paths.personal_catalog_file(), &store)
}

fn parse_hex_color(hex: &str) -> Rgb<u8> {
    let clean = hex.trim().trim_start_matches('#');
    if clean.len() == 6 {
        if let (Ok(r), Ok(g), Ok(b)) = (
            u8::from_str_radix(&clean[0..2], 16),
            u8::from_str_radix(&clean[2..4], 16),
            u8::from_str_radix(&clean[4..6], 16),
        ) {
            return Rgb([r, g, b]);
        }
    }
    Rgb([20, 20, 20])
}

/// Process any uploaded photo into a 3840x2160 16:9 RGB image using Fill (center-crop) or Fit (matte border).
pub fn render_4k(img: &DynamicImage, fit_mode: FitMode, matte_hex: Option<&str>) -> RgbImage {
    let (src_w, src_h) = (img.width().max(1), img.height().max(1));
    let target_ratio = TARGET_W as f64 / TARGET_H as f64;
    let src_ratio = src_w as f64 / src_h as f64;

    match fit_mode {
        FitMode::Fill => {
            let (crop_w, crop_h) = if src_ratio > target_ratio {
                (((src_h as f64) * target_ratio).round() as u32, src_h)
            } else {
                (src_w, ((src_w as f64) / target_ratio).round() as u32)
            };
            let crop_w = crop_w.clamp(1, src_w);
            let crop_h = crop_h.clamp(1, src_h);
            let x = (src_w - crop_w) / 2;
            let y = (src_h - crop_h) / 2;
            let cropped = img.crop_imm(x, y, crop_w, crop_h);
            cropped
                .resize_exact(TARGET_W, TARGET_H, FilterType::Lanczos3)
                .to_rgb8()
        }
        FitMode::Fit => {
            let bg = parse_hex_color(matte_hex.unwrap_or("#141414"));
            let mut canvas = RgbImage::from_pixel(TARGET_W, TARGET_H, bg);
            let (new_w, new_h) = if src_ratio > target_ratio {
                (TARGET_W, ((TARGET_W as f64) / src_ratio).round() as u32)
            } else {
                (((TARGET_H as f64) * src_ratio).round() as u32, TARGET_H)
            };
            let new_w = new_w.clamp(1, TARGET_W);
            let new_h = new_h.clamp(1, TARGET_H);
            let resized = img.resize_exact(new_w, new_h, FilterType::Lanczos3).to_rgb8();
            let offset_x = ((TARGET_W - new_w) / 2) as i64;
            let offset_y = ((TARGET_H - new_h) / 2) as i64;
            image::imageops::overlay(&mut canvas, &resized, offset_x, offset_y);
            canvas
        }
    }
}

fn encode_jpeg(rgb: &RgbImage, quality: u8) -> Result<Vec<u8>> {
    let mut out = Vec::new();
    let mut enc = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, quality);
    enc.encode_image(rgb)?;
    Ok(out)
}

pub fn add_personal_photo(
    paths: &DataPaths,
    raw_bytes: &[u8],
    meta: PersonalUploadMeta,
) -> Result<Artwork> {
    let img = image::load_from_memory(raw_bytes).context("unsupported or corrupted image")?;
    let rendered = render_4k(&img, meta.fit_mode, meta.matte_color.as_deref());
    let rendered_dyn = DynamicImage::ImageRgb8(rendered);

    // Analyze colors (CIELAB + K-Means++)
    let colors = analyze_image(&rendered_dyn);

    // Encode 4K JPEG & 480px thumbnail
    let full_jpg = encode_jpeg(rendered_dyn.as_rgb8().unwrap(), 90)?;
    let full_sha = sha256_bytes(&full_jpg);

    let thumb_h = ((TARGET_H as f64) * (THUMB_WIDTH as f64) / (TARGET_W as f64)).round() as u32;
    let thumb_rgb = rendered_dyn
        .resize_exact(THUMB_WIDTH, thumb_h, FilterType::Lanczos3)
        .to_rgb8();
    let thumb_jpg = encode_jpeg(&thumb_rgb, 82)?;
    let thumb_sha = sha256_bytes(&thumb_jpg);

    let id = format!("personal-{}", &uuid::Uuid::new_v4().to_string()[..12]);
    let img_path = paths.personal_images_dir().join(format!("{id}.jpg"));
    let thumb_path = paths.personal_thumbs_dir().join(format!("{id}.jpg"));
    atomic_write_bytes(&img_path, &full_jpg)?;
    atomic_write_bytes(&thumb_path, &thumb_jpg)?;

    let mut desc_map = HashMap::new();
    if let Some(d) = meta.description.filter(|s| !s.trim().is_empty()) {
        desc_map.insert("en".to_string(), d.clone());
        desc_map.insert("vi".to_string(), d);
    }

    let tier = match meta.tier.as_str() {
        "s" | "a" | "b" | "c" => meta.tier,
        _ => "a".to_string(),
    };

    let artwork = Artwork {
        id: id.clone(),
        title: if meta.title.trim().is_empty() {
            "Untitled Photo".to_string()
        } else {
            meta.title.trim().to_string()
        },
        artist: ArtistInfo {
            name: if meta.artist.trim().is_empty() {
                "Personal".to_string()
            } else {
                meta.artist.trim().to_string()
            },
            born: None,
            died: None,
            nationality: None,
        },
        date: None,
        medium: Some("Photograph".to_string()),
        collection: Some(crate::models::CollectionInfo {
            institution: Some("Personal Library".to_string()),
            accession_number: None,
            url: None,
        }),
        rights: None,
        colors: Some(colors),
        tier,
        tags: TagsInfo {
            seasons: meta.seasons,
            weather: meta.weather,
            occasions: meta.occasions,
            subjects: if meta.subjects.is_empty() {
                vec!["nature".to_string()]
            } else {
                meta.subjects
            },
            topical: false,
        },
        content: ContentInfo::default(),
        description: desc_map,
        image: ImageInfo {
            file: format!("{id}.jpg"),
            width: Some(TARGET_W),
            height: Some(TARGET_H),
            bytes: Some(full_jpg.len() as u64),
            sha256: Some(full_sha),
            thumb: Some(ThumbInfo {
                file: format!("{id}.jpg"),
                bytes: Some(thumb_jpg.len() as u64),
                sha256: Some(thumb_sha),
            }),
        },
        is_personal: true,
        fit_mode: Some(meta.fit_mode),
        matte_color: meta.matte_color,
        created_at: Some(Utc::now().to_rfc3339()),
    };

    let mut works = load_personal_artworks(paths)?;
    works.push(artwork.clone());
    save_personal_artworks(paths, &works)?;
    Ok(artwork)
}

pub fn update_personal_photo(
    paths: &DataPaths,
    id: &str,
    patch: PersonalUpdateMeta,
) -> Result<Option<Artwork>> {
    let mut works = load_personal_artworks(paths)?;
    let Some(work) = works.iter_mut().find(|w| w.id == id) else {
        return Ok(None);
    };
    if let Some(t) = patch.title {
        work.title = t;
    }
    if let Some(a) = patch.artist {
        work.artist.name = a;
    }
    if let Some(d) = patch.description {
        work.description.insert("en".into(), d.clone());
        work.description.insert("vi".into(), d);
    }
    if let Some(tier) = patch.tier {
        if matches!(tier.as_str(), "s" | "a" | "b" | "c") {
            work.tier = tier;
        }
    }
    if let Some(seasons) = patch.seasons {
        work.tags.seasons = seasons;
    }
    if let Some(weather) = patch.weather {
        work.tags.weather = weather;
    }
    if let Some(occasions) = patch.occasions {
        work.tags.occasions = occasions;
    }
    if let Some(subjects) = patch.subjects {
        work.tags.subjects = subjects;
    }
    let updated = work.clone();
    save_personal_artworks(paths, &works)?;
    Ok(Some(updated))
}

pub fn delete_personal_photo(paths: &DataPaths, id: &str) -> Result<bool> {
    let mut works = load_personal_artworks(paths)?;
    let before = works.len();
    works.retain(|w| w.id != id);
    if works.len() == before {
        return Ok(false);
    }
    save_personal_artworks(paths, &works)?;
    let _ = fs::remove_file(paths.personal_images_dir().join(format!("{id}.jpg")));
    let _ = fs::remove_file(paths.personal_thumbs_dir().join(format!("{id}.jpg")));
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_personal_photo_fill_and_fit_4k() {
        let dir = tempdir().unwrap();
        let paths = DataPaths::new(dir.path());
        paths.ensure_dirs().unwrap();

        // Create a small portrait test PNG in memory
        let portrait = DynamicImage::ImageRgb8(RgbImage::from_pixel(200, 400, Rgb([200, 120, 60])));
        let mut raw = Vec::new();
        portrait
            .write_to(&mut std::io::Cursor::new(&mut raw), image::ImageFormat::Png)
            .unwrap();

        let art = add_personal_photo(
            &paths,
            &raw,
            PersonalUploadMeta {
                title: "Family Sunset".into(),
                artist: "Me".into(),
                fit_mode: FitMode::Fit,
                matte_color: Some("#222222".into()),
                tier: "s".into(),
                seasons: vec!["summer".into()],
                ..Default::default()
            },
        )
        .unwrap();

        assert!(art.is_personal);
        assert_eq!(art.image.width, Some(3840));
        assert_eq!(art.image.height, Some(2160));
        assert!(art.colors.is_some());
        assert!(paths.personal_images_dir().join(&art.image.file).exists());
        assert!(paths.personal_thumbs_dir().join(&art.image.file).exists());

        assert!(delete_personal_photo(&paths, &art.id).unwrap());
        assert!(!paths.personal_images_dir().join(&art.image.file).exists());
    }
}
