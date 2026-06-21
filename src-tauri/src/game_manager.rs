use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use walkdir::WalkDir;
use anyhow::{Result, Context};
use uuid::Uuid;
use serde::{Deserialize, Serialize};
use crate::models::{Game, ConfigFile};
use crate::encoding_utils::{self, FileEncoding, EncodedFile, FileEncodingCache};

const CONFIG_FILE_NAME: &str = "games.json";

lazy_static::lazy_static! {
    static ref ENCODING_CACHE: Mutex<FileEncodingCache> = Mutex::new(FileEncodingCache::new());
}

fn get_data_dir() -> Result<PathBuf> {
    let mut path = dirs::data_local_dir()
        .context("Failed to get data directory")?;
    path.push("game-config-sync");
    fs::create_dir_all(&path)?;
    Ok(path)
}

fn get_games_file_path() -> Result<PathBuf> {
    let mut path = get_data_dir()?;
    path.push(CONFIG_FILE_NAME);
    Ok(path)
}

pub fn get_data_dir_path() -> Result<String> {
    let path = get_data_dir()?;
    Ok(path.to_string_lossy().to_string())
}

pub fn load_games() -> Result<Vec<Game>> {
    let path = get_games_file_path()?;
    if !path.exists() {
        return Ok(Vec::new());
    }
    let content = fs::read_to_string(&path)
        .with_context(|| format!("Failed to read games file: {:?}", path))?;
    let games: Vec<Game> = serde_json::from_str(&content)
        .context("Failed to parse games JSON")?;
    Ok(games)
}

pub fn save_games(games: &[Game]) -> Result<()> {
    let path = get_games_file_path()?;
    let content = serde_json::to_string_pretty(games)
        .context("Failed to serialize games")?;
    fs::write(&path, content)
        .with_context(|| format!("Failed to write games file: {:?}", path))?;
    Ok(())
}

pub fn add_game(name: &str, install_path: &str, executable_path: Option<&str>, config_files: Vec<ConfigFile>) -> Result<Game> {
    let mut games = load_games()?;
    let game = Game {
        id: Uuid::new_v4().to_string(),
        name: name.to_string(),
        install_path: install_path.to_string(),
        executable_path: executable_path.map(|s| s.to_string()),
        config_files,
        last_synced: None,
    };
    games.push(game.clone());
    save_games(&games)?;
    Ok(game)
}

pub fn remove_game(game_id: &str) -> Result<()> {
    let mut games = load_games()?;
    games.retain(|g| g.id != game_id);
    save_games(&games)?;
    Ok(())
}

pub fn update_game(game: Game) -> Result<Game> {
    let mut games = load_games()?;
    if let Some(pos) = games.iter().position(|g| g.id == game.id) {
        games[pos] = game.clone();
        save_games(&games)?;
        Ok(game)
    } else {
        Err(anyhow::anyhow!("Game not found: {}", game.id))
    }
}

pub fn get_game(game_id: &str) -> Result<Game> {
    let games = load_games()?;
    games.into_iter()
        .find(|g| g.id == game_id)
        .ok_or_else(|| anyhow::anyhow!("Game not found: {}", game_id))
}

pub fn scan_game_files(install_path: &str) -> Result<Vec<ConfigFile>> {
    let path = Path::new(install_path);
    if !path.exists() {
        return Err(anyhow::anyhow!("Path does not exist: {}", install_path));
    }
    
    let mut config_files = Vec::new();
    let config_extensions = ["ini", "cfg", "conf", "json", "xml", "yaml", "yml", "toml"];
    let save_extensions = ["sav", "save", "dat", "bin"];
    
    for entry in WalkDir::new(path)
        .max_depth(5)
        .into_iter()
        .filter_map(|e| e.ok())
    {
        if entry.file_type().is_file() {
            let file_name = entry.file_name().to_string_lossy().to_string();
            let file_path = entry.path();
            let relative_path = file_path.strip_prefix(path)
                .unwrap_or(file_path)
                .to_string_lossy()
                .to_string();
            
            let ext = file_name.split('.')
                .last()
                .unwrap_or("")
                .to_lowercase();
            
            let file_type = if config_extensions.contains(&ext.as_str()) {
                "config".to_string()
            } else if save_extensions.contains(&ext.as_str()) {
                "save".to_string()
            } else if file_name.to_lowercase().contains("config") 
                || file_name.to_lowercase().contains("settings")
                || file_name.to_lowercase().contains("save")
            {
                "other".to_string()
            } else {
                continue;
            };
            
            let metadata = entry.metadata().ok();
            let size = metadata.as_ref().map(|m| m.len());
            let modified_at = metadata.as_ref()
                .and_then(|m| m.modified().ok())
                .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                .map(|d| d.as_secs() as i64);
            
            config_files.push(ConfigFile {
                path: relative_path,
                name: file_name,
                file_type,
                size,
                modified_at,
            });
        }
    }
    
    config_files.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(config_files)
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ReadFileResult {
    pub content: String,
    pub encoding: String,
}

pub fn read_file(game_id: &str, file_path: &str) -> Result<String> {
    let game = get_game(game_id)?;
    let full_path = Path::new(&game.install_path).join(file_path);
    
    let encoded = encoding_utils::read_file_with_encoding(&full_path)?;
    
    {
        let mut cache = ENCODING_CACHE.lock().unwrap();
        cache.set(file_path.to_string(), encoded.encoding.clone());
    }
    
    let result = ReadFileResult {
        content: encoded.content,
        encoding: encoded.encoding.to_label().to_string(),
    };
    
    Ok(serde_json::to_string(&result).unwrap())
}

pub fn read_file_raw(game_id: &str, file_path: &str) -> Result<EncodedFile> {
    let game = get_game(game_id)?;
    let full_path = Path::new(&game.install_path).join(file_path);
    encoding_utils::read_file_with_encoding(&full_path)
}

pub fn write_file(game_id: &str, file_path: &str, content: &str) -> Result<()> {
    let game = get_game(game_id)?;
    let full_path = Path::new(&game.install_path).join(file_path);
    
    let encoding = {
        let cache = ENCODING_CACHE.lock().unwrap();
        cache.get(file_path).cloned()
    };
    
    let target_encoding = match encoding {
        Some(enc) => enc,
        None => {
            if full_path.exists() {
                let encoded = encoding_utils::read_file_with_encoding(&full_path)?;
                encoded.encoding
            } else {
                FileEncoding::Utf8
            }
        }
    };

    encoding_utils::write_file_with_encoding(&full_path, content, &target_encoding)?;
    
    {
        let mut cache = ENCODING_CACHE.lock().unwrap();
        cache.set(file_path.to_string(), target_encoding);
    }
    
    Ok(())
}

pub fn get_file_encoding(game_id: &str, file_path: &str) -> Result<String> {
    if let Some(cached) = ENCODING_CACHE.lock().unwrap().get(file_path) {
        return Ok(cached.to_label().to_string());
    }
    
    let game = get_game(game_id)?;
    let full_path = Path::new(&game.install_path).join(file_path);
    let encoded = encoding_utils::read_file_with_encoding(&full_path)?;
    
    Ok(encoded.encoding.to_label().to_string())
}
