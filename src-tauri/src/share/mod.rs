//! Share system - handles system-wide sharing to specific accounts

use std::sync::Arc;
use std::collections::VecDeque;
use std::path::PathBuf;
use anyhow::Result;
use serde::{Deserialize, Serialize};
use tracing::{info, debug, warn};
use crate::accounts::AccountManager;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SharedFile {
    pub path: PathBuf,
    pub mime_type: String,
    pub name: String,
    pub size: u64,
    pub thumbnail: Option<Vec<u8>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SharePayload {
    pub files: Vec<SharedFile>,
    pub text: Option<String>,
    pub target_account: Option<String>,
    pub timestamp: chrono::DateTime<chrono::Utc>,
}

pub struct ShareManager {
    account_manager: Arc<AccountManager>,
    staged_files: Arc<tokio::sync::RwLock<VecDeque<SharedFile>>>,
    pending_share: Arc<tokio::sync::Mutex<Option<SharePayload>>>,
}

impl ShareManager {
    pub fn new(account_manager: Arc<AccountManager>) -> Result<Self> {
        Ok(Self {
            account_manager,
            staged_files: Arc::new(tokio::sync::RwLock::new(VecDeque::new())),
            pending_share: Arc::new(tokio::sync::Mutex::new(None)),
        })
    }
    
    /// Stage files for sharing (called from CLI, D-Bus, drag-drop, etc.)
    pub async fn stage_files(&self, file_paths: Vec<String>, target_account: Option<String>) -> Result<()> {
        info!("Staging {} files for sharing", file_paths.len());
        
        let mut files = Vec::new();
        for path_str in file_paths {
            let path = PathBuf::from(&path_str);
            if !path.exists() {
                warn!("File does not exist: {}", path_str);
                continue;
            }
            
            let metadata = std::fs::metadata(&path)?;
            let mime_type = mime_guess::from_path(&path).first_or_octet_stream().to_string();
            let name = path.file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| "unknown".to_string());
            
            // Generate thumbnail for images/videos
            let thumbnail = self.generate_thumbnail(&path, &mime_type).await.ok();
            
            files.push(SharedFile {
                path,
                mime_type,
                name,
                size: metadata.len(),
                thumbnail,
            });
        }
        
        if files.is_empty() {
            return Ok(());
        }
        
        // Add to staged files
        let mut staged = self.staged_files.write().await;
        for file in files {
            staged.push_back(file);
        }
        
        // Store pending share with target account
        let mut pending = self.pending_share.lock().await;
        *pending = Some(SharePayload {
            files: staged.iter().cloned().collect(),
            text: None,
            target_account,
            timestamp: chrono::Utc::now(),
        });
        
        // Notify frontend to show account picker if needed
        // TODO: Emit event to frontend
        
        Ok(())
    }
    
    /// Stage text for sharing
    pub async fn stage_text(&self, text: String, target_account: Option<String>) -> Result<()> {
        info!("Staging text for sharing: {} chars", text.len());
        
        let mut pending = self.pending_share.lock().await;
        *pending = Some(SharePayload {
            files: Vec::new(),
            text: Some(text),
            target_account,
            timestamp: chrono::Utc::now(),
        });
        
        Ok(())
    }
    
    /// Get staged files
    pub async fn get_staged_files(&self) -> Vec<SharedFile> {
        self.staged_files.read().await.iter().cloned().collect()
    }
    
    /// Clear staged files
    pub async fn clear_staged_files(&self) -> Result<()> {
        self.staged_files.write().await.clear();
        *self.pending_share.lock().await = None;
        Ok(())
    }
    
    /// Pick account for sharing (shows account picker dialog)
    pub async fn pick_account_for_share(&self) -> Result<Option<String>> {
        // TODO: Show account picker dialog via frontend event
        // For now, return the target account from pending share
        let pending = self.pending_share.lock().await;
        Ok(pending.as_ref().and_then(|p| p.target_account.clone()))
    }
    
    /// Complete share to selected account
    pub async fn complete_share(&self, account_id: &str) -> Result<()> {
        info!("Completing share to account: {}", account_id);
        
        // Switch to the account
        self.account_manager.set_active_account(account_id)?;
        
        // Files are now staged and will be picked up by file chooser handler
        // when user clicks attach in WhatsApp Web
        
        Ok(())
    }
    
    /// Generate thumbnail for file
    async fn generate_thumbnail(&self, path: &PathBuf, mime_type: &str) -> Result<Vec<u8>> {
        use image::{ImageReader, DynamicImage};
        use std::io::Cursor;
        
        if mime_type.starts_with("image/") {
            let img = ImageReader::open(path)?.decode()?;
            let thumb = img.thumbnail(128, 128);
            let mut buf = Vec::new();
            thumb.write_to(&mut Cursor::new(&mut buf), image::ImageFormat::Png)?;
            Ok(buf)
        } else if mime_type.starts_with("video/") {
            // TODO: Use ffmpeg to extract frame
            Ok(Vec::new())
        } else {
            Ok(Vec::new())
        }
    }
    
    /// Handle file chooser request from account webview
    pub async fn handle_file_chooser(&self, account_id: &str, accept_types: Vec<String>) -> Result<Vec<String>> {
        let staged = self.staged_files.read().await;
        
        // Filter staged files by accept types
        let mut files = Vec::new();
        for file in staged.iter() {
            if accept_types.is_empty() || accept_types.iter().any(|accept| {
                if accept.ends_with("/*") {
                    file.mime_type.starts_with(&accept[..accept.len()-1])
                } else {
                    file.mime_type == *accept
                }
            }) {
                files.push(file.path.to_string_lossy().to_string());
            }
        }
        
        if !files.is_empty() {
            // Clear staged files after use
            drop(staged);
            self.staged_files.write().await.clear();
        }
        
        Ok(files)
    }
}

#[tauri::command]
pub async fn stage_files(
    file_paths: Vec<String>,
    target_account: Option<String>,
    state: tauri::State<'_, crate::AppState>,
) -> Result<(), String> {
    state.share_manager.stage_files(file_paths, target_account).await.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn stage_text(
    text: String,
    target_account: Option<String>,
    state: tauri::State<'_, crate::AppState>,
) -> Result<(), String> {
    state.share_manager.stage_text(text, target_account).await.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn clear_staged_files(
    state: tauri::State<'_, crate::AppState>,
) -> Result<(), String> {
    state.share_manager.clear_staged_files().await.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn get_staged_files(
    state: tauri::State<'_, crate::AppState>,
) -> Result<Vec<SharedFile>, String> {
    Ok(state.share_manager.get_staged_files().await)
}

#[tauri::command]
pub async fn pick_account_for_share(
    state: tauri::State<'_, crate::AppState>,
) -> Result<Option<String>, String> {
    state.share_manager.pick_account_for_share().await.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn complete_share(
    account_id: String,
    state: tauri::State<'_, crate::AppState>,
) -> Result<(), String> {
    state.share_manager.complete_share(&account_id).await.map_err(|e| e.to_string())
}