//! Diagnostics and health monitoring

use std::sync::Arc;
use anyhow::Result;
use serde_json::Value;
use tracing::{info, debug};
use crate::engine::Engine;
use crate::accounts::AccountManager;

pub struct DiagnosticsManager {
    engine: Arc<dyn Engine>,
    account_manager: Arc<AccountManager>,
}

impl DiagnosticsManager {
    pub fn new(engine: Arc<dyn Engine>, account_manager: Arc<AccountManager>) -> Result<Self> {
        Ok(Self { engine, account_manager })
    }
    
    /// Run full diagnostics
    pub async fn run_diagnostics(&self) -> Result<Value> {
        let engine_diag = self.engine.run_diagnostics().await?;
        let accounts = self.account_manager.list_accounts()?;
        
        let mut account_diags = Vec::new();
        for account in accounts {
            let profile_size = self.get_profile_size(&account.id).await.unwrap_or(0);
            account_diags.push(serde_json::json!({
                "id": account.id,
                "name": account.name,
                "session_state": format!("{:?}", account.session_state),
                "unread_count": account.unread_count,
                "is_in_call": account.is_in_call,
                "profile_size_bytes": profile_size,
                "zoom": account.zoom,
            }));
        }
        
        // System info
        let sys_info = self.get_system_info();
        
        Ok(serde_json::json!({
            "engine": engine_diag,
            "accounts": account_diags,
            "system": sys_info,
            "timestamp": chrono::Utc::now().to_rfc3339(),
        }))
    }
    
    /// Export logs (without personal data)
    pub async fn export_logs(&self) -> Result<String> {
        // TODO: Collect logs from tracing subscriber
        Ok("Log export not yet implemented".to_string())
    }
    
    async fn get_profile_size(&self, account_id: &str) -> Result<u64> {
        let profile_dir = self.account_manager.profile_dir(account_id);
        let mut size = 0;
        
        if std::path::Path::new(&profile_dir).exists() {
            for entry in walkdir::WalkDir::new(&profile_dir) {
                let entry = entry?;
                if entry.file_type().is_file() {
                    size += entry.metadata()?.len();
                }
            }
        }
        
        Ok(size)
    }
    
    fn get_system_info(&self) -> Value {
        serde_json::json!({
            "os": std::env::consts::OS,
            "arch": std::env::consts::ARCH,
            "rust_version": env!("RUSTC_VERSION"),
            "tauri_version": env!("CARGO_PKG_VERSION"),
        })
    }
}

#[tauri::command]
pub async fn get_diagnostics(
    state: tauri::State<'_, crate::AppState>,
) -> Result<Value, String> {
    state.diagnostics.run_diagnostics().await.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn export_logs(
    state: tauri::State<'_, crate::AppState>,
) -> Result<String, String> {
    state.diagnostics.export_logs().await.map_err(|e| e.to_string())
}