//! CEF (Chromium) engine implementation for Tauri 3

use std::sync::{Arc, Mutex};
use std::collections::HashMap;
use std::path::PathBuf;
use async_trait::async_trait;
use anyhow::{Result, Context};
use tracing::{info, warn, error, debug};
use crate::engine::{AccountView, Engine, EngineType, EngineCapabilities, Bounds, ViewState, AccountViewEvent, EventCallback, PermissionRequest, PermissionType, FileChooserRequest, FileChooserMode, WebNotification};

/// CEF engine using Tauri 3's tauri-runtime-cef
pub struct CefEngine {
    settings: Arc<crate::settings::Settings>,
    views: Arc<Mutex<HashMap<String, Box<dyn AccountView>>>>,
}

impl CefEngine {
    pub fn new(settings: Arc<crate::settings::Settings>) -> Result<Self> {
        info!("Initializing CEF/Chromium engine");
        
        // Check CEF runtime availability
        Self::check_cef_runtime()?;
        
        Ok(Self {
            settings,
            views: Arc::new(Mutex::new(HashMap::new())),
        })
    }
    
    fn check_cef_runtime() -> Result<()> {
        // TODO: Check if tauri-runtime-cef is available
        info!("CEF runtime check - TODO: implement proper detection");
        Ok(())
    }
}

#[async_trait]
impl Engine for CefEngine {
    async fn create_account_view(&self, account_id: &str, profile_dir: &str) -> Result<Box<dyn AccountView>> {
        info!("Creating CEF account view for: {}", account_id);
        let view = CefAccountView::new(account_id, profile_dir, self.settings.clone()).await?;
        Ok(Box::new(view))
    }
    
    fn engine_type(&self) -> EngineType {
        EngineType::Cef
    }
    
    fn version(&self) -> String {
        // TODO: Get actual CEF/Chromium version
        "CEF/Chromium (version detection TODO)".to_string()
    }
    
    fn supports_webrtc(&self) -> bool {
        true // Chromium has full WebRTC support
    }
    
    fn supports_get_user_media(&self) -> bool {
        true
    }
    
    fn supports_get_display_media(&self) -> bool {
        true // Requires xdg-desktop-portal ScreenCast
    }
    
    async fn run_diagnostics(&self) -> Result<serde_json::Value> {
        Ok(serde_json::json!({
            "engine": "cef",
            "cef_version": self.version(),
            "webrtc_supported": true,
            "get_user_media_supported": true,
            "get_display_media_supported": true,
        }))
    }
}

/// CEF-based account view implementation
pub struct CefAccountView {
    account_id: String,
    profile_dir: PathBuf,
    settings: Arc<crate::settings::Settings>,
    state: ViewState,
    event_callback: Option<EventCallback>,
    webview: Option<tauri::WebviewWindow>,
    bounds: Option<Bounds>,
    zoom: f64,
}

impl CefAccountView {
    pub async fn new(
        account_id: &str,
        profile_dir: &str,
        settings: Arc<crate::settings::Settings>,
    ) -> Result<Self> {
        let profile_path = PathBuf::from(profile_dir);
        std::fs::create_dir_all(&profile_path)?;
        
        Ok(Self {
            account_id: account_id.to_string(),
            profile_dir: profile_path,
            settings,
            state: ViewState::Cold,
            event_callback: None,
            webview: None,
            bounds: None,
            zoom: 1.0,
        })
    }
    
    fn create_webview(&mut self, app_handle: &tauri::AppHandle) -> Result<tauri::WebviewWindow> {
        let label = format!("account-{}", self.account_id);
        
        let webview = tauri::WebviewWindowBuilder::new(
            app_handle.clone(),
            &label,
            tauri::WebviewUrl::External("https://web.whatsapp.com".parse()?),
        )
        .title("WhatsApp Web")
        .decorations(false)
        .resizable(true)
        .transparent(false)
        .build()?;
        
        // Configure CEF settings for WhatsApp Web
        self.configure_cef_settings(&webview)?;
        
        // Set up event handlers
        self.setup_event_handlers(&webview)?;
        
        Ok(webview)
    }
    
    fn configure_cef_settings(&self, webview: &tauri::WebviewWindow) -> Result<()> {
        // TODO: Configure CEF settings via Tauri 3 API
        // - Enable WebRTC (default on)
        // - Set user agent
        // - Set up permission handler
        // - Configure proxy if needed
        Ok(())
    }
    
    fn setup_event_handlers(&self, webview: &tauri::WebviewWindow) -> Result<()> {
        // TODO: Set up CEF event handlers for:
        // - Permission requests
        // - File chooser
        // - Notifications
        // - Title changes
        // - Crashes
        // - Console messages
        Ok(())
    }
}

#[async_trait]
impl AccountView for CefAccountView {
    async fn create(&mut self, account_id: &str, profile_dir: &str) -> Result<()> {
        self.account_id = account_id.to_string();
        self.profile_dir = PathBuf::from(profile_dir);
        std::fs::create_dir_all(&self.profile_dir)?;
        self.state = ViewState::Warm;
        Ok(())
    }
    
    async fn show(&mut self) -> Result<()> {
        if self.webview.is_none() {
            // Need app handle
            warn!("Webview not created yet, need app handle");
        }
        
        if let Some(webview) = &self.webview {
            webview.show()?;
            if let Some(bounds) = self.bounds {
                webview.set_position(tauri::Position::Logical(tauri::LogicalPosition::new(bounds.x, bounds.y)))?;
                webview.set_size(tauri::Size::Logical(tauri::LogicalSize::new(bounds.width, bounds.height)))?;
            }
            webview.set_zoom(self.zoom)?;
            self.state = ViewState::Active;
        }
        Ok(())
    }
    
    async fn hide(&mut self) -> Result<()> {
        if let Some(webview) = &self.webview {
            webview.hide()?;
            self.state = ViewState::Warm;
        }
        Ok(())
    }
    
    async fn set_bounds(&mut self, bounds: Bounds) -> Result<()> {
        self.bounds = Some(bounds);
        if let Some(webview) = &self.webview {
            if self.state == ViewState::Active {
                webview.set_position(tauri::Position::Logical(tauri::LogicalPosition::new(bounds.x, bounds.y)))?;
                webview.set_size(tauri::Size::Logical(tauri::LogicalSize::new(bounds.width, bounds.height)))?;
            }
        }
        Ok(())
    }
    
    async fn set_zoom(&mut self, zoom: f64) -> Result<()> {
        self.zoom = zoom.clamp(0.5, 3.0);
        if let Some(webview) = &self.webview {
            webview.set_zoom(self.zoom)?;
        }
        Ok(())
    }
    
    async fn get_zoom(&mut self) -> Result<f64> {
        Ok(self.zoom)
    }
    
    async fn navigate(&mut self, url: &str) -> Result<()> {
        if let Some(webview) = &self.webview {
            webview.navigate(url.parse()?)?;
        }
        Ok(())
    }
    
    async fn reload(&mut self) -> Result<()> {
        if let Some(webview) = &self.webview {
            webview.eval("location.reload()", |_| {})?;
        }
        Ok(())
    }
    
    async fn eval_init_script(&mut self, script: &str) -> Result<()> {
        // TODO: Implement via CEF initialization script API
        Ok(())
    }
    
    fn set_event_callback(&mut self, callback: EventCallback) {
        self.event_callback = Some(callback);
    }
    
    fn state(&self) -> ViewState {
        self.state
    }
    
    async fn destroy(&mut self) -> Result<()> {
        if let Some(webview) = self.webview.take() {
            webview.close()?;
        }
        self.state = ViewState::Cold
        Ok(())
    }
    
    async fn snapshot(&mut self) -> Result<Vec<u8>> {
        // TODO: Capture webview to image for overlay technique
        Ok(Vec::new())
    }
    
    async fn respond_permission(&mut self, callback_id: u64, allowed: bool) -> Result<()> {
        // TODO: Respond to CEF permission request
        Ok(())
    }
    
    async fn respond_file_chooser(&mut self, callback_id: u64, files: Vec<String>) -> Result<()> {
        // TODO: Respond to CEF file chooser request
        Ok(())
    }
    
    async fn inject_css(&mut self, css: &str) -> Result<()> {
        if let Some(webview) = &self.webview {
            webview.eval(&format!(r#"
                (function() {{
                    const style = document.createElement('style');
                    style.textContent = `{}`;
                    document.head.appendChild(style);
                }})();
            "#, css.replace('`', '\\`').replace('${', '\\${')), |_| {})?;
        }
        Ok(())
    }
    
    async fn eval_js(&mut self, js: &str) -> Result<Option<String>> {
        if let Some(webview) = &self.webview {
            let (tx, rx) = tokio::sync::oneshot::channel();
            webview.eval(js, move |result| {
                let _ = tx.send(result);
            })?;
            match rx.await {
                Ok(Ok(value)) => Ok(Some(value)),
                Ok(Err(e)) => Err(anyhow::anyhow!("JS eval error: {}", e)),
                Err(_) => Err(anyhow::anyhow!("JS eval channel closed")),
            }
        } else {
            Ok(None)
        }
    }
    
    fn native_handle(&self) -> Option<*mut std::ffi::c_void> {
        // CEF doesn't expose native GTK widget in the same way
        None
    }
}

impl std::fmt::Debug for CefAccountView {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CefAccountView")
            .field("account_id", &self.account_id)
            .field("state", &self.state)
            .finish()
    }
}

impl std::fmt::Debug for CefEngine {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CefEngine")
            .field("engine_type", &EngineType::Cef)
            .finish()
    }
}