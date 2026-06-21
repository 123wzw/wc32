use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::sync::Mutex;
use anyhow::{Result, Context, anyhow};
use tauri::{AppHandle, Manager};
use crate::game_manager;
use crate::models::{LaunchGameResult, LaunchSyncResult};
use crate::sync_client;
use crate::config_archive;
use crate::version_history;

lazy_static::lazy_static! {
    static ref RUNNING_GAMES: Mutex<Vec<String>> = Mutex::new(Vec::new());
}

#[cfg(target_os = "windows")]
fn spawn_process(executable_path: &str, working_dir: &str) -> Result<std::process::Child> {
    Command::new(executable_path)
        .current_dir(working_dir)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .context("Failed to start game process")
}

#[cfg(target_os = "macos")]
fn spawn_process(executable_path: &str, _working_dir: &str) -> Result<std::process::Child> {
    let ext = Path::new(executable_path).extension().and_then(|s| s.to_str());
    if ext == Some("app") || !executable_path.ends_with(".app") && Path::new(executable_path).is_dir() {
        Command::new("open")
            .arg(executable_path)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .context("Failed to start game via `open`")
    } else {
        Command::new(executable_path)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .context("Failed to start game process")
    }
}

#[cfg(not(any(target_os = "windows", target_os = "macos")))]
fn spawn_process(executable_path: &str, working_dir: &str) -> Result<std::process::Child> {
    Command::new(executable_path)
        .current_dir(working_dir)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .context("Failed to start game process")
}

pub async fn launch_game(
    app: AppHandle,
    game_id: String,
    server_url: Option<String>,
    token: Option<String>,
    encryption_key: Option<String>,
) -> Result<String> {
    let game = game_manager::get_game(&game_id)
        .map_err(|e| anyhow!("Game not found: {}", e))?;

    let executable_path = game.executable_path.clone()
        .ok_or_else(|| anyhow!("未配置游戏启动路径，请先在游戏详情中设置可执行文件路径"))?;

    if !Path::new(&executable_path).exists() {
        return Err(anyhow!("游戏启动文件不存在: {}", executable_path));
    }

    let working_dir = game.install_path.clone();

    {
        let running = RUNNING_GAMES.lock().unwrap();
        if running.contains(&game_id) {
            return Err(anyhow!("游戏已经在运行中了"));
        }
    }

    let pre_sync = if let (Some(srv), Some(tok), Some(key)) = (&server_url, &token, &encryption_key) {
        match sync_client::download_game_config(srv, tok, &game_id, key).await {
            Ok(_) => {
                let _ = config_archive::update_last_synced_now(&game_id);
                Some(LaunchSyncResult {
                    success: true,
                    message: "已自动拉取云端最新配置".to_string(),
                    files_restored: game.config_files.len(),
                })
            }
            Err(e) => {
                Some(LaunchSyncResult {
                    success: false,
                    message: format!("自动拉取失败: {}", e),
                    files_restored: 0,
                })
            }
        }
    } else {
        None
    };

    let child = spawn_process(&executable_path, &working_dir)?;
    let pid = child.id();

    {
        let mut running = RUNNING_GAMES.lock().unwrap();
        running.push(game_id.clone());
    }

    let _ = app.emit_all("game-launched", serde_json::json!({
        "gameId": game_id,
        "gameName": game.name,
        "pid": pid,
    }));

    let game_id_clone = game_id.clone();
    let game_name_clone = game.name.clone();
    let srv_clone = server_url.clone();
    let tok_clone = token.clone();
    let key_clone = encryption_key.clone();
    let app_clone = app.clone();

    tokio::task::spawn_blocking(move || {
        let mut child_local = child;
        let wait_result = child_local.wait();

        {
            let mut running = RUNNING_GAMES.lock().unwrap();
            if let Some(pos) = running.iter().position(|x| x == &game_id_clone) {
                running.remove(pos);
            }
        }

        let exit_code = wait_result.map(|s| s.code()).unwrap_or(None);

        let _ = app_clone.emit_all("game-exited", serde_json::json!({
            "gameId": game_id_clone,
            "gameName": game_name_clone,
            "exitCode": exit_code,
        }));

        if let (Some(srv), Some(tok), Some(key)) = (&srv_clone, &tok_clone, &key_clone) {
            let rt_guard;
            let handle = match tokio::runtime::Handle::try_current() {
                Ok(h) => h,
                Err(_) => {
                    match tokio::runtime::Runtime::new() {
                        Ok(r) => {
                            rt_guard = Some(r);
                            rt_guard.as_ref().unwrap().handle().clone()
                        }
                        Err(_) => {
                            let _ = app_clone.emit_all("auto-sync-finished", serde_json::json!({
                                "gameId": game_id_clone,
                                "success": false,
                                "action": "auto_upload",
                                "message": "无法创建异步运行时，自动上传已跳过",
                            }));
                            return;
                        }
                    }
                }
            };

            let game_id_for_upload = game_id_clone.clone();
            let srv = srv.clone();
            let tok = tok.clone();
            let key = key.clone();
            let app_for_emit = app_clone.clone();

            let _ = handle.block_on(async move {
                match sync_client::upload_game_config(&srv, &tok, &game_id_for_upload, &key).await {
                    Ok(_) => {
                        let _ = config_archive::update_last_synced_now(&game_id_for_upload);
                        let _ = app_for_emit.emit_all("auto-sync-finished", serde_json::json!({
                            "gameId": game_id_for_upload,
                            "success": true,
                            "action": "auto_upload",
                            "message": "游戏退出后已自动上传最新配置到云端",
                        }));
                    }
                    Err(e) => {
                        let _ = app_for_emit.emit_all("auto-sync-finished", serde_json::json!({
                            "gameId": game_id_for_upload,
                            "success": false,
                            "action": "auto_upload",
                            "message": format!("自动上传失败: {}", e),
                        }));
                    }
                }
            });
        }
    });

    let result = LaunchGameResult {
        success: true,
        message: format!("游戏已启动 (PID: {})", pid),
        pre_sync,
    };

    Ok(serde_json::to_string(&result).unwrap())
}

pub fn list_running_games() -> Vec<String> {
    RUNNING_GAMES.lock().unwrap().clone()
}

pub fn save_version_on_sync(
    game_id: &str,
    game_name: &str,
    action: &str,
    key: &str,
) -> Result<String> {
    let (archive_bytes, file_count, total_size) = config_archive::create_config_archive_bytes(game_id, key)
        .context("Failed to create version snapshot archive")?;
    version_history::save_version_snapshot(game_id, game_name, action, &archive_bytes, file_count, total_size)
}
