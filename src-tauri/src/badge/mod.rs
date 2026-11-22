//! Launcher badge management

use std::sync::Arc;
use anyhow::Result;
use tracing::{info, debug};
use crate::accounts::AccountManager;

pub struct BadgeManager {
    account_manager: Arc<AccountManager>,
}

impl BadgeManager {
    pub fn new(account_manager: Arc<AccountManager>) -> Result<Self> {
        Ok(Self { account_manager })
    }
    
    /// Update the launcher badge with total unread count
    pub async fn update(&self) -> Result<()> {
        let accounts = self.account_manager.list_accounts()?;
        let total_unread: u32 = accounts.iter().map(|a| a.unread_count).sum();
        
        self.set_badge_count(total_unread).await
    }
    
    async fn set_badge_count(&self, count: u32) -> Result<()> {
        // Unity LauncherEntry API (used by Dash to Dock, Ubuntu Dock, etc.)
        if count > 0 {
            let output = std::process::Command::new("gdbus")
                .args([
                    "call",
                    "--session",
                    "com.canonical.Unity",
                    "/com/canonical/Unity/LauncherEntry",
                    "com.canonical.Unity.LauncherEntry.Update",
                    &format!("('application://ar-whatsapp-manager.desktop', {{'count': <uint32 {}>, 'count-visible': <true>, 'progress': <double 0.0>, 'progress-visible': <false>, 'urgent': <false>}})", count),
                ])
                .output();
            
            if let Err(e) = output {
                debug!("Failed to set badge (Unity API not available): {}", e);
            }
        } else {
            let output = std::process::Command::new("gdbus")
                .args([
                    "call",
                    "--session",
                    "com.canonical.Unity",
                    "/com/canonical/Unity/LauncherEntry",
                    "com.canonical.Unity.LauncherEntry.Update",
                    "('application://ar-whatsapp-manager.desktop', {'count': <uint32 0>, 'count-visible': <false>, 'progress': <double 0.0>, 'progress-visible': <false>, 'urgent': <false>})",
                ])
                .output();
            
            if let Err(e) = output {
                debug!("Failed to clear badge (Unity API not available): {}", e);
            }
        }
        
        Ok(())
    }
}

#[tauri::command]
pub async fn get_unread_counts(
    state: tauri::State<'_, crate::AppState>,
) -> Result<Vec<(String, u32)>, String> {
    let account_manager = &state.account_manager;
    let accounts = account_manager.list_accounts().map_err(|e| e.to_string())?;
    Ok(accounts.into_iter().map(|a| (a.id, a.unread_count)).collect())
}