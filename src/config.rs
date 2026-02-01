use nexus::paths::get_addon_dir;
use once_cell::sync::Lazy;
use parking_lot::Mutex;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

const CONFIG_FILENAME: &str = "user_config.json";

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct UserConfig {
    #[serde(default)]
    pub markerpacks_location: String,
    #[serde(default)]
    pub library_urls: Vec<String>,
    #[serde(default)]
    pub auto_update: bool,
}

#[derive(Debug, Clone, Default)]
pub struct RuntimeConfig {
    pub show_main_window: bool,
    pub markerpacks_location: String,
    pub library_urls: Vec<String>,
    pub auto_update: bool,
}

pub static RUNTIME_CONFIG: Lazy<Mutex<RuntimeConfig>> =
    Lazy::new(|| Mutex::new(RuntimeConfig::default()));

pub static USER_CONFIG: Lazy<Mutex<UserConfig>> =
    Lazy::new(|| Mutex::new(UserConfig::default()));

fn get_config_path() -> Option<PathBuf> {
    get_addon_dir("mp_manager").map(|p| p.join(CONFIG_FILENAME))
}

pub fn load_user_config() {
    if let Some(path) = get_config_path() {
        if path.exists() {
            if let Ok(json) = fs::read_to_string(&path) {
                if let Ok(config) = serde_json::from_str::<UserConfig>(&json) {
                    let mut rt = RUNTIME_CONFIG.lock();
                    rt.markerpacks_location = config.markerpacks_location.clone();
                    rt.library_urls = config.library_urls.clone();
                    rt.auto_update = config.auto_update;
                    *USER_CONFIG.lock() = config;
                    return;
                }
            }
        }
    }
}

pub fn save_user_config() {
    let json = {
        let rt = RUNTIME_CONFIG.lock();
        let mut user_cfg = USER_CONFIG.lock();
        user_cfg.markerpacks_location = rt.markerpacks_location.clone();
        user_cfg.library_urls = rt.library_urls.clone();
        user_cfg.auto_update = rt.auto_update;
        drop(rt);
        let result = serde_json::to_string_pretty(&*user_cfg);
        drop(user_cfg);
        result
    };

    if let Ok(json) = json {
        if let Some(path) = get_config_path() {
            if let Some(dir) = path.parent() {
                let _ = fs::create_dir_all(dir);
            }
            let _ = fs::write(&path, json);
        }
    }
}
