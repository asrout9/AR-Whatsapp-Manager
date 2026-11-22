//! Tauri commands for engine operations

use tauri::State;
use crate::AppState;

#[tauri::command]
pub async fn navigate(
    account_id: String,
    url: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let account_manager = &state.account_manager;
    account_manager.with_account_view(&account_id, |view| {
        view.navigate(&url)
    }).await.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn reload(
    account_id: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let account_manager = &state.account_manager;
    account_manager.with_account_view(&account_id, |view| {
        view.reload()
    }).await.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn set_zoom(
    account_id: String,
    zoom: f64,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let account_manager = &state.account_manager;
    account_manager.with_account_view(&account_id, |view| {
        view.set_zoom(zoom)
    }).await.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn get_zoom(
    account_id: String,
    state: State<'_, AppState>,
) -> Result<f64, String> {
    let account_manager = &state.account_manager;
    account_manager.with_account_view(&account_id, |view| {
        view.get_zoom()
    }).await.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn eval_init_script(
    account_id: String,
    script: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let account_manager = &state.account_manager;
    account_manager.with_account_view(&account_id, |view| {
        view.eval_init_script(&script)
    }).await.map_err(|e| e.to_string())
}