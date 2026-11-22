//! Notification management

use std::sync::Arc;
use anyhow::Result;
use notify_rust::{Notification, NotificationHandle, Timeout};
use tracing::{info, debug, warn};
use crate::settings::Settings;
use crate::accounts::AccountManager;

pub struct NotificationManager {
    settings: Arc<tokio::sync::RwLock<Settings>>,
    account_manager: Arc<AccountManager>,
    handles: Arc<tokio::sync::RwLock<Vec<NotificationHandle>>>,
}

impl NotificationManager {
    pub fn new(settings: Arc<tokio::sync::RwLock<Settings>>, account_manager: Arc<AccountManager>) -> Result<Self> {
        Ok(Self {
            settings,
            account_manager,
            handles: Arc::new(tokio::sync::RwLock::new(Vec::new())),
        })
    }
    
    /// Show notification for incoming message
    pub async fn show_message_notification(
        &self,
        account_id: &str,
        sender: &str,
        preview: &str,
        timestamp: chrono::DateTime<chrono::Utc>,
    ) -> Result<()> {
        let settings = self.settings.read().await;
        if !settings.notifications.enabled {
            return Ok(());
        }
        
        let account = self.account_manager.store.get_account(account_id)?.ok_or_else(|| anyhow::anyhow!("Account not found"))?;
        if account.is_muted {
            return Ok(());
        }
        
        // Check DND schedule
        if self.is_dnd_active(&settings).await {
            return Ok(());
        }
        
        let mut notification = Notification::new()
            .summary(&format!("{} - {}", account.name, sender))
            .body(if settings.notifications.show_preview { preview } else { "New message" })
            .icon("ar-whatsapp-manager")
            .appname("AR WhatsApp Manager")
            .timeout(Timeout::Never);
        
        // Add action to open account
        notification = notification.action("open", "Open");
        
        let account_id = account_id.to_string();
        let account_manager = self.account_manager.clone();
        let handle = notification.show()
            .map_err(|e| anyhow::anyhow!("Failed to show notification: {}", e))?;
        
        // Handle action callback
        handle.on_action(move |action| {
            if action == "open" {
                let _ = account_manager.set_active_account(&account_id);
            }
        });
        
        self.handles.write().await.push(handle);
        Ok(())
    }
    
    /// Show notification for incoming call
    pub async fn show_call_notification(
        &self,
        account_id: &str,
        caller: &str,
        is_video: bool,
    ) -> Result<()> {
        let settings = self.settings.read().await;
        if !settings.notifications.enabled {
            return Ok(());
        }
        
        let account = self.account_manager.store.get_account(account_id)?.ok_or_else(|| anyhow::anyhow!("Account not found"))?;
        
        let call_type = if is_video { "Video call" } else { "Voice call" };
        
        let mut notification = Notification::new()
            .summary(&format!("{} - Incoming {}", account.name, call_type))
            .body(&format!("From {}", caller))
            .icon("ar-whatsapp-manager")
            .appname("AR WhatsApp Manager")
            .timeout(Timeout::Never)
            .urgency(notify_rust::Urgency::Critical);
        
        notification = notification.action("answer", "Answer");
        notification = notification.action("decline", "Decline");
        
        let account_id = account_id.to_string();
        let account_manager = self.account_manager.clone();
        let handle = notification.show()
            .map_err(|e| anyhow::anyhow!("Failed to show call notification: {}", e))?;
        
        handle.on_action(move |action| {
            match action {
                "answer" => {
                    let _ = account_manager.set_active_account(&account_id);
                    // TODO: Trigger answer in WhatsApp Web
                }
                "decline" => {
                    // TODO: Trigger decline in WhatsApp Web
                }
                _ => {}
            }
        });
        
        self.handles.write().await.push(handle);
        Ok(())
    }
    
    /// Show background running notification
    pub async fn show_background_notification(&self) -> Result<()> {
        let notification = Notification::new()
            .summary("AR WhatsApp Manager")
            .body("Running in background. Click to open.")
            .icon("ar-whatsapp-manager")
            .appname("AR WhatsApp Manager")
            .action("open", "Open")
            .action("quit", "Quit");
        
        let handle = notification.show()?;
        handle.on_action(move |action| {
            match action {
                "open" => { /* TODO: emit show window event */ }
                "quit" => { std::process::exit(0); }
                _ => {}
            }
        });
        
        self.handles.write().await.push(handle);
        Ok(())
    }
    
    /// Show download complete notification
    pub async fn show_download_notification(&self, file_name: &str, file_path: &str) -> Result<()> {
        let mut notification = Notification::new()
            .summary("Download complete")
            .body(file_name)
            .icon("ar-whatsapp-manager")
            .appname("AR WhatsApp Manager");
        
        notification = notification.action("show", "Show in Files");
        
        let file_path = file_path.to_string();
        let handle = notification.show()?;
        handle.on_action(move |action| {
            if action == "show" {
                let _ = std::process::Command::new("xdg-open")
                    .arg(std::path::Path::new(&file_path).parent().unwrap())
                    .spawn();
            }
        });
        
        self.handles.write().await.push(handle);
        Ok(())
    }
    
    /// Update launcher badge with total unread count
    pub async fn update_badge(&self, total_unread: u32) -> Result<()> {
        // Use Unity LauncherEntry API (works with Dash to Dock, etc.)
        // This is a best-effort approach
        if total_unread > 0 {
            let _ = std::process::Command::new("gdbus")
                .args([
                    "call",
                    "--session",
                    "com.canonical.Unity",
                    "/com/canonical/Unity/LauncherEntry",
                    "com.canonical.Unity.LauncherEntry.Update",
                    &format!("('application://ar-whatsapp-manager.desktop', {{'count': <uint32 {}>, 'count-visible': <true>, 'progress': <double 0.0>, 'progress-visible': <false>, 'urgent': <false>}})", total_unread),
                ])
                .spawn();
        } else {
            let _ = std::process::Command::new("gdbus")
                .args([
                    "call",
                    "--session",
                    "com.canonical.Unity",
                    "/com/canonical/Unity/LauncherEntry",
                    "com.canonical.Unity.LauncherEntry.Update",
                    "('application://ar-whatsapp-manager.desktop', {'count': <uint32 0>, 'count-visible': <false>, 'progress': <double 0.0>, 'progress-visible': <false>, 'urgent': <false>})",
                ])
                .spawn();
        }
        
        Ok(())
    }
    
    async fn is_dnd_active(&self, settings: &Settings) -> bool {
        if let Some(dnd) = &settings.notifications.dnd_schedule {
            if !dnd.enabled { return false; }
            
            let now = chrono::Local::now();
            let weekday = now.weekday().number_from_monday() as u8; // 1=Mon, 7=Sun
            
            if !dnd.days.contains(&weekday) {
                return false;
            }
            
            let current_time = now.format("%H:%M").to_string();
            current_time >= dnd.start_time && current_time <= dnd.end_time
        } else {
            false
        }
    }
}