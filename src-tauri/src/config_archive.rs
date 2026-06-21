use std::fs;
use std::path::{Path, PathBuf};
use anyhow::{Result, Context, anyhow};
use serde::{Deserialize, Serialize};
use crate::models::Game;
use crate::crypto::{encrypt_data, decrypt_data, derive_key};
use crate::game_manager::{get_game, update_game, read_file_raw};
use crate::encoding_utils::{self, FileEncoding};
use crate::hash_utils;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameConfigArchive {
    pub game_name: String,
    pub files: Vec<ArchivedFile>,
    pub timestamp: i64,
    pub base_hashes: Option<Vec<FileHashRecord>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArchivedFile {
    pub path: String,
    pub content: String,
    pub encoding: String,
    pub hash: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileHashRecord {
    pub path: String,
    pub hash: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConflictInfo {
    pub path: String,
    pub local_hash: String,
    pub remote_hash: String,
    pub base_hash: Option<String>,
    pub conflict_type: ConflictType,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ConflictType {
    LocalModified,
    RemoteModified,
    BothModified,
    NoConflict,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ConflictCheckResult {
    pub has_conflicts: bool,
    pub conflicts: Vec<ConflictInfo>,
    pub safe_files: Vec<String>,
}

fn read_game_files_with_metadata(game: &Game) -> Result<Vec<ArchivedFile>> {
    let mut files = Vec::new();
    let install_path = Path::new(&game.install_path);
    
    for config_file in &game.config_files {
        let full_path = install_path.join(&config_file.path);
        if full_path.exists() {
            match read_file_raw(&game.id, &config_file.path) {
                Ok(encoded) => {
                    let hash = hash_utils::compute_hash(&encoded.original_bytes);
                    files.push(ArchivedFile {
                        path: config_file.path.clone(),
                        content: encoded.content,
                        encoding: encoded.encoding.to_label().to_string(),
                        hash,
                    });
                }
                Err(e) => {
                    eprintln!("Warning: Failed to read {:?}: {}", full_path, e);
                }
            }
        }
    }
    
    Ok(files)
}

fn write_game_files_with_encoding(game: &Game, files: &[ArchivedFile]) -> Result<()> {
    let install_path = Path::new(&game.install_path);
    
    for file in files {
        let full_path = install_path.join(&file.path);
        let encoding = parse_encoding_label(&file.encoding);
        encoding_utils::write_file_with_encoding(&full_path, &file.content, &encoding)?;
    }
    
    Ok(())
}

fn parse_encoding_label(label: &str) -> FileEncoding {
    match label {
        "UTF-8" => FileEncoding::Utf8,
        "UTF-8-BOM" => FileEncoding::Utf8Bom,
        "GBK" => FileEncoding::Gbk,
        "GB18030" => FileEncoding::Gb18030,
        _ => FileEncoding::Utf8,
    }
}

fn compute_local_file_hashes(game: &Game) -> Result<Vec<FileHashRecord>> {
    let install_path = Path::new(&game.install_path);
    let mut records = Vec::new();
    
    for config_file in &game.config_files {
        let full_path = install_path.join(&config_file.path);
        if full_path.exists() {
            if let Ok(hash) = hash_utils::compute_file_hash(&full_path) {
                records.push(FileHashRecord {
                    path: config_file.path.clone(),
                    hash,
                });
            }
        }
    }
    
    Ok(records)
}

pub fn create_config_archive(game_id: &str, encryption_key: &str) -> Result<String> {
    let game = get_game(game_id)?;
    let files = read_game_files_with_metadata(&game)?;
    let base_hashes = compute_local_file_hashes(&game)?;
    
    let archive = GameConfigArchive {
        game_name: game.name.clone(),
        files,
        timestamp: chrono::Utc::now().timestamp(),
        base_hashes: Some(base_hashes),
    };
    
    let json = serde_json::to_string(&archive)
        .context("Failed to serialize archive")?;
    
    let key = derive_key(encryption_key);
    let encrypted = encrypt_data(json.as_bytes(), &key)?;
    
    Ok(encrypted)
}

pub fn parse_archive(encrypted_data: &str, encryption_key: &str) -> Result<GameConfigArchive> {
    let key = derive_key(encryption_key);
    let decrypted = decrypt_data(encrypted_data, &key)?;
    
    let archive: GameConfigArchive = serde_json::from_slice(&decrypted)
        .context("Failed to deserialize archive - wrong key or corrupted data")?;
    
    Ok(archive)
}

pub fn apply_config_archive(game_id: &str, encrypted_data: &str, encryption_key: &str) -> Result<()> {
    let archive = parse_archive(encrypted_data, encryption_key)?;
    
    let game = get_game(game_id)?;
    write_game_files_with_encoding(&game, &archive.files)?;
    
    let mut updated_game = game;
    updated_game.last_synced = Some(chrono::Utc::now().timestamp());
    update_game(updated_game)?;
    
    Ok(())
}

pub fn check_conflicts_before_upload(
    game_id: &str,
    remote_encrypted: Option<&str>,
    encryption_key: &str,
) -> Result<ConflictCheckResult> {
    let game = get_game(game_id)?;
    let local_hashes = compute_local_file_hashes(&game)?;
    
    let remote_hashes: Vec<FileHashRecord> = match remote_encrypted {
        Some(enc) => {
            let archive = parse_archive(enc, encryption_key)?;
            archive.files.iter()
                .map(|f| FileHashRecord {
                    path: f.path.clone(),
                    hash: f.hash.clone(),
                })
                .collect()
        }
        None => Vec::new(),
    };
    
    let base_hashes: Vec<FileHashRecord> = match remote_encrypted {
        Some(enc) => {
            let archive = parse_archive(enc, encryption_key)?;
            archive.base_hashes.unwrap_or_default()
        }
        None => Vec::new(),
    };
    
    let mut conflicts = Vec::new();
    let mut safe_files = Vec::new();
    
    for local in &local_hashes {
        let remote = remote_hashes.iter().find(|r| r.path == local.path);
        let base = base_hashes.iter().find(|b| b.path == local.path);
        
        let local_changed = match base {
            Some(b) => local.hash != b.hash,
            None => true,
        };
        
        let remote_changed = match (remote, base) {
            (Some(r), Some(b)) => r.hash != b.hash,
            (Some(_), None) => true,
            (None, _) => false,
        };
        
        let conflict_type = match (local_changed, remote_changed) {
            (true, true) => ConflictType::BothModified,
            (true, false) => ConflictType::LocalModified,
            (false, true) => ConflictType::RemoteModified,
            (false, false) => ConflictType::NoConflict,
        };
        
        if conflict_type != ConflictType::NoConflict && conflict_type != ConflictType::LocalModified {
            conflicts.push(ConflictInfo {
                path: local.path.clone(),
                local_hash: local.hash.clone(),
                remote_hash: remote.map(|r| r.hash.clone()).unwrap_or_default(),
                base_hash: base.map(|b| b.hash.clone()),
                conflict_type,
            });
        } else {
            safe_files.push(local.path.clone());
        }
    }
    
    for remote in &remote_hashes {
        if !local_hashes.iter().any(|l| l.path == remote.path) {
            let base = base_hashes.iter().find(|b| b.path == remote.path);
            let remote_changed = base.map(|b| remote.hash != b.hash).unwrap_or(true);
            
            if remote_changed {
                conflicts.push(ConflictInfo {
                    path: remote.path.clone(),
                    local_hash: String::new(),
                    remote_hash: remote.hash.clone(),
                    base_hash: base.map(|b| b.hash.clone()),
                    conflict_type: ConflictType::RemoteModified,
                });
            }
        }
    }
    
    Ok(ConflictCheckResult {
        has_conflicts: !conflicts.is_empty(),
        conflicts,
        safe_files,
    })
}

pub fn check_conflicts_before_download(
    game_id: &str,
    remote_encrypted: &str,
    encryption_key: &str,
) -> Result<ConflictCheckResult> {
    let game = get_game(game_id)?;
    let local_hashes = compute_local_file_hashes(&game)?;
    
    let archive = parse_archive(remote_encrypted, encryption_key)?;
    let remote_hashes: Vec<FileHashRecord> = archive.files.iter()
        .map(|f| FileHashRecord {
            path: f.path.clone(),
            hash: f.hash.clone(),
        })
        .collect();
    
    let base_hashes: Vec<FileHashRecord> = archive.base_hashes.unwrap_or_default();
    
    let mut conflicts = Vec::new();
    let mut safe_files = Vec::new();
    
    for remote in &remote_hashes {
        let local = local_hashes.iter().find(|l| l.path == remote.path);
        let base = base_hashes.iter().find(|b| b.path == remote.path);
        
        let local_changed = match (local, base) {
            (Some(l), Some(b)) => l.hash != b.hash,
            (Some(_), None) => true,
            (None, _) => false,
        };
        
        let remote_changed = match base {
            Some(b) => remote.hash != b.hash,
            None => true,
        };
        
        let conflict_type = match (local_changed, remote_changed) {
            (true, true) => ConflictType::BothModified,
            (true, false) => ConflictType::LocalModified,
            (false, true) => ConflictType::RemoteModified,
            (false, false) => ConflictType::NoConflict,
        };
        
        if conflict_type != ConflictType::NoConflict && conflict_type != ConflictType::RemoteModified {
            conflicts.push(ConflictInfo {
                path: remote.path.clone(),
                local_hash: local.map(|l| l.hash.clone()).unwrap_or_default(),
                remote_hash: remote.hash.clone(),
                base_hash: base.map(|b| b.hash.clone()),
                conflict_type,
            });
        } else {
            safe_files.push(remote.path.clone());
        }
    }
    
    for local in &local_hashes {
        if !remote_hashes.iter().any(|r| r.path == local.path) {
            let base = base_hashes.iter().find(|b| b.path == local.path);
            let local_changed = base.map(|b| local.hash != b.hash).unwrap_or(true);
            
            if local_changed {
                conflicts.push(ConflictInfo {
                    path: local.path.clone(),
                    local_hash: local.hash.clone(),
                    remote_hash: String::new(),
                    base_hash: base.map(|b| b.hash.clone()),
                    conflict_type: ConflictType::LocalModified,
                });
            }
        }
    }
    
    Ok(ConflictCheckResult {
        has_conflicts: !conflicts.is_empty(),
        conflicts,
        safe_files,
    })
}

pub fn get_archive_temp_path(game_id: &str) -> Result<PathBuf> {
    let mut path = dirs::data_local_dir()
        .context("Failed to get temp directory")?;
    path.push("game-config-sync");
    path.push("temp");
    fs::create_dir_all(&path)?;
    path.push(format!("{}.enc", game_id));
    Ok(path)
}

pub fn create_config_archive_bytes(game_id: &str, encryption_key: &str) -> Result<(Vec<u8>, usize, u64)> {
    let game = get_game(game_id)?;
    let files = read_game_files_with_metadata(&game)?;
    let base_hashes = compute_local_file_hashes(&game)?;

    let file_count = files.len();
    let total_size: u64 = files.iter()
        .map(|f| f.content.len() as u64)
        .sum();

    let archive = GameConfigArchive {
        game_name: game.name.clone(),
        files,
        timestamp: chrono::Utc::now().timestamp(),
        base_hashes: Some(base_hashes),
    };

    let json = serde_json::to_string(&archive)
        .context("Failed to serialize archive")?;

    let key = derive_key(encryption_key);
    let encrypted = encrypt_data(json.as_bytes(), &key)?;

    Ok((encrypted.into_bytes(), file_count, total_size))
}

pub fn update_last_synced_now(game_id: &str) -> Result<()> {
    let mut game = get_game(game_id)?;
    game.last_synced = Some(chrono::Utc::now().timestamp());
    update_game(game)?;
    Ok(())
}
