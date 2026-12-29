use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use anyhow::{bail, Context, Result};
use image::imageops::FilterType;
use reqwest::Client;
use sha2::{Digest, Sha256};

use crate::config::atomic_write_bytes;
use crate::models::{Artwork, CatalogIndex, CACHE_KEEP, THUMB_KEEP, THUMB_WIDTH};

#[derive(Debug, Clone)]
pub struct CatalogSource {
    pub location: String,
    client: Client,
}

impl CatalogSource {
    pub fn new(location: impl Into<String>) -> Self {
        let client = Client::builder()
            .timeout(Duration::from_secs(120))
            .user_agent("frame-of-mind-rs/0.1")
            .build()
            .expect("http client");
        Self {
            location: location.into().trim_end_matches('/').to_string(),
            client,
        }
    }

    pub fn is_remote(&self) -> bool {
        self.location.starts_with("http://") || self.location.starts_with("https://")
    }

    pub async fn load(&self) -> Result<Vec<Artwork>> {
        let raw = self.read_bytes("catalog.json").await?;
        let index: CatalogIndex =
            serde_json::from_slice(&raw).context("failed to parse catalog.json")?;
        if index.schema_version != 1 {
            bail!("unsupported catalog schema_version: {}", index.schema_version);
        }
        Ok(index.works)
    }

    pub async fn fetch_image(&self, artwork: &Artwork, cache_images_dir: &Path) -> Result<PathBuf> {
        let target = cache_images_dir.join(format!("{}.jpg", artwork.id));
        if target.exists() {
            if let Some(expected) = artwork.image.sha256.as_deref() {
                if sha256_file(&target).ok().as_deref() == Some(expected) {
                    touch_mtime(&target);
                    return Ok(target);
                }
            } else {
                touch_mtime(&target);
                return Ok(target);
            }
        }

        let rel = format!("images/{}", artwork.image.file);
        let bytes = self.read_bytes(&rel).await?;
        if let Some(expected) = artwork.image.sha256.as_deref() {
            let actual = sha256_bytes(&bytes);
            if actual != expected {
                bail!(
                    "SHA256 mismatch for {}: expected {}, got {}",
                    artwork.id,
                    expected,
                    actual
                );
            }
        }
        atomic_write_bytes(&target, &bytes)?;
        Ok(target)
    }

    pub async fn fetch_thumb(&self, artwork: &Artwork, cache_thumbs_dir: &Path) -> Result<Option<PathBuf>> {
        let target = cache_thumbs_dir.join(format!("{}.jpg", artwork.id));
        if target.exists() {
            return Ok(Some(target));
        }
        let Some(thumb) = artwork.image.thumb.as_ref() else {
            return Ok(None);
        };
        let rel = format!("thumbs/{}", thumb.file);
        let bytes = self.read_bytes(&rel).await?;
        if let Some(expected) = thumb.sha256.as_deref() {
            let actual = sha256_bytes(&bytes);
            if actual != expected {
                bail!("thumb SHA256 mismatch for {}", artwork.id);
            }
        }
        atomic_write_bytes(&target, &bytes)?;
        Ok(Some(target))
    }

    async fn read_bytes(&self, rel: &str) -> Result<Vec<u8>> {
        if self.is_remote() {
            let url = format!("{}/{}", self.location, rel);
            let resp = self
                .client
                .get(&url)
                .send()
                .await
                .with_context(|| format!("GET {url} failed"))?;
            if !resp.status().is_success() {
                bail!("GET {url} returned HTTP {}", resp.status());
            }
            Ok(resp.bytes().await?.to_vec())
        } else {
            let path = Path::new(&self.location).join(rel);
            let bytes = fs::read(&path)
                .with_context(|| format!("failed to read local catalog file {}", path.display()))?;
            Ok(bytes)
        }
    }
}

pub fn sha256_bytes(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    hex::encode(hasher.finalize())
}

pub fn sha256_file(path: &Path) -> Result<String> {
    let bytes = fs::read(path)?;
    Ok(sha256_bytes(&bytes))
}

pub fn touch_mtime(path: &Path) {
    if let Ok(file) = fs::OpenOptions::new().write(true).open(path) {
        let _ = file.set_modified(SystemTime::now());
    }
}

/// Generate a 480px JPEG thumbnail from a 4K image if catalog doesn't provide one.
pub fn make_thumbnail(src_image: &Path, dst_thumb: &Path) -> Result<()> {
    let img = image::open(src_image)
        .with_context(|| format!("failed to open {} for thumbnail", src_image.display()))?;
    let (w, h) = (img.width(), img.height());
    let new_h = ((h as f64) * (THUMB_WIDTH as f64) / (w.max(1) as f64))
        .round()
        .max(1.0) as u32;
    let resized = img.resize_exact(THUMB_WIDTH, new_h, FilterType::Lanczos3);
    let mut buf = Vec::new();
    let mut encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut buf, 82);
    encoder.encode_image(&resized.to_rgb8())?;
    atomic_write_bytes(dst_thumb, &buf)?;
    Ok(())
}

/// Prune cached 4K images to CACHE_KEEP newest files, never deleting any `protected_ids`.
pub fn prune_cache_images(dir: &Path, protected_ids: &HashSet<String>) {
    prune_jpg_dir(dir, CACHE_KEEP, protected_ids);
}

/// Prune cached thumbnails to THUMB_KEEP newest files.
pub fn prune_thumbs(dir: &Path) {
    prune_jpg_dir(dir, THUMB_KEEP, &HashSet::new());
}

fn prune_jpg_dir(dir: &Path, keep: usize, protected_ids: &HashSet<String>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let mut files: Vec<(PathBuf, String, SystemTime)> = entries
        .flatten()
        .filter_map(|e| {
            let p = e.path();
            if p.extension().and_then(|s| s.to_str()) != Some("jpg") {
                return None;
            }
            let stem = p.file_stem()?.to_str()?.to_string();
            let mtime = e.metadata().ok()?.modified().unwrap_or(SystemTime::UNIX_EPOCH);
            Some((p, stem, mtime))
        })
        .collect();

    if files.len() <= keep {
        return;
    }
    // Newest first
    files.sort_by_key(|a| std::cmp::Reverse(a.2));
    for (path, stem, _) in files.into_iter().skip(keep) {
        if !protected_ids.contains(&stem) {
            let _ = fs::remove_file(path);
        }
    }
}
