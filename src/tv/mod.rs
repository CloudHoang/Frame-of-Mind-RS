pub mod discovery;
pub mod samsung_frame;

use std::collections::HashSet;
use std::path::Path;
use std::sync::{Arc, Mutex};

use anyhow::{bail, Result};
use async_trait::async_trait;
use serde::{Deserialize, Serialize};

use crate::models::{ApiMode, TvConfig};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TvStatus {
    pub online: bool,
    pub art_mode: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub current_artwork: Option<String>,
    pub model: Option<String>,
    pub api_mode: ApiMode,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PairResult {
    pub ok: bool,
    pub message: String,
    pub token: Option<String>,
    pub mac: Option<String>,
    pub api_mode: ApiMode,
}

#[async_trait]
pub trait DisplayDriver: Send + Sync {
    async fn status(&self, tv: &TvConfig) -> Result<TvStatus>;
    async fn pair(&self, tv: &TvConfig) -> Result<PairResult>;
    async fn upload_image(&self, tv: &TvConfig, image_path: &Path) -> Result<String>;
    async fn select_image(&self, tv: &TvConfig, content_id: &str) -> Result<()>;
    async fn delete_image(&self, tv: &TvConfig, content_id: &str) -> Result<()>;
    /// Fully power off TV into deep standby (no Art Mode, motion sensor disabled).
    async fn power_off_full(&self, tv: &TvConfig) -> Result<()>;
    /// Wake TV (WoL + Art Mode) so Art Mode and built-in motion sensor resume normally.
    async fn wake_to_art_mode(&self, tv: &TvConfig) -> Result<()>;
}

/// Thread-safe mock driver for integration tests.
#[derive(Debug, Default, Clone)]
pub struct MockDisplayDriver {
    inner: Arc<Mutex<MockState>>,
}

#[derive(Debug, Default)]
pub struct MockState {
    pub online: bool,
    pub art_mode: bool,
    pub counter: u32,
    pub uploaded: HashSet<String>,
    pub selected: Option<String>,
    pub deleted: Vec<String>,
    pub power_off_calls: u32,
    pub wake_calls: u32,
}

impl MockDisplayDriver {
    pub fn online() -> Self {
        let d = Self::default();
        {
            let mut st = d.inner.lock().unwrap();
            st.online = true;
            st.art_mode = true;
        }
        d
    }

    pub fn set_online(&self, online: bool) {
        self.inner.lock().unwrap().online = online;
    }

    pub fn set_art_mode(&self, art_mode: bool) {
        self.inner.lock().unwrap().art_mode = art_mode;
    }

    pub fn set_selected(&self, content_id: Option<String>) {
        self.inner.lock().unwrap().selected = content_id;
    }

    pub fn selected(&self) -> Option<String> {
        self.inner.lock().unwrap().selected.clone()
    }

    pub fn uploaded_count(&self) -> usize {
        self.inner.lock().unwrap().uploaded.len()
    }

    pub fn deleted_ids(&self) -> Vec<String> {
        self.inner.lock().unwrap().deleted.clone()
    }

    pub fn power_off_calls(&self) -> u32 {
        self.inner.lock().unwrap().power_off_calls
    }

    pub fn wake_calls(&self) -> u32 {
        self.inner.lock().unwrap().wake_calls
    }
}

#[async_trait]
impl DisplayDriver for MockDisplayDriver {
    async fn status(&self, tv: &TvConfig) -> Result<TvStatus> {
        let st = self.inner.lock().unwrap();
        let art_mode = st.online && st.art_mode;
        Ok(TvStatus {
            online: st.online,
            art_mode,
            current_artwork: if art_mode { st.selected.clone() } else { None },
            model: Some("Mock Frame TV".into()),
            api_mode: tv.api_mode,
        })
    }

    async fn pair(&self, _tv: &TvConfig) -> Result<PairResult> {
        Ok(PairResult {
            ok: true,
            message: "Paired with mock TV".into(),
            token: Some("MOCK_TOKEN_123".into()),
            mac: Some("AA:BB:CC:DD:EE:FF".into()),
            api_mode: ApiMode::V4,
        })
    }

    async fn upload_image(&self, _tv: &TvConfig, image_path: &Path) -> Result<String> {
        let mut st = self.inner.lock().unwrap();
        if !st.online {
            bail!("Mock TV is offline");
        }
        if !image_path.exists() {
            bail!("Image file does not exist");
        }
        st.counter += 1;
        let cid = format!("MY_F{:04}", st.counter);
        st.uploaded.insert(cid.clone());
        st.selected = Some(cid.clone());
        Ok(cid)
    }

    async fn select_image(&self, _tv: &TvConfig, content_id: &str) -> Result<()> {
        let mut st = self.inner.lock().unwrap();
        if !st.online {
            bail!("Mock TV is offline");
        }
        if !st.uploaded.contains(content_id) {
            bail!("content_id {content_id} not found on mock TV");
        }
        st.selected = Some(content_id.to_string());
        Ok(())
    }

    async fn delete_image(&self, _tv: &TvConfig, content_id: &str) -> Result<()> {
        let mut st = self.inner.lock().unwrap();
        if !st.online {
            bail!("Mock TV is offline");
        }
        st.uploaded.remove(content_id);
        st.deleted.push(content_id.to_string());
        Ok(())
    }

    async fn power_off_full(&self, _tv: &TvConfig) -> Result<()> {
        let mut st = self.inner.lock().unwrap();
        st.power_off_calls += 1;
        st.online = false;
        st.art_mode = false;
        Ok(())
    }

    async fn wake_to_art_mode(&self, _tv: &TvConfig) -> Result<()> {
        let mut st = self.inner.lock().unwrap();
        st.wake_calls += 1;
        st.online = true;
        st.art_mode = true;
        Ok(())
    }
}
