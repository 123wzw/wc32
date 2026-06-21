use sha2::{Sha256, Digest};
use std::fs;
use std::path::Path;
use anyhow::{Result, Context};

pub fn compute_hash(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    let result = hasher.finalize();
    format!("{:x}", result)
}

pub fn compute_file_hash(path: &Path) -> Result<String> {
    let bytes = fs::read(path)
        .with_context(|| format!("Failed to read file for hashing: {:?}", path))?;
    Ok(compute_hash(&bytes))
}

pub fn compute_string_hash(s: &str) -> String {
    compute_hash(s.as_bytes())
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileHashEntry {
    pub path: String,
    pub hash: String,
    pub size: u64,
    pub modified_at: Option<i64>,
}

pub fn hash_files(paths: &[&Path]) -> Result<Vec<FileHashEntry>> {
    let mut entries = Vec::new();
    for path in paths {
        if path.exists() {
            let metadata = fs::metadata(path).ok();
            let size = metadata.as_ref().map(|m| m.len()).unwrap_or(0);
            let modified_at = metadata.as_ref()
                .and_then(|m| m.modified().ok())
                .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                .map(|d| d.as_secs() as i64);

            entries.push(FileHashEntry {
                path: path.to_string_lossy().to_string(),
                hash: compute_file_hash(path)?,
                size,
                modified_at,
            });
        }
    }
    Ok(entries)
}

use serde::{Deserialize, Serialize};
