//! Tauri commands for account management

use tauri::State;
use serde::{Deserialize, Serialize};
use crate::AppState;

#[derive(Deserialize)]
pub struct CreateAccountRequest {
    pub name: String,
    pub color: String,
    pub emoji: Option<String>,
}

#[derive(Deserialize)]
pub struct UpdateAccountRequest {
    pub id: String,
    pub name: Option<String>,
    pub color: Option<String>,
    pub emoji: Option<String>,
    pub avatar_path: Option<String>,
    pub is_pinned: Option<bool>,
    pub is_muted: Option<bool>,
    pub zoom: Option<f64>,
    pub hibernation_enabled: Option<bool>,
    pub hibernation_timeout_minutes: Option<u32>,
    pub proxy: Option<String>,
}

#[derive(Deserialize)]
pub struct ReorderAccountsRequest {
    pub account_ids: Vec<String>,
}

#[tauri::command]
pub async fn create_account(
    request: CreateAccountRequest,
    state: State<'_, AppState>,
) -> Result<crate::accounts::Account, String> {
    let account_manager = &state.account_manager;
    account_manager.create_account(request.name, request.color, request.emoji)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn update_account(
    request: UpdateAccountRequest,
    state: State<'_, AppState>,
) -> Result<crate::accounts::Account, String> {
    let account_manager = &state.account_manager;
    
    // Get existing account
    let mut account = account_manager.store.get_account(&request.id)
        .map_err(|e| e.to_string())?
        .ok_or("Account not found")?;
    
    // Update fields
    if let Some(name) = request.name { account.name = name; }
    if let Some(color) = request.color { account.color = color; }
    if let Some(emoji) = request.emoji { account.emoji = Some(emoji); }
    if let Some(avatar_path) = request.avatar_path { account.avatar_path = Some(avatar_path); }
    if let Some(is_pinned) = request.is_pinned { account.is_pinned = is_pinned; }
    if let Some(is_muted) = request.is_muted { account.is_muted = is_muted; }
    if let Some(zoom) = request.zoom { account.zoom = zoom; }
    if let Some(hibernation_enabled) = request.hibernation_enabled { account.hibernation_enabled = hibernation_enabled; }
    if let Some(hibernation_timeout_minutes) = request.hibernation_timeout_minutes { account.hibernation_timeout_minutes = hibernation_timeout_minutes; }
    if let Some(proxy) = request.proxy { account.proxy = Some(proxy); }
    
    account.updated_at = chrono::Utc::now();
    
    account_manager.update_account(account.clone()).await.map_err(|e| e.to_string())?;
    Ok(account)
}

#[tauri::command]
pub async fn delete_account(
    account_id: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let account_manager = &state.account_manager;
    account_manager.delete_account(&account_id).await.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn list_accounts(
    state: State<'_, AppState>,
) -> Result<Vec<crate::accounts::Account>, String> {
    let account_manager = &state.account_manager;
    account_manager.list_accounts().map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn reorder_accounts(
    request: ReorderAccountsRequest,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let account_manager = &state.account_manager;
    account_manager.reorder_accounts(request.account_ids).await.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn set_active_account(
    account_id: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let account_manager = &state.account_manager;
    account_manager.set_active_account(&account_id).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn get_active_account(
    state: State<'_, AppState>,
) -> Result<Option<String>, String> {
    let account_manager = &state.account_manager;
    Ok(account_manager.get_active_account().await)
}

#[tauri::command]
pub async fn verify_app_lock(
    pin: String,
    state: State<'_, AppState>,
) -> Result<bool, String> {
    let settings = state.settings.read().await;
    settings.verify_app_lock(&pin).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn set_app_lock(
    pin: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let mut settings = state.settings.write().await;
    settings.set_app_lock(&pin).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn remove_app_lock(
    state: State<'_, AppState>,
) -> Result<(), String> {
    let mut settings = state.settings.write().await
    settings.remove_app_lock().map_err(|e| e.to_string())
}