//! Wry/WebKitGTK engine implementation

use std::sync::{Arc, Mutex};
use std::collections::HashMap;
use std::path::PathBuf;
use async_trait::async_trait;
use anyhow::{Result, Context};
use tracing::{info, warn, error, debug};
use crate::engine::{AccountView, Engine, EngineType, EngineCapabilities, Bounds, ViewState, AccountViewEvent, EventCallback, PermissionRequest, PermissionType, FileChooserRequest, FileChooserMode, WebNotification};

/// Wry engine using WebKitGTK via Tauri's unstable multi-webview API
pub struct WryEngine {
    settings: Arc<crate::settings::Settings>,
    views: Arc<Mutex<HashMap<String, Box<dyn AccountView>>>>,
}

impl WryEngine {
    pub fn new(settings: Arc<crate::settings::Settings>) -> Result<Self> {
        info!("Initializing Wry/WebKitGTK engine");
        
        // Check WebKitGTK version and WebRTC support
        Self::check_webkit_version()?;
        
        Ok(Self {
            settings,
            views: Arc::new(Mutex::new(HashMap::new())),
        })
    }
    
    fn check_webkit_version() -> Result<()> {
        // TODO: Use pkg-config or webkit2gtk-4.1 API to check version
        // For now, assume it's available
        info!("WebKitGTK version check - TODO: implement proper detection");
        Ok(())
    }
}

#[async_trait]
impl Engine for WryEngine {
    async fn create_account_view(&self, account_id: &str, profile_dir: &str) -> Result<Box<dyn AccountView>> {
        info!("Creating Wry account view for: {}", account_id);
        let view = WryAccountView::new(account_id, profile_dir, self.settings.clone()).await?;
        Ok(Box::new(view))
    }
    
    fn engine_type(&self) -> EngineType {
        EngineType::Wry
    }
    
    fn version(&self) -> String {
        // TODO: Get actual WebKitGTK version
        "WebKitGTK (version detection TODO)".to_string()
    }
    
    fn supports_webrtc(&self) -> bool {
        // TODO: Check at runtime via WebKit settings
        false // Conservative default until Phase 0 testing
    }
    
    fn supports_get_user_media(&self) -> bool {
        false // Conservative default
    }
    
    fn supports_get_display_media(&self) -> bool {
        false // Conservative default
    }
    
    async fn run_diagnostics(&self) -> Result<serde_json::Value> {
        Ok(serde_json::json!({
            "engine": "wry",
            "webkit_version": self.version(),
            "webrtc_supported": self.supports_webrtc(),
            "get_user_media_supported": self.supports_get_user_media(),
            "get_display_media_supported": self.supports_get_display_media(),
        }))
    }
}

/// Wry-based account view implementation
pub struct WryAccountView {
    account_id: String,
    profile_dir: PathBuf,
    settings: Arc<crate::settings::Settings>,
    state: ViewState,
    event_callback: Option<EventCallback>,
    webview: Option<tauri::WebviewWindow>,
    bounds: Option<Bounds>,
    zoom: f64,
}

impl WryAccountView {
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
        
        // Build webview with isolated profile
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
        
        // Configure WebKit settings for WhatsApp Web
        self.configure_webkit_settings(&webview)?;
        
        // Set up event handlers
        self.setup_event_handlers(&webview)?;
        
        Ok(webview)
    }
    
    fn configure_webkit_settings(&self, webview: &tauri::WebviewWindow) -> Result<()> {
        // TODO: Configure WebKit settings via wry API
        // - Enable WebRTC if available
        // - Set user agent
        // - Disable unnecessary features
        // - Set up permission handler
        Ok(())
    }
    
    fn setup_event_handlers(&self, webview: &tauri::WebviewWindow) -> Result<()> {
        // TODO: Set up WebKitGTK signal handlers for:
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
impl AccountView for WryAccountView {
    async fn create(&mut self, account_id: &str, profile_dir: &str) -> Result<()> {
        self.account_id = account_id.to_string();
        self.profile_dir = PathBuf::from(profile_dir);
        std::fs::create_dir_all(&self.profile_dir)?;
        self.state = ViewState::Warm;
        Ok(())
    }
    
    async fn show(&mut self) -> Result<()> {
        if self.webview.is_none() {
            // Need app handle - this will be set during setup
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
        // Scripts run before page load - use WebKit user content manager
        // TODO: Implement via wry's initialization script API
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
        self.state = ViewState::Cold;
        Ok(())
    }
    
    async fn snapshot(&mut self) -> Result<Vec<u8>> {
        // TODO: Capture webview to image for overlay technique
        Ok(Vec::new())
    }
    
    async fn respond_permission(&mut self, callback_id: u64, allowed: bool) -> Result<()> {
        // TODO: Respond to WebKit permission request
        Ok(())
    }
    
    async fn respond_file_chooser(&mut self, callback_id: u64, files: Vec<String>) -> Result<()> {
        // TODO: Respond to WebKit file chooser request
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
        // TODO: Return GTK widget pointer for GtkStack integration
        None
    }
}

impl std::fmt::Debug for WryAccountView {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WryAccountView")
            .field("account_id", &self.account_id)
            .field("state", &self.state)
            .finish()
    }
}

impl std::fmt::Debug for WryEngine {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WryEngine")
            .field("engine_type", &EngineType::Wry)
            .finish()
    }
}