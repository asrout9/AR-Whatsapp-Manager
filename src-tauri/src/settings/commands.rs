//! Tauri commands for settings

use tauri::State;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use crate::AppState;

#[tauri::command]
pub async fn get_settings(
    state: State<'_, AppState>,
) -> Result<crate::settings::Settings, String> {
    Ok((*state.settings.read().await).clone())
}

#[derive(Deserialize)]
pub struct UpdateSettingsRequest {
    pub engine: Option<crate::settings::EngineSettings>,
    pub appearance: Option<crate::settings::AppearanceSettings>,
    pub content: Option<crate::settings::ContentSettings>,
    pub notifications: Option<crate::settings::NotificationSettings>,
    pub privacy: Option<crate::settings::PrivacySettings>,
    pub behavior: Option<crate::settings::BehaviorSettings>,
    pub performance: Option<crate::settings::PerformanceSettings>,
}

#[tauri::command]
pub async fn update_settings(
    request: UpdateSettingsRequest,
    state: State<'_, AppState>,
) -> Result<crate::settings::Settings, String> {
    let mut settings = (*state.settings.read().await).clone();
    
    if let Some(engine) = request.engine { settings.engine = engine; }
    if let Some(appearance) = request.appearance { settings.appearance = appearance; }
    if let Some(content) = request.content { settings.content = content; }
    if let Some(notifications) = request.notifications { settings.notifications = notifications; }
    if let Some(privacy) = request.privacy { settings.privacy = privacy; }
    if let Some(behavior) = request.behavior { settings.behavior = behavior; }
    if let Some(performance) = request.performance { settings.performance = performance; }
    
    settings.save().map_err(|e| e.to_string())?;
    
    // Update the managed state
    *state.settings.write().await = Arc::new(settings.clone());
    
    Ok(settings)
}

#[tauri::command]
pub async fn reset_settings(
    state: State<'_, AppState>,
) -> Result<crate::settings::Settings, String> {
    let settings = crate::settings::Settings::default();
    settings.save().map_err(|e| e.to_string())?;
    *state.settings.write().await = Arc::new(settings.clone());
    Ok(settings)
}

#[tauri::command]
pub async fn open_data_folder(
    state: State<'_, AppState>,
) -> Result<(), String> {
    let settings = state.settings.read().await;
    let data_dir = settings.accounts_data_dir();
    std::process::Command::new("xdg-open")
        .arg(&data_dir)
        .spawn()
        .map_err(|e| e.to_string())?;
    Ok(())
}