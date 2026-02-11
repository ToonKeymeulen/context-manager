use std::fs;
use std::path::PathBuf;

use crate::models::AppConfig;

fn get_data_dir() -> PathBuf {
    let base = dirs::data_dir()
        .expect("failed to resolve data directory")
        .join("com.contextstack.manager");
    fs::create_dir_all(&base).ok();
    base
}

fn get_config_path() -> PathBuf {
    get_data_dir().join("config.json")
}

fn get_active_context_path() -> PathBuf {
    get_data_dir().join("active_context.txt")
}

pub fn load_config() -> AppConfig {
    let path = get_config_path();
    if path.exists() {
        let data = fs::read_to_string(&path).unwrap_or_default();
        serde_json::from_str(&data).unwrap_or_default()
    } else {
        AppConfig::default()
    }
}

pub fn save_config(config: &AppConfig) {
    let path = get_config_path();
    let data = serde_json::to_string_pretty(config).expect("failed to serialize config");
    fs::write(&path, data).expect("failed to write config file");
}

pub fn load_active_context_id() -> Option<String> {
    let path = get_active_context_path();
    if path.exists() {
        let id = fs::read_to_string(&path)
            .unwrap_or_default()
            .trim()
            .to_string();
        if id.is_empty() {
            None
        } else {
            Some(id)
        }
    } else {
        None
    }
}

pub fn save_active_context_id(id: Option<&str>) {
    let path = get_active_context_path();
    fs::write(&path, id.unwrap_or("")).expect("failed to write active context");
}
