//! Account lifecycle management

use std::sync::Arc;
use anyhow::Result;
use tracing::{info, warn, debug};
use crate::engine::Engine;
use crate::settings::Settings;
use crate::accounts::store::AccountStore;

pub struct LifecycleManager {
    settings: Arc<tokio::sync::RwLock<Settings>>,
    engine: Arc<dyn Engine>,
    store: Arc<AccountStore>,
}

impl LifecycleManager {
    pub fn new(
        settings: Arc<tokio::sync::RwLock<Settings>>,
        engine: Arc<dyn Engine>,
        store: Arc<AccountStore>,
    ) -> Self {
        Self {
            settings,
            engine,
            store,
        }
    }
    
    /// Called when an account becomes visible
    pub async fn on_account_shown(&self, account_id: &str) -> Result<()> {
        info!("Account shown: {}", account_id);
        
        // Mark as active in store
        self.store.update_session_state(account_id, crate::accounts::SessionState::Connected)?;
        
        // Cancel any pending hibernation
        // TODO: Implement hibernation timer cancellation
        
        Ok(())
    }
    
    /// Called when an account is hidden
    pub async fn on_account_hidden(&self, account_id: &str) -> Result<()> {
        info!("Account hidden: {}", account_id);
        
        // Check if account should be kept alive for notifications
        if let Some(account) = self.store.get_account(account_id)? {
            if account.hibernation_enabled && !account.is_in_call {
                // Schedule hibernation after timeout
                self.schedule_hibernation(account_id, account.hibernation_timeout_minutes).await?;
            }
        }
        
        Ok(())
    }
    
    /// Schedule account hibernation
    async fn schedule_hibernation(&self, account_id: &str, timeout_minutes: u32) -> Result<()> {
        let account_id = account_id.to_string();
        let store = self.store.clone();
        let engine = self.engine.clone();
        
        tokio::spawn(async move {
            tokio::time::sleep(tokio::time::Duration::from_secs(timeout_minutes as u64 * 60)).await;
            
            // Check if account is still hidden and not in call
            if let Ok(Some(account)) = store.get_account(&account_id) {
                if account.hibernation_enabled && !account.is_in_call {
                    // TODO: Check if account is actually hidden (not active)
                    // If so, hibernate it
                    debug!("Hibernating account: {}", account_id);
                    // TODO: Implement hibernation - destroy view, keep session on disk
                }
            }
        });
        
        Ok(())
    }
    
    /// Handle memory pressure - hibernate least recently used non-notifying accounts
    pub async fn handle_memory_pressure(&self) -> Result<()> {
        warn!("Memory pressure detected, hibernating LRU accounts");
        
        let accounts = self.store.list_accounts()?;
        let mut candidates: Vec<_> = accounts.into_iter()
            .filter(|a| a.hibernation_enabled && !a.is_in_call && a.session_state != crate::accounts::SessionState::InCall)
            .collect();
        
        // Sort by last active (oldest first)
        candidates.sort_by_key(|a| a.last_active_at.unwrap_or(chrono::DateTime::MIN));
        
        // Hibernate up to half of eligible accounts
        let to_hibernate = candidates.len().max(1) / 2;
        for account in candidates.into_iter().take(to_hibernate) {
            debug!("Memory pressure: hibernating {}", account.id);
            // TODO: Implement hibernation
        }
        
        Ok(())
    }
    
    /// Crash recovery for an account
    pub async fn recover_account(&self, account_id: &str) -> Result<()> {
        warn!("Recovering crashed account: {}", account_id);
        
        // Reload the account view
        // TODO: Implement crash recovery
        
        Ok(())
    }
}