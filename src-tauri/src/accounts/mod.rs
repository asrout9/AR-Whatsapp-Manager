//! Account management module

pub mod commands;
pub mod store;
pub mod lifecycle;
pub mod profile;

use std::sync::Arc;
use std::collections::HashMap;
use std::path::PathBuf;
use anyhow::Result;
use tracing::{info, warn, error, debug};
use crate::engine::{Engine, AccountView, ViewState, AccountViewEvent, EventCallback};
use crate::settings::Settings;

/// Account representation
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Account {
    pub id: String,
    pub name: String,
    pub color: String,
    pub emoji: Option<String>,
    pub avatar_path: Option<String>,
    pub order: i32,
    pub is_pinned: bool,
    pub is_muted: bool,
    pub zoom: f64,
    pub hibernation_enabled: bool,
    pub hibernation_timeout_minutes: u32,
    pub proxy: Option<String>,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
    pub last_active_at: Option<chrono::DateTime<chrono::Utc>>,
    pub session_state: SessionState,
    pub unread_count: u32,
    pub is_in_call: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum SessionState {
    Unknown,
    Connected,
    NeedsLogin,
    LoggedOut,
    Offline,
    InCall,
}

/// Account manager - handles CRUD and lifecycle
pub struct AccountManager {
    settings: Arc<tokio::sync::RwLock<Settings>>,
    engine: Arc<dyn Engine>,
    store: Arc<store::AccountStore>,
    active_account_id: Arc<tokio::sync::RwLock<Option<String>>>,
    account_views: Arc<tokio::sync::RwLock<HashMap<String, Box<dyn AccountView>>>>,
    lifecycle_manager: Arc<lifecycle::LifecycleManager>,
}

impl AccountManager {
    pub fn new(settings: Arc<tokio::sync::RwLock<Settings>>, engine: Arc<dyn Engine>) -> Result<Self> {
        let store = Arc::new(store::AccountStore::new(settings.clone())?);
        let lifecycle_manager = Arc::new(lifecycle::LifecycleManager::new(
            settings.clone(),
            engine.clone(),
            store.clone(),
        ));
        
        Ok(Self {
            settings,
            engine,
            store,
            active_account_id: Arc::new(tokio::sync::RwLock::new(None)),
            account_views: Arc::new(tokio::sync::RwLock::new(HashMap::new())),
            lifecycle_manager,
        })
    }
    
    /// Restore accounts on startup
    pub fn restore_accounts(&self) -> Result<()> {
        info!("Restoring accounts from store");
        let accounts = self.store.list_accounts()?;
        
        // Sort by order
        let mut sorted_accounts = accounts;
        sorted_accounts.sort_by_key(|a| a.order);
        
        // Create views for all accounts (warm up)
        let last_active = self.store.get_last_active()?;
        
        for (index, account) in sorted_accounts.iter().enumerate() {
            let is_last_active = last_active.as_ref() == Some(&account.id);
            
            // Stagger warm-up: 300-500ms apart
            let delay_ms = if is_last_active { 0 } else { index as u64 * 400 };
            let engine = self.engine.clone();
            let store = self.store.clone();
            let account_id = account.id.clone();
            let profile_dir = self.profile_dir(&account_id);
            
            tokio::spawn(async move {
                tokio::time::sleep(tokio::time::Duration::from_millis(delay_ms)).await;
                
                match engine.create_account_view(&account_id, &profile_dir).await {
                    Ok(mut view) => {
                        view.set_event_callback(Self::make_event_callback(account_id.clone(), store.clone()));
                        
                        // Warm up (create but don't show)
                        if let Err(e) = view.create(&account_id, &profile_dir).await {
                            error!("Failed to warm up account {}: {}", account_id, e);
                        } else {
                            debug!("Warmed up account: {}", account_id);
                        }
                    }
                    Err(e) => {
                        error!("Failed to create view for account {}: {}", account_id, e);
                    }
                }
            });
        }
        
        // Show the last active account
        if let Some(account_id) = last_active {
            let _ = self.set_active_account(&account_id);
        }
        
        Ok(())
    }
    
    fn make_event_callback(account_id: String, store: Arc<store::AccountStore>) -> EventCallback {
        Box::new(move |event| {
            let account_id = account_id.clone();
            let store = store.clone();
            tokio::spawn(async move {
                if let Err(e) = Self::handle_account_event(&account_id, &store, event).await {
                    error!("Error handling account event for {}: {}", account_id, e);
                }
            });
        })
    }
    
    async fn handle_account_event(
        account_id: &str,
        store: &Arc<store::AccountStore>,
        event: AccountViewEvent,
    ) -> Result<()> {
        match event {
            AccountViewEvent::TitleChanged(title) => {
                // Parse unread count from title: "(N) WhatsApp"
                let unread = Self::parse_unread_from_title(&title);
                store.update_unread_count(account_id, unread)?;
                
                // Detect session state from title
                let session_state = Self::detect_session_state(&title);
                store.update_session_state(account_id, session_state)?;
            }
            AccountViewEvent::NotificationRequested(notification) => {
                // Forward to notification manager (handled via callback in main)
                debug!("Notification from {}: {}", account_id, notification.title);
            }
            AccountViewEvent::Crash => {
                warn!("Account {} crashed, attempting recovery", account_id);
                store.update_session_state(account_id, SessionState::Offline)?;
                // TODO: Trigger crash recovery
            }
            AccountViewEvent::LoadFinished(success) => {
                if success {
                    store.update_session_state(account_id, SessionState::Connected)?;
                }
            }
            AccountViewEvent::PermissionRequested(request) => {
                // TODO: Forward to permission handler
                debug!("Permission requested by {}: {:?}", account_id, request);
            }
            AccountViewEvent::FileChooserRequested(request) => {
                // TODO: Forward to share manager for staged files
                debug!("File chooser requested by {}: {:?}", account_id, request);
            }
            _ => {}
        }
        Ok(())
    }
    
    fn parse_unread_from_title(title: &str) -> u32 {
        // Title format: "(N) WhatsApp" or "WhatsApp" (no unread)
        if let Some(start) = title.find('(') {
            if let Some(end) = title[start..].find(')') {
                let num_str = &title[start + 1..start + end];
                return num_str.parse().unwrap_or(0);
            }
        }
        0
    }
    
    fn detect_session_state(title: &str) -> SessionState {
        let lower = title.to_lowercase();
        if lower.contains("whatsapp") {
            if lower.contains("qr") || lower.contains("link") || lower.contains("scan") {
                SessionState::NeedsLogin
            } else if lower.contains("offline") || lower.contains("no internet") {
                SessionState::Offline
            } else if lower.contains("logged out") || lower.contains("session expired") {
                SessionState::LoggedOut
            } else {
                SessionState::Connected
            }
        } else {
            SessionState::Unknown
        }
    }
    
    /// Get profile directory for an account
    pub fn profile_dir(&self, account_id: &str) -> String {
        let settings = self.settings.blocking_read();
        let base = settings.accounts_data_dir();
        format!("{}/{}", base, account_id)
    }
    
    /// Create a new account
    pub async fn create_account(
        &self,
        name: String,
        color: String,
        emoji: Option<String>,
    ) -> Result<Account> {
        let account = Account {
            id: uuid::Uuid::new_v4().to_string(),
            name,
            color,
            emoji,
            avatar_path: None,
            order: self.store.next_order()?,
            is_pinned: false,
            is_muted: false,
            zoom: 1.0,
            hibernation_enabled: true,
            hibernation_timeout_minutes: 30,
            proxy: None,
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
            last_active_at: None,
            session_state: SessionState::Unknown,
            unread_count: 0,
            is_in_call: false,
        };
        
        self.store.save_account(&account)?;
        
        // Create profile directory
        let profile_dir = self.profile_dir(&account.id);
        std::fs::create_dir_all(&profile_dir)?;
        
        // Create and warm up view
        let mut view = self.engine.create_account_view(&account.id, &profile_dir).await?;
        view.set_event_callback(Self::make_event_callback(account.id.clone(), self.store.clone()));
        view.create(&account.id, &profile_dir).await?;
        
        // Store view
        self.account_views.write().await.insert(account.id.clone(), view);
        
        info!("Created account: {} ({})", account.name, account.id);
        Ok(account)
    }
    
    /// Update account metadata
    pub async fn update_account(&self, account: Account) -> Result<()> {
        self.store.save_account(&account)?;
        info!("Updated account: {} ({})", account.name, account.id);
        Ok(())
    }
    
    /// Delete an account and wipe its profile
    pub async fn delete_account(&self, account_id: &str) -> Result<()> {
        // Destroy view if exists
        if let Some(mut view) = self.account_views.write().await.remove(account_id) {
            view.destroy().await?;
        }
        
        // Wipe profile directory
        let profile_dir = self.profile_dir(account_id);
        if std::path::Path::new(&profile_dir).exists() {
            std::fs::remove_dir_all(&profile_dir)?;
        }
        
        // Remove from store
        self.store.delete_account(account_id)?;
        
        // Clear active if it was this account
        let mut active = self.active_account_id.write().await;
        if *active == Some(account_id.to_string()) {
            *active = None;
        }
        
        info!("Deleted account: {}", account_id);
        Ok(())
    }
    
    /// List all accounts
    pub fn list_accounts(&self) -> Result<Vec<Account>> {
        let mut accounts = self.store.list_accounts()?;
        accounts.sort_by_key(|a| a.order);
        Ok(accounts)
    }
    
    /// Get active account ID
    pub async fn get_active_account(&self) -> Option<String> {
        self.active_account_id.read().await.clone()
    }
    
    /// Set active account (switch)
    pub fn set_active_account(&self, account_id: &str) -> Result<()> {
        let account_id = account_id.to_string();
        let account_manager = self.clone();
        
        tokio::spawn(async move {
            if let Err(e) = account_manager.do_switch_account(&account_id).await {
                error!("Failed to switch to account {}: {}", account_id, e);
            }
        });
        
        Ok(())
    }
    
    async fn do_switch_account(&self, account_id: &str) -> Result<()> {
        let start = std::time::Instant::now();
        
        // Hide current active account
        if let Some(current_id) = self.active_account_id.read().await.clone() {
            if current_id != account_id {
                if let Some(view) = self.account_views.write().await.get_mut(&current_id) {
                    view.hide().await?;
                    self.lifecycle_manager.on_account_hidden(&current_id).await?;
                }
            }
        }
        
        // Show new account
        if let Some(view) = self.account_views.write().await.get_mut(account_id) {
            view.show().await?;
            self.lifecycle_manager.on_account_shown(account_id).await?;
        } else {
            // Create view if not exists (cold start)
            let profile_dir = self.profile_dir(account_id);
            let mut view = self.engine.create_account_view(account_id, &profile_dir).await?;
            view.set_event_callback(Self::make_event_callback(account_id.to_string(), self.store.clone()));
            view.create(account_id, &profile_dir).await?;
            view.show().await?;
            self.account_views.write().await.insert(account_id.to_string(), view);
            self.lifecycle_manager.on_account_shown(account_id).await?;
        }
        
        // Update active account
        *self.active_account_id.write().await = Some(account_id.to_string());
        self.store.set_last_active(account_id)?;
        
        let elapsed = start.elapsed();
        info!("Switched to account {} in {:?}", account_id, elapsed);
        
        // Check if we met the 50ms budget
        if elapsed.as_millis() > 50 {
            warn!("Account switch took {:?} (budget: 50ms)", elapsed);
        }
        
        Ok(())
    }
    
    /// Switch to next account
    pub async fn switch_next(&self) -> Result<()> {
        let accounts = self.list_accounts()?;
        if accounts.is_empty() { return Ok(()); }
        
        let current = self.active_account_id.read().await.clone();
        let current_index = current.as_ref()
            .and_then(|id| accounts.iter().position(|a| a.id == *id))
            .unwrap_or(0);
        let next_index = (current_index + 1) % accounts.len();
        self.set_active_account(&accounts[next_index].id)
    }
    
    /// Switch to previous account
    pub async fn switch_prev(&self) -> Result<()> {
        let accounts = self.list_accounts()?;
        if accounts.is_empty() { return Ok(()); }
        
        let current = self.active_account_id.read().await.clone();
        let current_index = current.as_ref()
            .and_then(|id| accounts.iter().position(|a| a.id == *id))
            .unwrap_or(0);
        let prev_index = if current_index == 0 { accounts.len() - 1 } else { current_index - 1 };
        self.set_active_account(&accounts[prev_index].id)
    }
    
    /// Switch to account by index (for Ctrl+1..9)
    pub async fn switch_to_index(&self, index: usize) -> Result<()> {
        let accounts = self.list_accounts()?;
        if index < accounts.len() {
            self.set_active_account(&accounts[index].id)
        } else {
            Ok(())
        }
    }
    
    /// Show quick switcher dialog
    pub async fn show_quick_switcher(&self) -> Result<()> {
        // TODO: Emit event to frontend to show quick switcher
        Ok(())
    }
    
    /// Zoom in for active account
    pub async fn zoom_in(&self) -> Result<()> {
        if let Some(account_id) = self.active_account_id.read().await.clone() {
            if let Some(view) = self.account_views.write().await.get_mut(&account_id) {
                let current = view.get_zoom().await?;
                view.set_zoom((current * 1.1).min(3.0)).await?;
            }
        }
        Ok(())
    }
    
    /// Zoom out for active account
    pub async fn zoom_out(&self) -> Result<()> {
        if let Some(account_id) = self.active_account_id.read().await.clone() {
            if let Some(view) = self.account_views.write().await.get_mut(&account_id) {
                let current = view.get_zoom().await?;
                view.set_zoom((current / 1.1).max(0.5)).await?;
            }
        }
        Ok(())
    }
    
    /// Reset zoom for active account
    pub async fn zoom_reset(&self) -> Result<()> {
        if let Some(account_id) = self.active_account_id.read().await.clone() {
            if let Some(view) = self.account_views.write().await.get_mut(&account_id) {
                view.set_zoom(1.0).await?;
            }
        }
        Ok(())
    }
    
    /// Apply zoom to all accounts
    pub async fn apply_zoom_to_all(&self, zoom: f64) -> Result<()> {
        let accounts = self.list_accounts()?;
        for account in accounts {
            if let Some(view) = self.account_views.write().await.get_mut(&account.id) {
                view.set_zoom(zoom).await?;
            }
        }
        Ok(())
    }
    
    /// Reorder accounts
    pub async fn reorder_accounts(&self, account_ids: Vec<String>) -> Result<()> {
        for (index, account_id) in account_ids.iter().enumerate() {
            if let Some(mut account) = self.store.get_account(account_id)? {
                account.order = index as i32;
                account.updated_at = chrono::Utc::now();
                self.store.save_account(&account)?;
            }
        }
        Ok(())
    }
    
    /// Get account view for direct operations
    pub async fn with_account_view<F, R>(&self, account_id: &str, f: F) -> Result<R>
    where
        F: FnOnce(&mut Box<dyn AccountView>) -> Result<R>,
    {
        let mut views = self.account_views.write().await;
        if let Some(view) = views.get_mut(account_id) {
            f(view)
        } else {
            Err(anyhow::anyhow!("Account view not found: {}", account_id))
        }
    }
    
    /// Blur all accounts (for app lock)
    pub async fn blur_all_accounts(&self) -> Result<()> {
        let views = self.account_views.read().await;
        for view in views.values() {
            // Inject CSS to blur
            view.inject_css("body { filter: blur(10px); pointer-events: none; }").await?;
        }
        Ok(())
    }
    
    /// Unblur all accounts
    pub async fn unblur_all_accounts(&self) -> Result<()> {
        let views = self.account_views.read().await;
        for view in views.values() {
            view.inject_css("body { filter: none; pointer-events: auto; }").await?;
        }
        Ok(())
    }
}

impl Clone for AccountManager {
    fn clone(&self) -> Self {
        Self {
            settings: self.settings.clone(),
            engine: self.engine.clone(),
            store: self.store.clone(),
            active_account_id: self.active_account_id.clone(),
            account_views: self.account_views.clone(),
            lifecycle_manager: self.lifecycle_manager.clone(),
        }
    }
}