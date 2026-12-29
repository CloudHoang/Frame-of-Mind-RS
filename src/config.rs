use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use crate::models::DEFAULT_CATALOG_URL;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct WeatherConfig {
    /// "open_meteo" | "openweathermap" | "disabled"
    pub provider: String,
    pub city: String,
    pub country_code: String,
    pub lat: f64,
    pub lon: f64,
    pub owm_api_key: String,
}

impl Default for WeatherConfig {
    fn default() -> Self {
        Self {
            provider: "open_meteo".to_string(),
            city: "Ho Chi Minh City".to_string(),
            country_code: "VN".to_string(),
            lat: 10.8231,
            lon: 106.6297,
            owm_api_key: String::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct NotificationConfig {
    pub telegram_token: String,
    pub telegram_chat_id: String,
    pub webhook_url: String,
    pub webhook_secret: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct GlobalConfig {
    pub language: String,
    pub theme: String,
    pub catalog_url: String,
    pub auth_enabled: bool,
    pub auth_password_hash: Option<String>,
    pub session_secret: String,
    pub weather: WeatherConfig,
    pub notifications: NotificationConfig,
}

impl Default for GlobalConfig {
    fn default() -> Self {
        Self {
            language: "vi".to_string(),
            theme: "system".to_string(),
            catalog_url: DEFAULT_CATALOG_URL.to_string(),
            auth_enabled: false,
            auth_password_hash: None,
            session_secret: uuid::Uuid::new_v4().to_string(),
            weather: WeatherConfig::default(),
            notifications: NotificationConfig::default(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct DataPaths {
    pub root: PathBuf,
}

impl DataPaths {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    pub fn config_file(&self) -> PathBuf {
        self.root.join("config.json")
    }

    pub fn tvs_dir(&self) -> PathBuf {
        self.root.join("tvs")
    }

    pub fn tv_file(&self, id: &str) -> PathBuf {
        self.tvs_dir().join(format!("{id}.json"))
    }

    pub fn personal_dir(&self) -> PathBuf {
        self.root.join("personal")
    }

    pub fn personal_catalog_file(&self) -> PathBuf {
        self.personal_dir().join("catalog.json")
    }

    pub fn personal_images_dir(&self) -> PathBuf {
        self.personal_dir().join("images")
    }

    pub fn personal_thumbs_dir(&self) -> PathBuf {
        self.personal_dir().join("thumbs")
    }

    pub fn cache_images_dir(&self) -> PathBuf {
        self.root.join("cache").join("images")
    }

    pub fn cache_thumbs_dir(&self) -> PathBuf {
        self.root.join("cache").join("thumbs")
    }

    pub fn ensure_dirs(&self) -> Result<()> {
        for dir in [
            self.root.clone(),
            self.tvs_dir(),
            self.personal_dir(),
            self.personal_images_dir(),
            self.personal_thumbs_dir(),
            self.cache_images_dir(),
            self.cache_thumbs_dir(),
        ] {
            fs::create_dir_all(&dir)
                .with_context(|| format!("failed to create directory {}", dir.display()))?;
        }
        Ok(())
    }
}

/// Atomic crash-safe JSON writer: write to `<file>.tmp`, fsync, then rename.
pub fn atomic_write_json<T: Serialize>(path: &Path, value: &T) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let tmp_path = path.with_extension("json.tmp");
    let data = serde_json::to_vec_pretty(value)?;
    {
        let mut f = fs::File::create(&tmp_path)
            .with_context(|| format!("failed to create {}", tmp_path.display()))?;
        f.write_all(&data)?;
        f.sync_all()?;
    }
    fs::rename(&tmp_path, path)
        .with_context(|| format!("failed to rename {} -> {}", tmp_path.display(), path.display()))?;
    Ok(())
}

/// Atomic crash-safe binary writer: write to `<file>.part`, fsync, then rename.
pub fn atomic_write_bytes(path: &Path, bytes: &[u8]) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let tmp_path = path.with_extension("part");
    {
        let mut f = fs::File::create(&tmp_path)
            .with_context(|| format!("failed to create {}", tmp_path.display()))?;
        f.write_all(bytes)?;
        f.sync_all()?;
    }
    fs::rename(&tmp_path, path)
        .with_context(|| format!("failed to rename {} -> {}", tmp_path.display(), path.display()))?;
    Ok(())
}

pub fn read_json_or_default<T: DeserializeOwned + Default>(path: &Path) -> Result<T> {
    if !path.exists() {
        return Ok(T::default());
    }
    let raw = fs::read(path).with_context(|| format!("failed to read {}", path.display()))?;
    let parsed = serde_json::from_slice(&raw)
        .with_context(|| format!("failed to parse JSON {}", path.display()))?;
    Ok(parsed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_atomic_json_roundtrip() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("config.json");
        let mut cfg = GlobalConfig::default();
        cfg.weather.city = "Hanoi".into();
        atomic_write_json(&file, &cfg).unwrap();
        let loaded: GlobalConfig = read_json_or_default(&file).unwrap();
        assert_eq!(loaded.weather.city, "Hanoi");
    }
}
