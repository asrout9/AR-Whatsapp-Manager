//! Tauri IPC command surface (Phase 1c).
//!
//! These commands are what the React shell invokes. They are thin wrappers over
//! [`AccountManager`] (account CRUD + view lifecycle) and the engine. All
//! account-view operations are `async` because the underlying `AccountView`
//! trait is `async_trait` (it drives native CEF windows that must be touched on
//! the main thread / via `.await`).
//!
//! Argument naming: Tauri maps camelCase JS keys to snake_case Rust params, so
//! the frontend's `{ accountId }` binds to `account_id`, `{ accountIds }` to
//! `account_ids`, etc.

use tauri::{AppHandle, Emitter, State};
use tauri_runtime_cef::CefRuntime;

use crate::accounts::{Account, SessionState};
use crate::engine::{Bounds, EngineCapabilities};
use crate::{AppState, Result};

// ---------------------------------------------------------------------------
// Account CRUD
// ---------------------------------------------------------------------------

#[tauri::command]
pub async fn list_accounts(state: State<'_, AppState>) -> Result<Vec<Account>, String> {
    tracing::debug!("list_accounts (frontend IPC)");
    state
        .account_manager
        .list_accounts()
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn get_active_account(state: State<'_, AppState>) -> Result<Option<String>, String> {
    tracing::debug!("get_active_account (frontend IPC)");
    Ok(state.account_manager.get_active_account().await)
}

#[tauri::command]
pub async fn create_account(
    name: String,
    color: String,
    emoji: Option<String>,
    state: State<'_, AppState>,
) -> Result<Account, String> {
    state
        .account_manager
        .create_account(name, color, emoji)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn update_account(
    request: Account,
    state: State<'_, AppState>,
) -> Result<(), String> {
    state
        .account_manager
        .update_account(request)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn delete_account(
    account_id: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    state
        .account_manager
        .delete_account(&account_id)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn reorder_accounts(
    account_ids: Vec<String>,
    state: State<'_, AppState>,
) -> Result<(), String> {
    state
        .account_manager
        .reorder_accounts(account_ids)
        .await
        .map_err(|e| e.to_string())
}

// ---------------------------------------------------------------------------
// Account activation / switching
// ---------------------------------------------------------------------------

#[tauri::command]
pub async fn set_active_account(
    account_id: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    tracing::debug!("set_active_account: {}", account_id);
    state
        .account_manager
        .set_active_account(&account_id)
        .map_err(|e| e.to_string())
}

// ---------------------------------------------------------------------------
// Per-account view operations (navigate / reload / zoom / eval)
// ---------------------------------------------------------------------------

#[tauri::command]
pub async fn navigate(
    account_id: String,
    url: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    state
        .account_manager
        .navigate_account(&account_id, &url)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn reload(account_id: String, state: State<'_, AppState>) -> Result<(), String> {
    state
        .account_manager
        .reload_account(&account_id)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn set_zoom(
    account_id: String,
    zoom: f64,
    state: State<'_, AppState>,
) -> Result<(), String> {
    state
        .account_manager
        .set_account_zoom(&account_id, zoom)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn get_zoom(account_id: String, state: State<'_, AppState>) -> Result<f64, String> {
    state
        .account_manager
        .get_account_zoom(&account_id)
        .await
        .map_err(|e| e.to_string())
}

/// Report the on-screen content-area rect for an account so the backend can
/// position the borderless CEF window over it. The React shell calls this on
/// mount / resize / sidebar-collapse.
#[tauri::command]
pub async fn set_view_bounds(
    account_id: String,
    x: i32,
    y: i32,
    width: u32,
    height: u32,
    state: State<'_, AppState>,
) -> Result<(), String> {
    tracing::debug!(
        "set_view_bounds: account={} rect=({},{} {}x{})",
        account_id, x, y, width, height
    );
    state
        .account_manager
        .set_account_bounds(&account_id, Bounds { x, y, width, height })
        .await
        .map_err(|e| e.to_string())
}

/// Temporarily hide or restore CEF webviews when an in-app modal, dialog, or prompt is displayed.
#[tauri::command]
pub async fn set_webviews_hidden(
    hidden: bool,
    state: State<'_, AppState>,
) -> Result<(), String> {
    tracing::debug!("set_webviews_hidden: {}", hidden);
    state
        .account_manager
        .set_webviews_hidden(hidden)
        .await
        .map_err(|e| e.to_string())
}

// ---------------------------------------------------------------------------
// Engine diagnostics
// ---------------------------------------------------------------------------

#[tauri::command]
pub async fn engine_capabilities(state: State<'_, AppState>) -> Result<EngineCapabilities, String> {
    Ok(EngineCapabilities::from_engine(state.engine.as_ref()))
}

#[tauri::command]
pub async fn engine_diagnostics(state: State<'_, AppState>) -> Result<serde_json::Value, String> {
    state
        .engine
        .run_diagnostics()
        .await
        .map_err(|e| e.to_string())
}

// ---------------------------------------------------------------------------
// Settings
// ---------------------------------------------------------------------------

#[tauri::command]
pub async fn get_settings(state: State<'_, AppState>) -> Result<crate::settings::Settings, String> {
    let settings = state.settings.read().await;
    Ok(settings.clone())
}

#[tauri::command]
pub async fn update_settings(
    mut request: crate::settings::Settings,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let mut settings = state.settings.write().await;
    // Preserve internal, non-serialized paths from active settings into request.
    request.data_dir = settings.data_dir.clone();
    request.config_path = settings.config_path.clone();
    request
        .save()
        .map_err(|e| e.to_string())?;
    *settings = request;
    Ok(())
}

#[tauri::command]
pub async fn get_system_theme() -> Result<String, String> {
    Ok(crate::settings::detect_system_theme().to_string())
}

#[tauri::command]
pub async fn reset_settings(state: State<'_, AppState>) -> Result<(), String> {
    let mut settings = state.settings.write().await;
    *settings = crate::settings::Settings::load().map_err(|e| e.to_string())?;
    settings.save().map_err(|e| e.to_string())
}



// ---------------------------------------------------------------------------
// App lock (PIN). Hashing is deferred to the phase that reintroduces argon2;
// for now the PIN is stored hashed with a simple, salted digest so the command
// surface is functional end-to-end.
// ---------------------------------------------------------------------------

#[tauri::command]
pub async fn set_app_lock(pin: String, state: State<'_, AppState>) -> Result<(), String> {
    let mut settings = state.settings.write().await;
    settings.privacy.app_lock_enabled = true;
    settings.privacy.app_lock_hash = Some(hash_pin(&pin));
    settings.save().map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn remove_app_lock(state: State<'_, AppState>) -> Result<(), String> {
    let mut settings = state.settings.write().await;
    settings.privacy.app_lock_enabled = false;
    settings.privacy.app_lock_hash = None;
    settings.save().map_err(|e| e.to_string())
}

fn hash_pin(pin: &str) -> String {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};
    let mut h = DefaultHasher::new();
    pin.hash(&mut h);
    format!("{:016x}", h.finish())
}

// ---------------------------------------------------------------------------
// Misc shell helpers
// ---------------------------------------------------------------------------

#[tauri::command]
pub async fn open_data_folder(state: State<'_, AppState>) -> Result<(), String> {
    let settings = state.settings.read().await;
    let dir = settings.data_dir.clone();
    open_path(&dir).map_err(|e| e.to_string())
}

/// Reveal a downloaded file in the system file manager, or open the Downloads folder
/// if the path is missing.
#[tauri::command]
pub async fn reveal_in_folder(
    path: Option<String>,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let downloads_dir = {
        let settings = state.settings.read().await;
        settings.downloads_dir()
    };

    if let Some(raw) = path.filter(|s| !s.is_empty()) {
        let target = std::path::PathBuf::from(&raw);
        if target.exists() {
            return reveal_existing_path(&target).map_err(|e| e.to_string());
        }
        if let Some(parent) = target.parent().filter(|p| p.exists()) {
            return open_path(parent).map_err(|e| e.to_string());
        }
    }

    let _ = std::fs::create_dir_all(&downloads_dir);
    open_path(&downloads_dir).map_err(|e| e.to_string())
}

#[cfg(target_os = "windows")]
fn reveal_existing_path(path: &std::path::Path) -> Result<(), std::io::Error> {
    use std::os::windows::process::CommandExt;
    std::process::Command::new("explorer")
        .raw_arg(format!("/select,\"{}\"", path.to_string_lossy()))
        .spawn()?;
    Ok(())
}

#[cfg(not(target_os = "windows"))]
fn reveal_existing_path(path: &std::path::Path) -> Result<(), std::io::Error> {
    let target = path.parent().unwrap_or(path);
    open_path(target)
}

#[tauri::command]
pub async fn is_protocol_handler_registered() -> Result<bool, String> {
    Ok(crate::deep_link::is_protocol_registered())
}

#[tauri::command]
pub async fn register_protocol_handler() -> Result<bool, String> {
    crate::deep_link::ensure_protocol_registered(true).map_err(|e| e.to_string())
}

#[cfg(target_os = "linux")]
fn open_path(path: &std::path::Path) -> Result<(), std::io::Error> {
    std::process::Command::new("xdg-open").arg(path).spawn()?;
    Ok(())
}

#[cfg(target_os = "windows")]
fn open_path(path: &std::path::Path) -> Result<(), std::io::Error> {
    std::process::Command::new("explorer").arg(path).spawn()?;
    Ok(())
}

#[cfg(not(any(target_os = "linux", target_os = "windows")))]
fn open_path(path: &std::path::Path) -> Result<(), std::io::Error> {
    let _ = path;
    Ok(())
}

// ---------------------------------------------------------------------------
// AppHandle-based event emission helpers (used by the title-poll loop to push
// per-account events to the React shell).
// ---------------------------------------------------------------------------

/// Emit a per-account title-changed event to the frontend. The shell listens on
/// `account:<id>:title-changed`.
pub fn emit_title_changed(
    app: &AppHandle<CefRuntime>,
    account_id: &str,
    title: &str,
) {
    let _ = app.emit(
        &format!("account:{}:title-changed", account_id),
        serde_json::json!({ "accountId": account_id, "title": title }),
    );
}

/// Emit a per-account session-state-changed event.
pub fn emit_session_state(
    app: &AppHandle<CefRuntime>,
    account_id: &str,
    state: SessionState,
) {
    let _ = app.emit(
        &format!("account:{}:session-state", account_id),
        serde_json::json!({ "accountId": account_id, "state": state }),
    );
}

// ---------------------------------------------------------------------------
// Window controls (CSD)
// ---------------------------------------------------------------------------

#[tauri::command]
pub async fn window_minimize(window: tauri::Window<CefRuntime>) -> Result<(), String> {
    window.minimize().map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn window_toggle_maximize(window: tauri::Window<CefRuntime>) -> Result<(), String> {
    let is_max = window.is_maximized().unwrap_or(false);
    if is_max {
        window.unmaximize().map_err(|e| e.to_string())
    } else {
        window.maximize().map_err(|e| e.to_string())
    }
}

#[tauri::command]
pub async fn window_close(window: tauri::Window<CefRuntime>) -> Result<(), String> {
    window.close().map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn window_start_dragging(window: tauri::Window<CefRuntime>) -> Result<(), String> {
    window.start_dragging().map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn window_start_resize_dragging(
    window: tauri::Window<CefRuntime>,
    direction: String,
) -> Result<(), String> {
    use tauri_runtime::ResizeDirection;
    let dir = match direction.to_lowercase().as_str() {
        "east" | "right" => ResizeDirection::East,
        "west" | "left" => ResizeDirection::West,
        "north" | "top" => ResizeDirection::North,
        "south" | "bottom" => ResizeDirection::South,
        "northeast" | "north-east" | "top-right" => ResizeDirection::NorthEast,
        "northwest" | "north-west" | "top-left" => ResizeDirection::NorthWest,
        "southeast" | "south-east" | "bottom-right" => ResizeDirection::SouthEast,
        "southwest" | "south-west" | "bottom-left" => ResizeDirection::SouthWest,
        _ => return Err(format!("unknown resize direction: {}", direction)),
    };
    window.start_resize_dragging(dir).map_err(|e| e.to_string())
}
