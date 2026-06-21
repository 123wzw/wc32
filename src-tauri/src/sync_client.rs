use std::fs;
use anyhow::{Result, Context, anyhow};
use reqwest::Client;
use crate::models::{LoginRequest, RegisterRequest, LoginResponse, ApiResponse};
use crate::config_archive::{
    create_config_archive, apply_config_archive,
    create_config_archive_bytes,
    check_conflicts_before_upload, check_conflicts_before_download,
    ConflictCheckResult,
};
use crate::game_manager::get_game;
use crate::version_history;

pub async fn login(server_url: &str, username: &str, password: &str) -> Result<(String, String)> {
    let client = Client::new();
    let url = format!("{}/api/auth/login", server_url.trim_end_matches('/'));
    
    let req = LoginRequest {
        username: username.to_string(),
        password: password.to_string(),
    };
    
    let resp = client.post(&url)
        .json(&req)
        .send()
        .await
        .context("Failed to send login request")?;
    
    if !resp.status().is_success() {
        let status = resp.status();
        let msg = resp.text().await.unwrap_or_default();
        return Err(anyhow!("Login failed ({}): {}", status, msg));
    }
    
    let result: ApiResponse<LoginResponse> = resp.json()
        .await
        .context("Failed to parse login response")?;
    
    if !result.success {
        return Err(anyhow!("Login failed: {}", result.message.unwrap_or_default()));
    }
    
    let data = result.data.ok_or_else(|| anyhow!("Login response missing data"))?;
    Ok((data.username, data.token))
}

pub async fn register(server_url: &str, username: &str, password: &str) -> Result<()> {
    let client = Client::new();
    let url = format!("{}/api/auth/register", server_url.trim_end_matches('/'));
    
    let req = RegisterRequest {
        username: username.to_string(),
        password: password.to_string(),
    };
    
    let resp = client.post(&url)
        .json(&req)
        .send()
        .await
        .context("Failed to send register request")?;
    
    if !resp.status().is_success() {
        let status = resp.status();
        let msg = resp.text().await.unwrap_or_default();
        return Err(anyhow!("Register failed ({}): {}", status, msg));
    }
    
    let result: ApiResponse<serde_json::Value> = resp.json()
        .await
        .context("Failed to parse register response")?;
    
    if !result.success {
        return Err(anyhow!("Register failed: {}", result.message.unwrap_or_default()));
    }
    
    Ok(())
}

pub async fn upload_game_config(
    server_url: &str,
    token: &str,
    game_id: &str,
    encryption_key: &str,
) -> Result<()> {
    let game = get_game(game_id)?;
    let game_name = game.name.clone();
    let encrypted_data = create_config_archive(game_id, encryption_key)?;

    let (archive_bytes, file_count, total_size) = create_config_archive_bytes(game_id, encryption_key)?;

    let client = Client::new();
    let url = format!("{}/api/configs/{}", server_url.trim_end_matches('/'), game_id);
    
    let form = reqwest::multipart::Form::new()
        .text("game_id", game_id.to_string())
        .text("data", encrypted_data);
    
    let resp = client.put(&url)
        .bearer_auth(token)
        .multipart(form)
        .send()
        .await
        .context("Failed to send upload request")?;
    
    if !resp.status().is_success() {
        let status = resp.status();
        let msg = resp.text().await.unwrap_or_default();
        return Err(anyhow!("Upload failed ({}): {}", status, msg));
    }
    
    let result: ApiResponse<serde_json::Value> = resp.json()
        .await
        .context("Failed to parse upload response")?;
    
    if !result.success {
        return Err(anyhow!("Upload failed: {}", result.message.unwrap_or_default()));
    }

    let _ = version_history::save_version_snapshot(
        game_id,
        &game_name,
        "upload",
        &archive_bytes,
        file_count,
        total_size,
    );
    
    Ok(())
}

pub async fn download_game_config(
    server_url: &str,
    token: &str,
    game_id: &str,
    encryption_key: &str,
) -> Result<()> {
    let game = get_game(game_id)?;
    let game_name = game.name.clone();

    let client = Client::new();
    let url = format!("{}/api/configs/{}", server_url.trim_end_matches('/'), game_id);
    
    let resp = client.get(&url)
        .bearer_auth(token)
        .send()
        .await
        .context("Failed to send download request")?;
    
    if !resp.status().is_success() {
        let status = resp.status();
        let msg = resp.text().await.unwrap_or_default();
        return Err(anyhow!("Download failed ({}): {}", status, msg));
    }
    
    let result: ApiResponse<String> = resp.json()
        .await
        .context("Failed to parse download response")?;
    
    if !result.success {
        return Err(anyhow!("Download failed: {}", result.message.unwrap_or_default()));
    }
    
    let encrypted_data = result.data.ok_or_else(|| anyhow!("Download response missing data"))?;
    
    apply_config_archive(game_id, &encrypted_data, encryption_key)?;

    let (archive_bytes, file_count, total_size) = create_config_archive_bytes(game_id, encryption_key)?;
    let _ = version_history::save_version_snapshot(
        game_id,
        &game_name,
        "download",
        &archive_bytes,
        file_count,
        total_size,
    );
    
    Ok(())
}

pub async fn list_remote_configs(server_url: &str, token: &str) -> Result<Vec<String>> {
    let client = Client::new();
    let url = format!("{}/api/configs", server_url.trim_end_matches('/'));
    
    let resp = client.get(&url)
        .bearer_auth(token)
        .send()
        .await
        .context("Failed to send list request")?;
    
    if !resp.status().is_success() {
        let status = resp.status();
        let msg = resp.text().await.unwrap_or_default();
        return Err(anyhow!("List configs failed ({}): {}", status, msg));
    }
    
    let result: ApiResponse<Vec<String>> = resp.json()
        .await
        .context("Failed to parse list response")?;
    
    Ok(result.data.unwrap_or_default())
}

pub async fn get_remote_config(
    server_url: &str,
    token: &str,
    game_id: &str,
) -> Result<Option<String>> {
    let client = Client::new();
    let url = format!("{}/api/configs/{}", server_url.trim_end_matches('/'), game_id);
    
    let resp = client.get(&url)
        .bearer_auth(token)
        .send()
        .await
        .context("Failed to send get remote config request")?;
    
    if resp.status() == reqwest::StatusCode::NOT_FOUND {
        return Ok(None);
    }
    
    if !resp.status().is_success() {
        let status = resp.status();
        let msg = resp.text().await.unwrap_or_default();
        return Err(anyhow!("Get remote config failed ({}): {}", status, msg));
    }
    
    let result: ApiResponse<String> = resp.json()
        .await
        .context("Failed to parse get remote config response")?;
    
    if !result.success {
        return Err(anyhow!("Get remote config failed: {}", result.message.unwrap_or_default()));
    }
    
    Ok(result.data)
}

pub async fn check_upload_conflicts(
    server_url: &str,
    token: &str,
    game_id: &str,
    encryption_key: &str,
) -> Result<String> {
    let remote_data = get_remote_config(server_url, token, game_id).await?;
    
    let result: ConflictCheckResult = check_conflicts_before_upload(
        game_id,
        remote_data.as_deref(),
        encryption_key,
    )?;
    
    Ok(serde_json::to_string(&result).unwrap())
}

pub async fn check_download_conflicts(
    server_url: &str,
    token: &str,
    game_id: &str,
    encryption_key: &str,
) -> Result<String> {
    let remote_data = get_remote_config(server_url, token, game_id).await?;
    
    let result = match remote_data {
        Some(data) => check_conflicts_before_download(game_id, &data, encryption_key)?,
        None => ConflictCheckResult {
            has_conflicts: false,
            conflicts: Vec::new(),
            safe_files: Vec::new(),
        },
    };
    
    Ok(serde_json::to_string(&result).unwrap())
}

pub async fn force_upload_game_config(
    server_url: &str,
    token: &str,
    game_id: &str,
    encryption_key: &str,
) -> Result<()> {
    upload_game_config(server_url, token, game_id, encryption_key).await
}

pub async fn force_download_game_config(
    server_url: &str,
    token: &str,
    game_id: &str,
    encryption_key: &str,
) -> Result<()> {
    download_game_config(server_url, token, game_id, encryption_key).await
}
