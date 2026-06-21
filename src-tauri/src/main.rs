#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod models;
mod crypto;
mod game_manager;
mod config_archive;
mod sync_client;
mod settings;
mod encoding_utils;
mod hash_utils;
mod version_history;
mod game_launcher;

use serde_json::Value;
use tauri::Manager;

#[tauri::command]
fn load_games() -> Result<String, String> {
    game_manager::load_games()
        .map(|games| serde_json::to_string(&games).unwrap())
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn add_game(game: String) -> Result<String, String> {
    let game_data: Value = serde_json::from_str(&game).map_err(|e| e.to_string())?;
    let name = game_data["name"].as_str().ok_or("Missing name")?;
    let install_path = game_data["installPath"].as_str().ok_or("Missing installPath")?;
    let executable_path = game_data["executablePath"].as_str();
    let config_files = game_data["configFiles"]
        .as_array()
        .map(|arr| {
            arr.iter()
                .filter_map(|f| {
                    Some(models::ConfigFile {
                        path: f["path"].as_str()?.to_string(),
                        name: f["name"].as_str()?.to_string(),
                        file_type: f["type"].as_str().unwrap_or("other").to_string(),
                        size: f["size"].as_u64(),
                        modified_at: f["modifiedAt"].as_i64(),
                    })
                })
                .collect()
        })
        .unwrap_or_default();

    game_manager::add_game(name, install_path, executable_path, config_files)
        .map(|g| serde_json::to_string(&g).unwrap())
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn remove_game(game_id: String) -> Result<(), String> {
    game_manager::remove_game(&game_id).map_err(|e| e.to_string())
}

#[tauri::command]
fn update_game(game: String) -> Result<String, String> {
    let game_data: Value = serde_json::from_str(&game).map_err(|e| e.to_string())?;
    let id = game_data["id"].as_str().ok_or("Missing id")?;
    let name = game_data["name"].as_str().ok_or("Missing name")?;
    let install_path = game_data["installPath"].as_str().ok_or("Missing installPath")?;
    let executable_path = game_data["executablePath"].as_str().map(|s| s.to_string());
    let config_files = game_data["configFiles"]
        .as_array()
        .map(|arr| {
            arr.iter()
                .filter_map(|f| {
                    Some(models::ConfigFile {
                        path: f["path"].as_str()?.to_string(),
                        name: f["name"].as_str()?.to_string(),
                        file_type: f["type"].as_str().unwrap_or("other").to_string(),
                        size: f["size"].as_u64(),
                        modified_at: f["modifiedAt"].as_i64(),
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    let last_synced = game_data["lastSynced"].as_i64();

    let game = models::Game {
        id: id.to_string(),
        name: name.to_string(),
        install_path: install_path.to_string(),
        executable_path,
        config_files,
        last_synced,
    };

    game_manager::update_game(game)
        .map(|g| serde_json::to_string(&g).unwrap())
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn scan_game_files(install_path: String) -> Result<String, String> {
    game_manager::scan_game_files(&install_path)
        .map(|files| serde_json::to_string(&files).unwrap())
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn read_file(game_id: String, file_path: String) -> Result<String, String> {
    game_manager::read_file(&game_id, &file_path).map_err(|e| e.to_string())
}

#[tauri::command]
fn write_file(game_id: String, file_path: String, content: String) -> Result<(), String> {
    game_manager::write_file(&game_id, &file_path, &content).map_err(|e| e.to_string())
}

#[tauri::command]
fn get_file_encoding(game_id: String, file_path: String) -> Result<String, String> {
    game_manager::get_file_encoding(&game_id, &file_path).map_err(|e| e.to_string())
}

#[tauri::command]
fn get_data_dir() -> Result<String, String> {
    game_manager::get_data_dir_path().map_err(|e| e.to_string())
}

#[tauri::command]
fn get_settings() -> Result<String, String> {
    settings::load_settings()
        .map(|s| serde_json::to_string(&s).unwrap())
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn save_settings(settings: String) -> Result<(), String> {
    let s: models::Settings = serde_json::from_str(&settings).map_err(|e| e.to_string())?;
    settings::save_settings(&s).map_err(|e| e.to_string())
}

#[tauri::command]
async fn login(username: String, password: String, server_url: String) -> Result<String, String> {
    sync_client::login(&server_url, &username, &password)
        .await
        .map(|(uname, token)| {
            serde_json::json!({
                "username": uname,
                "token": token
            })
            .to_string()
        })
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn register(username: String, password: String, server_url: String) -> Result<(), String> {
    sync_client::register(&server_url, &username, &password)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn upload_game_config(
    game_id: String,
    token: String,
    encryption_key: String,
    server_url: String,
) -> Result<(), String> {
    sync_client::upload_game_config(&server_url, &token, &game_id, &encryption_key)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn download_game_config(
    game_id: String,
    token: String,
    encryption_key: String,
    server_url: String,
) -> Result<(), String> {
    sync_client::download_game_config(&server_url, &token, &game_id, &encryption_key)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn check_upload_conflicts(
    game_id: String,
    token: String,
    encryption_key: String,
    server_url: String,
) -> Result<String, String> {
    sync_client::check_upload_conflicts(&server_url, &token, &game_id, &encryption_key)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn check_download_conflicts(
    game_id: String,
    token: String,
    encryption_key: String,
    server_url: String,
) -> Result<String, String> {
    sync_client::check_download_conflicts(&server_url, &token, &game_id, &encryption_key)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn force_upload_game_config(
    game_id: String,
    token: String,
    encryption_key: String,
    server_url: String,
) -> Result<(), String> {
    sync_client::force_upload_game_config(&server_url, &token, &game_id, &encryption_key)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn force_download_game_config(
    game_id: String,
    token: String,
    encryption_key: String,
    server_url: String,
) -> Result<(), String> {
    sync_client::force_download_game_config(&server_url, &token, &game_id, &encryption_key)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn list_remote_configs(token: String, server_url: String) -> Result<String, String> {
    sync_client::list_remote_configs(&server_url, &token)
        .await
        .map(|ids| serde_json::to_string(&ids).unwrap())
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn launch_game(
    app: tauri::AppHandle,
    game_id: String,
    server_url: Option<String>,
    token: Option<String>,
    encryption_key: Option<String>,
) -> Result<String, String> {
    game_launcher::launch_game(app, game_id, server_url, token, encryption_key)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn list_config_versions(game_id: Option<String>) -> Result<String, String> {
    version_history::list_versions(game_id.as_deref())
        .map(|vs| serde_json::to_string(&vs).unwrap())
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn restore_config_version(
    game_id: String,
    version_id: String,
    encryption_key: String,
) -> Result<(), String> {
    let bytes = version_history::restore_version(&version_id)
        .map_err(|e| e.to_string())?;
    let encrypted_str = String::from_utf8(bytes)
        .map_err(|e| format!("Invalid version archive: {}", e))?;
    config_archive::apply_config_archive(&game_id, &encrypted_str, &encryption_key)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn delete_config_version(version_id: String) -> Result<(), String> {
    version_history::delete_version(&version_id)
        .map_err(|e| e.to_string())
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            load_games,
            add_game,
            remove_game,
            update_game,
            scan_game_files,
            read_file,
            write_file,
            get_file_encoding,
            get_data_dir,
            get_settings,
            save_settings,
            login,
            register,
            upload_game_config,
            download_game_config,
            check_upload_conflicts,
            check_download_conflicts,
            force_upload_game_config,
            force_download_game_config,
            list_remote_configs,
            launch_game,
            list_config_versions,
            restore_config_version,
            delete_config_version,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
