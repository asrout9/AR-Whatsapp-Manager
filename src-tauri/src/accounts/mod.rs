//! Account management: CRUD, persistence, and per-account view lifecycle.

// Deferred to later phases (kept on disk as reference, not compiled yet):
//   pub mod commands;    // Tauri IPC commands (wired with the React shell, 1c)
//   pub mod lifecycle;   // hibernation / memory-pressure management
pub mod store;
pub mod profile;

use std::collections::HashMap;
use std::sync::Arc;

use anyhow::Result;
use tauri::{Emitter, Manager};
use tokio::sync::RwLock;
use tracing::{debug, error, info, warn};

use crate::engine::{AccountView, AccountViewEvent, Engine, EventCallback, ViewState};
use crate::settings::Settings;

/// Account representation.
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

/// Account manager - handles CRUD and view lifecycle.
#[derive(Clone)]
pub struct AccountManager {
    settings: Arc<RwLock<Settings>>,
    engine: Arc<dyn Engine>,
    store: Arc<store::AccountStore>,
    active_account_id: Arc<RwLock<Option<String>>>,
    account_views: Arc<RwLock<HashMap<String, Box<dyn AccountView>>>>,
    last_bounds: Arc<RwLock<Option<crate::engine::Bounds>>>,
    pending_deep_link: Arc<RwLock<Option<String>>>,
    /// Tauri app handle, used to emit per-account events to the React shell.
    /// `None` in tests / headless contexts.
    app: Option<tauri::AppHandle<tauri_runtime_cef::CefRuntime>>,
}

impl AccountManager {
    pub fn new(settings: Arc<RwLock<Settings>>, engine: Arc<dyn Engine>) -> Result<Self> {
        Self::with_app(settings, engine, None)
    }

    /// Construct with an `AppHandle` so account events can be emitted to the
    /// frontend (per-account `account:<id>:title-changed` etc.).
    pub fn with_app(
        settings: Arc<RwLock<Settings>>,
        engine: Arc<dyn Engine>,
        app: Option<tauri::AppHandle<tauri_runtime_cef::CefRuntime>>,
    ) -> Result<Self> {
        let store = Arc::new(store::AccountStore::new(settings.clone())?);
        Ok(Self {
            settings,
            engine,
            store,
            active_account_id: Arc::new(RwLock::new(None)),
            account_views: Arc::new(RwLock::new(HashMap::new())),
            last_bounds: Arc::new(RwLock::new(None)),
            pending_deep_link: Arc::new(RwLock::new(None)),
            app,
        })
    }

    /// Queue a deep-link URL received on startup so it opens as soon as accounts
    /// finish restoring.
    pub fn set_pending_deep_link(&self, url: String) {
        if let Ok(mut slot) = self.pending_deep_link.try_write() {
            *slot = Some(url);
        }
    }

    /// Restore accounts on startup: warm up every saved account view.
    ///
    /// The last-active account is warmed up *and shown* in a single task to avoid
    /// a race where a concurrent `set_active_account` would try to warm up the
    /// same account twice (duplicate webview label).
    pub fn restore_accounts(&self) -> Result<()> {
        let accounts = self.store.list_accounts()?;
        let has_pending_link = self
            .pending_deep_link
            .try_read()
            .map(|g| g.is_some())
            .unwrap_or(false);

        if accounts.is_empty() {
            debug!("No saved accounts to restore");
            if has_pending_link {
                if let Some(app) = self.app.clone() {
                    tauri::async_runtime::spawn(async move {
                        tokio::time::sleep(std::time::Duration::from_millis(1200)).await;
                        let _ = app.emit("app:deep-link-no-account", serde_json::json!({}));
                    });
                }
            }
            return Ok(());
        }

        let mut sorted = accounts;
        sorted.sort_by_key(|a| a.order);
        let last_active = self.store.get_last_active()?;
        let initial_active_id = last_active
            .filter(|id| sorted.iter().any(|a| &a.id == id))
            .or_else(|| {
                if has_pending_link {
                    sorted.first().map(|a| a.id.clone())
                } else {
                    None
                }
            });

        info!("Restoring {} account(s)", sorted.len());
        for (index, account) in sorted.iter().enumerate() {
            let is_initial_active = initial_active_id.as_ref() == Some(&account.id);
            let delay_ms = if is_initial_active { 0 } else { index as u64 * 400 };

            let mgr = self.clone();
            let account_id = account.id.clone();

            tauri::async_runtime::spawn(async move {
                if delay_ms > 0 {
                    tokio::time::sleep(std::time::Duration::from_millis(delay_ms)).await;
                }
                if let Err(e) = mgr.warm_up_account(&account_id).await {
                    error!("Failed to warm up account {}: {}", account_id, e);
                    return;
                }
                // If this is the initial active account, make it active + show it
                // now that its view exists (avoids the double-warm-up race).
                if is_initial_active {
                    if let Err(e) = mgr.do_switch_account(&account_id).await {
                        error!("Failed to show last-active account {}: {}", account_id, e);
                        return;
                    }
                    let pending = mgr.pending_deep_link.write().await.take();
                    if let Some(url) = pending {
                        if let Err(e) = mgr.open_whatsapp_url(&url).await {
                            warn!("Failed to open startup deep link {}: {}", url, e);
                        }
                    }
                }
            });
        }

        Ok(())
    }

    async fn warm_up_account(&self, account_id: &str) -> Result<()> {
        let profile_dir = self.profile_dir(account_id).await;
        let mut view = self.engine.create_account_view(account_id, &profile_dir).await?;
        view.set_event_callback(self.make_event_callback(account_id.to_string()));
        if let Some(bounds) = *self.last_bounds.read().await {
            let _ = view.set_bounds(bounds).await;
        }
        view.create(account_id, &profile_dir).await?;
        if let Some(bounds) = *self.last_bounds.read().await {
            let _ = view.set_bounds(bounds).await;
        }
        self.account_views
            .write()
            .await
            .insert(account_id.to_string(), view);
        debug!("Warmed up account: {}", account_id);
        Ok(())
    }

    fn make_event_callback(&self, account_id: String) -> EventCallback {
        let store = self.store.clone();
        let app = self.app.clone();
        std::sync::Arc::new(move |event| {
            let account_id = account_id.clone();
            let store = store.clone();
            let app = app.clone();
            tauri::async_runtime::spawn(async move {
                if let Err(e) =
                    Self::handle_account_event(&account_id, &store, app.as_ref(), event).await
                {
                    error!("Error handling account event for {}: {}", account_id, e);
                }
            });
        })
    }

    async fn handle_account_event(
        account_id: &str,
        store: &Arc<store::AccountStore>,
        app: Option<&tauri::AppHandle<tauri_runtime_cef::CefRuntime>>,
        event: AccountViewEvent,
    ) -> Result<()> {
        match event {
            AccountViewEvent::TitleChanged(title) => {
                let unread = Self::parse_unread_from_title(&title);
                store.update_unread_count(account_id, unread)?;
                let session_state = Self::detect_session_state(&title);
                store.update_session_state(account_id, session_state)?;
                // Push to the React shell so the sidebar updates live.
                if let Some(app) = app {
                    crate::commands::emit_title_changed(app, account_id, &title);
                    crate::commands::emit_session_state(app, account_id, session_state);
                }
            }
            AccountViewEvent::ConsoleMessage(msg) => {
                debug!("Console from {}: {}", account_id, msg);
            }
            AccountViewEvent::Crash => {
                warn!("Account {} crashed", account_id);
                store.update_session_state(account_id, SessionState::Offline)?;
                if let Some(app) = app {
                    let _ = app.emit(
                        "account:crash",
                        serde_json::json!({ "accountId": account_id }),
                    );
                }
            }
            AccountViewEvent::LoadFinished(success) => {
                if success {
                    store.update_session_state(account_id, SessionState::Connected)?;
                }
                if let Some(app) = app {
                    let _ = app.emit(
                        &format!("account:{}:load-finished", account_id),
                        serde_json::json!({ "success": success }),
                    );
                }
            }
            AccountViewEvent::LoadStarted => {}
            AccountViewEvent::DownloadStarted {
                file_name,
                destination,
            } => {
                info!(
                    "Account {} download started: {} -> {}",
                    account_id, file_name, destination
                );
                if let Some(app) = app {
                    let _ = app.emit(
                        "account:download-started",
                        serde_json::json!({
                            "accountId": account_id,
                            "fileName": file_name,
                            "destination": destination,
                        }),
                    );
                }
            }
            AccountViewEvent::DownloadFinished {
                file_name,
                path,
                success,
            } => {
                if success {
                    info!(
                        "Account {} download finished: {} ({:?})",
                        account_id, file_name, path
                    );
                } else {
                    warn!(
                        "Account {} download failed or canceled: {} ({:?})",
                        account_id, file_name, path
                    );
                }
                if let Some(app) = app {
                    let _ = app.emit(
                        "account:download-finished",
                        serde_json::json!({
                            "accountId": account_id,
                            "fileName": file_name,
                            "path": path,
                            "success": success,
                        }),
                    );
                }
            }
        }
        Ok(())
    }

    fn parse_unread_from_title(title: &str) -> u32 {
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

    /// Profile directory for an account (under the configured accounts data dir).
    pub async fn profile_dir(&self, account_id: &str) -> String {
        let settings = self.settings.read().await;
        let base = settings.accounts_data_dir();
        format!("{}/{}", base, account_id)
    }

    /// Create a new account and warm up its view.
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
        self.warm_up_account(&account.id).await?;
        info!("Created account: {} ({})", account.name, account.id);
        Ok(account)
    }

    pub async fn update_account(&self, account: Account) -> Result<()> {
        self.store.save_account(&account)?;
        info!("Updated account: {} ({})", account.name, account.id);
        Ok(())
    }

    /// Delete an account and wipe its isolated profile.
    pub async fn delete_account(&self, account_id: &str) -> Result<()> {
        if let Some(mut view) = self.account_views.write().await.remove(account_id) {
            view.destroy().await?;
        }

        let profile_dir = self.profile_dir(account_id).await;
        if std::path::Path::new(&profile_dir).exists() {
            let _ = std::fs::remove_dir_all(&profile_dir);
        }

        // Wipe CEF isolated profile directory as well
        if let Some(app) = &self.app {
            if let Ok(cache_dir) = app.path().app_cache_dir() {
                let cef_profile = cache_dir.join("cef").join(format!("account-{}", account_id));
                if cef_profile.exists() {
                    let _ = std::fs::remove_dir_all(&cef_profile);
                    info!("Wiped CEF profile directory: {:?}", cef_profile);
                }
            }
        }

        self.store.delete_account(account_id)?;

        let mut active = self.active_account_id.write().await;
        if active.as_deref() == Some(account_id) {
            *active = None;
        }

        info!("Deleted account: {}", account_id);
        Ok(())
    }

    pub fn list_accounts(&self) -> Result<Vec<Account>> {
        let mut accounts = self.store.list_accounts()?;
        accounts.sort_by_key(|a| a.order);
        Ok(accounts)
    }

    pub async fn get_active_account(&self) -> Option<String> {
        self.active_account_id.read().await.clone()
    }

    /// Switch the active account (fire-and-forget; the switch runs async).
    pub fn set_active_account(&self, account_id: &str) -> Result<()> {
        let account_id = account_id.to_string();
        let this = self.clone();
        tauri::async_runtime::spawn(async move {
            if let Err(e) = this.do_switch_account(&account_id).await {
                error!("Failed to switch to account {}: {}", account_id, e);
            }
        });
        Ok(())
    }

    /// Bring the main shell window to the foreground.
    pub fn focus_main_window(&self) {
        if let Some(app) = &self.app {
            if let Some(window) = app.get_window("main") {
                let _ = window.unminimize();
                let _ = window.show();
                let _ = window.set_focus();
            }
        }
    }

    /// Pick the account to handle an external WhatsApp link: active account,
    /// configured default account, last-active account, or the first account.
    async fn resolve_target_account(&self) -> Result<Option<Account>> {
        if let Some(active_id) = self.active_account_id.read().await.clone() {
            if let Some(account) = self.store.get_account(&active_id)? {
                return Ok(Some(account));
            }
        }
        if let Some(default_id) = self.settings.read().await.behavior.default_account_on_launch.clone() {
            if let Some(account) = self.store.get_account(&default_id)? {
                return Ok(Some(account));
            }
        }
        if let Some(last_id) = self.store.get_last_active()? {
            if let Some(account) = self.store.get_account(&last_id)? {
                return Ok(Some(account));
            }
        }
        Ok(self.list_accounts()?.into_iter().next())
    }

    /// Focus the app window, activate the target WhatsApp account, and navigate
    /// its webview to the converted `https://web.whatsapp.com/...` link.
    pub async fn open_whatsapp_url(&self, url: &str) -> Result<()> {
        self.focus_main_window();

        let Some(target) = self.resolve_target_account().await? else {
            if let Some(app) = &self.app {
                let _ = app.emit("app:deep-link-no-account", serde_json::json!({ "url": url }));
            }
            return Ok(());
        };

        let needs_switch = self.active_account_id.read().await.as_deref() != Some(&target.id)
            || !self.account_views.read().await.contains_key(&target.id);
        if needs_switch {
            self.do_switch_account(&target.id).await?;
            if let Some(app) = &self.app {
                let _ = app.emit(
                    "app:active-account-changed",
                    serde_json::json!({ "accountId": target.id }),
                );
            }
        }

        self.navigate_account(&target.id, url).await?;
        info!("Opened deep link in account {} ({}): {}", target.name, target.id, url);

        if let Some(app) = &self.app {
            let _ = app.emit(
                "app:deep-link-opened",
                serde_json::json!({
                    "accountId": target.id,
                    "accountName": target.name,
                    "url": url,
                }),
            );
        }

        Ok(())
    }

    async fn do_switch_account(&self, account_id: &str) -> Result<()> {
        let start = std::time::Instant::now();

        // Hide the current account.
        if let Some(current_id) = self.active_account_id.read().await.clone() {
            if current_id != account_id {
                if let Some(view) = self.account_views.write().await.get_mut(&current_id) {
                    view.hide().await?;
                }
            }
        }

        // Show (or create) the target account.
        let bounds = *self.last_bounds.read().await;

        if let Some(view) = self.account_views.write().await.get_mut(account_id) {
            if let Some(b) = bounds {
                let _ = view.set_bounds(b).await;
            }
            view.show().await?;
        } else {
            self.warm_up_account(account_id).await?;
            if let Some(view) = self.account_views.write().await.get_mut(account_id) {
                if let Some(b) = bounds {
                    let _ = view.set_bounds(b).await;
                }
                view.show().await?;
            }
        }

        *self.active_account_id.write().await = Some(account_id.to_string());
        self.store.set_last_active(account_id)?;

        let elapsed = start.elapsed();
        info!("Switched to account {} in {:?}", account_id, elapsed);
        if elapsed.as_millis() > 50 {
            warn!("Account switch took {:?} (budget: 50ms)", elapsed);
        }
        Ok(())
    }

    pub async fn switch_next(&self) -> Result<()> {
        let accounts = self.list_accounts()?;
        if accounts.is_empty() {
            return Ok(());
        }
        let current = self.active_account_id.read().await.clone();
        let current_index = current
            .as_ref()
            .and_then(|id| accounts.iter().position(|a| a.id == *id))
            .unwrap_or(0);
        let next_index = (current_index + 1) % accounts.len();
        self.set_active_account(&accounts[next_index].id)
    }

    pub async fn switch_prev(&self) -> Result<()> {
        let accounts = self.list_accounts()?;
        if accounts.is_empty() {
            return Ok(());
        }
        let current = self.active_account_id.read().await.clone();
        let current_index = current
            .as_ref()
            .and_then(|id| accounts.iter().position(|a| a.id == *id))
            .unwrap_or(0);
        let prev_index = if current_index == 0 {
            accounts.len() - 1
        } else {
            current_index - 1
        };
        self.set_active_account(&accounts[prev_index].id)
    }

    pub async fn switch_to_index(&self, index: usize) -> Result<()> {
        let accounts = self.list_accounts()?;
        if index < accounts.len() {
            self.set_active_account(&accounts[index].id)
        } else {
            Ok(())
        }
    }

    pub async fn zoom_in(&self) -> Result<()> {
        if let Some(account_id) = self.active_account_id.read().await.clone() {
            if let Some(view) = self.account_views.write().await.get_mut(&account_id) {
                let current = view.get_zoom().await?;
                view.set_zoom((current * 1.1).min(3.0)).await?;
            }
        }
        Ok(())
    }

    pub async fn zoom_out(&self) -> Result<()> {
        if let Some(account_id) = self.active_account_id.read().await.clone() {
            if let Some(view) = self.account_views.write().await.get_mut(&account_id) {
                let current = view.get_zoom().await?;
                view.set_zoom((current / 1.1).max(0.5)).await?;
            }
        }
        Ok(())
    }

    pub async fn zoom_reset(&self) -> Result<()> {
        if let Some(account_id) = self.active_account_id.read().await.clone() {
            if let Some(view) = self.account_views.write().await.get_mut(&account_id) {
                view.set_zoom(1.0).await?;
            }
        }
        Ok(())
    }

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

    /// Blur all accounts (for app lock).
    pub async fn blur_all_accounts(&self) -> Result<()> {
        let mut views = self.account_views.write().await;
        for view in views.values_mut() {
            let _ = view
                .inject_css("body { filter: blur(10px) !important; pointer-events: none !important; }")
                .await;
        }
        Ok(())
    }

    pub async fn unblur_all_accounts(&self) -> Result<()> {
        let mut views = self.account_views.write().await;
        for view in views.values_mut() {
            let _ = view
                .inject_css("body { filter: none !important; pointer-events: auto !important; }")
                .await;
        }
        Ok(())
    }

    /// Current view state of an account, if it is warm/active.
    pub async fn view_state(&self, account_id: &str) -> Option<ViewState> {
        self.account_views
            .read()
            .await
            .get(account_id)
            .map(|v| v.state())
    }

    // -----------------------------------------------------------------------
    // Per-account view operations (async helpers used by the IPC commands).
    //
    // These take the write lock on `account_views` and call the async
    // `AccountView` trait methods. They are the replacement for the old broken
    // sync `with_account_view` closure, which could not `.await`.
    // -----------------------------------------------------------------------

    pub async fn navigate_account(&self, account_id: &str, url: &str) -> Result<()> {
        if let Some(view) = self.account_views.write().await.get_mut(account_id) {
            view.navigate(url).await?;
        } else {
            warn!("navigate_account: no view for {}", account_id);
        }
        Ok(())
    }

    pub async fn reload_account(&self, account_id: &str) -> Result<()> {
        if let Some(view) = self.account_views.write().await.get_mut(account_id) {
            view.reload().await?;
        } else {
            warn!("reload_account: no view for {}", account_id);
        }
        Ok(())
    }

    pub async fn set_account_zoom(&self, account_id: &str, zoom: f64) -> Result<()> {
        if let Some(view) = self.account_views.write().await.get_mut(account_id) {
            view.set_zoom(zoom).await?;
            // Persist the new zoom on the account record.
            if let Some(mut account) = self.store.get_account(account_id)? {
                account.zoom = zoom;
                self.store.save_account(&account)?;
            }
        }
        Ok(())
    }

    pub async fn get_account_zoom(&self, account_id: &str) -> Result<f64> {
        if let Some(view) = self.account_views.write().await.get_mut(account_id) {
            Ok(view.get_zoom().await?)
        } else {
            // Fall back to the persisted value, or 1.0.
            Ok(self
                .store
                .get_account(account_id)?
                .map(|a| a.zoom)
                .unwrap_or(1.0))
        }
    }

    /// Position the account's borderless CEF window over the shell content area.
    pub async fn set_account_bounds(&self, account_id: &str, bounds: crate::engine::Bounds) -> Result<()> {
        *self.last_bounds.write().await = Some(bounds);
        let mut views = self.account_views.write().await;
        if let Some(view) = views.get_mut(account_id) {
            view.set_bounds(bounds).await?;
        }
        for (id, view) in views.iter_mut() {
            if id != account_id {
                let _ = view.set_bounds(bounds).await;
            }
        }
        Ok(())
    }

    /// Temporarily hide or restore all account webviews (e.g. when an in-app modal / prompt is open).
    pub async fn set_webviews_hidden(&self, hidden: bool) -> Result<()> {
        let mut views = self.account_views.write().await;
        if hidden {
            for view in views.values_mut() {
                let _ = view.hide().await;
            }
        } else if let Some(active_id) = self.active_account_id.read().await.clone() {
            if let Some(view) = views.get_mut(&active_id) {
                let _ = view.show().await;
            }
        }
        Ok(())
    }

    /// Destroy all account views (used on app exit to ensure clean shutdown).
    pub async fn destroy_all(&self) -> Result<()> {
        let mut views = self.account_views.write().await;
        for (id, view) in views.iter_mut() {
            debug!("Destroying account view {}", id);
            let _ = view.destroy().await;
        }
        views.clear();
        Ok(())
    }
}