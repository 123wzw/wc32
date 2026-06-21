use std::fs;
use std::path::{Path, PathBuf};
use anyhow::{Result, Context};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::Utc;
use crate::models::ConfigVersion;

const VERSION_INDEX_FILE: &str = "version_index.json";
const VERSION_ARCHIVE_DIR: &str = "versions";

#[derive(Debug, Clone, Serialize, Deserialize)]
struct VersionIndex {
    versions: Vec<ConfigVersion>,
}

fn get_versions_dir() -> Result<PathBuf> {
    let mut path = dirs::data_local_dir()
        .context("Failed to get data directory")?;
    path.push("game-config-sync");
    path.push(VERSION_ARCHIVE_DIR);
    fs::create_dir_all(&path)?;
    Ok(path)
}

fn get_index_file_path() -> Result<PathBuf> {
    let mut path = dirs::data_local_dir()
        .context("Failed to get data directory")?;
    path.push("game-config-sync");
    path.push(VERSION_INDEX_FILE);
    Ok(path)
}

fn load_index() -> Result<VersionIndex> {
    let path = get_index_file_path()?;
    if !path.exists() {
        return Ok(VersionIndex { versions: Vec::new() });
    }
    let content = fs::read_to_string(&path)
        .with_context(|| format!("Failed to read version index: {:?}", path))?;
    let index: VersionIndex = serde_json::from_str(&content)
        .unwrap_or(VersionIndex { versions: Vec::new() });
    Ok(index)
}

fn save_index(index: &VersionIndex) -> Result<()> {
    let path = get_index_file_path()?;
    let content = serde_json::to_string_pretty(index)
        .context("Failed to serialize version index")?;
    fs::write(&path, content)
        .with_context(|| format!("Failed to write version index: {:?}", path))?;
    Ok(())
}

pub fn save_version_snapshot(
    game_id: &str,
    game_name: &str,
    action: &str,
    archive_bytes: &[u8],
    file_count: usize,
    total_size: u64,
) -> Result<String> {
    let version_id = Uuid::new_v4().to_string();
    let timestamp = Utc::now().timestamp_millis();

    let versions_dir = get_versions_dir()?;
    let archive_file_name = format!("{}_{}.bin", game_id, version_id);
    let archive_path = versions_dir.join(&archive_file_name);

    fs::write(&archive_path, archive_bytes)
        .with_context(|| format!("Failed to write version archive: {:?}", archive_path))?;

    let action_label = match action {
        "upload" => "上传快照",
        "download" => "拉取快照",
        "auto_upload" => "自动上传（退出游戏）",
        "auto_download" => "自动拉取（启动游戏）",
        _ => action,
    };

    let naive = chrono::DateTime::from_timestamp_millis(timestamp)
        .map(|d| d.naive_utc())
        .unwrap_or_default();
    let utc_dt: chrono::DateTime<Utc> = Utc.from_utc_datetime(&naive);
    let local_dt: chrono::DateTime<chrono::Local> = chrono::DateTime::from(utc_dt);

    let label = format!(
        "{} - {} - {}",
        game_name,
        action_label,
        local_dt.format("%Y-%m-%d %H:%M:%S").to_string()
    );

    let version = ConfigVersion {
        version_id: version_id.clone(),
        game_id: game_id.to_string(),
        timestamp,
        action: action.to_string(),
        label,
        file_count,
        total_size,
        archive_path: archive_path.to_string_lossy().to_string(),
    };

    let mut index = load_index().unwrap_or(VersionIndex { versions: Vec::new() });
    index.versions.insert(0, version);

    const MAX_VERSIONS_PER_GAME: usize = 10;
    let game_versions: Vec<_> = index.versions.iter()
        .filter(|v| v.game_id == game_id)
        .skip(MAX_VERSIONS_PER_GAME)
        .map(|v| v.version_id.clone())
        .collect();
    for old_id in game_versions {
        if let Some(pos) = index.versions.iter().position(|v| v.version_id == old_id) {
            let old = &index.versions[pos];
            let _ = fs::remove_file(&old.archive_path);
            index.versions.remove(pos);
        }
    }

    save_index(&index)?;
    Ok(version_id)
}

pub fn list_versions(game_id: Option<&str>) -> Result<Vec<ConfigVersion>> {
    let index = load_index()?;
    let versions: Vec<ConfigVersion> = match game_id {
        Some(gid) => index.versions.into_iter()
            .filter(|v| v.game_id == gid)
            .collect(),
        None => index.versions,
    };
    Ok(versions)
}

pub fn get_version(version_id: &str) -> Result<Option<ConfigVersion>> {
    let index = load_index()?;
    Ok(index.versions.into_iter().find(|v| v.version_id == version_id))
}

pub fn restore_version(version_id: &str) -> Result<Vec<u8>> {
    let version = get_version(version_id)?
        .ok_or_else(|| anyhow::anyhow!("Version not found: {}", version_id))?;
    let archive_path = Path::new(&version.archive_path);
    let bytes = fs::read(archive_path)
        .with_context(|| format!("Failed to read version archive: {:?}", archive_path))?;
    Ok(bytes)
}

pub fn delete_version(version_id: &str) -> Result<()> {
    let mut index = load_index()?;
    if let Some(pos) = index.versions.iter().position(|v| v.version_id == version_id) {
        let old = &index.versions[pos];
        let _ = fs::remove_file(&old.archive_path);
        index.versions.remove(pos);
        save_index(&index)?;
    }
    Ok(())
}
