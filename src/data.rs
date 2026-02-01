use once_cell::sync::Lazy;
use parking_lot::Mutex;
use serde::{Deserialize, Deserializer};
use serde::de::DeserializeOwned;
use std::collections::HashMap;

fn lenient_default<'de, D, T>(deserializer: D) -> Result<T, D::Error>
where
    D: Deserializer<'de>,
    T: Default + DeserializeOwned,
{
    let value = serde_json::Value::deserialize(deserializer)?;
    if value.is_null() {
        return Ok(T::default());
    }
    serde_json::from_value(value).or_else(|_| Ok(T::default()))
}

#[derive(Debug, Clone, Deserialize)]
#[allow(dead_code)]
pub struct RemoteMarkerPack {
    #[serde(rename = "Name")]
    pub name: String,
    #[serde(rename = "Description", default, deserialize_with = "lenient_default")]
    pub description: String,
    #[serde(rename = "Download")]
    pub download: String,
    #[serde(rename = "Info", default, deserialize_with = "lenient_default")]
    pub info: String,
    #[serde(rename = "FileName")]
    pub file_name: String,
    #[serde(rename = "Categories", default, deserialize_with = "lenient_default")]
    pub categories: String,
    #[serde(rename = "Version")]
    pub version: Option<String>,
    #[serde(rename = "Size", default, deserialize_with = "lenient_default")]
    pub size: f64,
    #[serde(rename = "AuthorName", default, deserialize_with = "lenient_default")]
    pub author_name: String,
    #[serde(rename = "AuthorUsername", default, deserialize_with = "lenient_default")]
    pub author_username: String,
    #[serde(rename = "LastUpdate", default, deserialize_with = "lenient_default")]
    pub last_update: String,
    #[serde(rename = "TotalDownloads", default, deserialize_with = "lenient_default")]
    pub total_downloads: u64,
    #[serde(rename = "DistinctDownloads", default, deserialize_with = "lenient_default")]
    pub distinct_downloads: u64,
}

#[derive(Debug, Clone, PartialEq)]
pub enum PackStatus {
    NotInstalled,
    Installed,
    UpdateAvailable,
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct MarkerPackEntry {
    pub remote: RemoteMarkerPack,
    pub status: PackStatus,
    pub source_url: String,
}

#[derive(Debug, Clone, PartialEq)]
pub enum FetchStatus {
    Idle,
    Fetching,
    Error(String),
}

#[derive(Debug, Clone, PartialEq)]
pub enum DownloadStatus {
    Downloading,
    Completed,
    Failed(String),
}

pub struct LibraryState {
    pub packs: Vec<MarkerPackEntry>,
    pub fetch_status: FetchStatus,
    pub active_downloads: HashMap<String, DownloadStatus>,
}

impl Default for LibraryState {
    fn default() -> Self {
        Self {
            packs: Vec::new(),
            fetch_status: FetchStatus::Idle,
            active_downloads: HashMap::new(),
        }
    }
}

pub static LIBRARY: Lazy<Mutex<LibraryState>> =
    Lazy::new(|| Mutex::new(LibraryState::default()));
