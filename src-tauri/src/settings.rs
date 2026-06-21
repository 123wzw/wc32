use std::fs;
use std::path::PathBuf;
use anyhow::{Result, Context};
use serde::{Deserialize, Serialize};
use crate::models::Settings;

const SETTINGS_FILE: &str = "settings.json";

fn get_settings_path() -> Result<PathBuf> {
    let mut path = dirs::data_local_dir()
        .context("Failed to get data directory")?;
    path.push("game-config-sync");
    fs::create_dir_all(&path)?;
    path.push(SETTINGS_FILE);
    Ok(path)
}

pub fn load_settings() -> Result<Settings> {
    let path = get_settings_path()?;
    if !path.exists() {
        return Ok(Settings {
            server_url: Some("http://localhost:8080".to_string()),
        });
    }
    
    let content = fs::read_to_string(&path)
        .with_context(|| format!("Failed to read settings file: {:?}", path))?;
    let settings: Settings = serde_json::from_str(&content)
        .context("Failed to parse settings JSON")?;
    Ok(settings)
}

pub fn save_settings(settings: &Settings) -> Result<()> {
    let path = get_settings_path()?;
    let content = serde_json::to_string_pretty(settings)
        .context("Failed to serialize settings")?;
    fs::write(&path, content)
        .with_context(|| format!("Failed to write settings file: {:?}", path))?;
    Ok(())
}
