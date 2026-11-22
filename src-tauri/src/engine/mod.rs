//! Engine abstraction trait for account webviews

use std::fmt::Debug;
use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use anyhow::Result;

pub mod wry_gtk;
pub mod cef;

/// Type of web engine
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EngineType {
    Wry,
    Cef,
}

impl Default for EngineType {
    fn default() -> Self {
        Self::Wry
    }
}

/// Bounds for webview positioning
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bounds {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

/// Permission type requested by web content
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PermissionType {
    Microphone,
    Camera,
    Notifications,
    ClipboardRead,
    ClipboardWrite,
    DisplayCapture,
    Geolocation,
    Other,
}

/// Permission request from webview
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PermissionRequest {
    pub origin: String,
    pub permission: PermissionType,
    pub callback_id: u64,
}

/// File chooser request from webview
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileChooserRequest {
    pub mode: FileChooserMode,
    pub accept_types: Vec<String>,
    pub callback_id: u64,
}

/// File chooser mode
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FileChooserMode {
    Open,
    OpenMultiple,
    Save,
    UploadFolder,
}

/// Notification from webview
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WebNotification {
    pub title: String,
    pub body: String,
    pub icon: Option<String>,
    pub tag: Option<String>,
    pub require_interaction: bool,
}

/// Account view state
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ViewState {
    Cold,
    Warm,
    Active,
    Hibernated,
}

/// Events emitted by account views
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum AccountViewEvent {
    TitleChanged(String),
    PermissionRequested(PermissionRequest),
    FileChooserRequested(FileChooserRequest),
    NotificationRequested(WebNotification),
    Crash,
    LoadStarted,
    LoadFinished(bool),
    FaviconChanged(String),
    ConsoleMessage(String),
}

/// Callback for account view events
pub type EventCallback = Box<dyn Fn(AccountViewEvent) + Send + Sync>;

/// Trait for account webview engines
#[async_trait]
pub trait AccountView: Send + Sync + Debug {
    /// Create a new account view with isolated profile
    async fn create(&mut self, account_id: &str, profile_dir: &str) -> Result<()>;
    
    /// Show the view
    async fn show(&mut self) -> Result<()>;
    
    /// Hide the view
    async fn hide(&mut self) -> Result<()>;
    
    /// Set bounds (position and size)
    async fn set_bounds(&mut self, bounds: Bounds) -> Result<()>;
    
    /// Set zoom level (0.5 to 3.0)
    async fn set_zoom(&mut self, zoom: f64) -> Result<()>;
    
    /// Get current zoom level
    async fn get_zoom(&mut self) -> Result<f64>;
    
    /// Navigate to URL
    async fn navigate(&mut self, url: &str) -> Result<()>;
    
    /// Reload current page
    async fn reload(&mut self) -> Result<()>;
    
    /// Evaluate initialization script (runs before page load)
    async fn eval_init_script(&mut self, script: &str) -> Result<()>;
    
    /// Set event callback
    fn set_event_callback(&mut self, callback: EventCallback);
    
    /// Get current view state
    fn state(&self) -> ViewState;
    
    /// Destroy the view and cleanup resources
    async fn destroy(&mut self) -> Result<()>;
    
    /// Snapshot the view to an image (for overlay technique)
    async fn snapshot(&mut self) -> Result<Vec<u8>>;
    
    /// Respond to permission request
    async fn respond_permission(&mut self, callback_id: u64, allowed: bool) -> Result<()>;
    
    /// Respond to file chooser request
    async fn respond_file_chooser(&mut self, callback_id: u64, files: Vec<String>) -> Result<()>;
    
    /// Inject CSS into the view
    async fn inject_css(&mut self, css: &str) -> Result<()>;
    
    /// Execute JavaScript in the view
    async fn eval_js(&mut self, js: &str) -> Result<Option<String>>;
    
    /// Get the native widget handle (for GTK stacking)
    fn native_handle(&self) -> Option<*mut std::ffi::c_void>;
}

/// Engine factory trait
#[async_trait]
pub trait Engine: Send + Sync + Debug {
    /// Create a new account view
    async fn create_account_view(&self, account_id: &str, profile_dir: &str) -> Result<Box<dyn AccountView>>;
    
    /// Get engine type
    fn engine_type(&self) -> EngineType;
    
    /// Get engine version string
    fn version(&self) -> String;
    
    /// Check if WebRTC is supported
    fn supports_webrtc(&self) -> bool;
    
    /// Check if getUserMedia is supported
    fn supports_get_user_media(&self) -> bool;
    
    /// Check if getDisplayMedia is supported
    fn supports_get_display_media(&self) -> bool;
    
    /// Run engine-specific diagnostics
    async fn run_diagnostics(&self) -> Result<serde_json::Value>;
}

/// Engine capabilities
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EngineCapabilities {
    pub engine_type: EngineType,
    pub version: String,
    pub webrtc: bool,
    pub get_user_media: bool,
    pub get_display_media: bool,
    pub hardware_acceleration: bool,
    pub multi_process: bool,
}

impl EngineCapabilities {
    pub fn from_engine(engine: &dyn Engine) -> Self {
        Self {
            engine_type: engine.engine_type(),
            version: engine.version(),
            webrtc: engine.supports_webrtc(),
            get_user_media: engine.supports_get_user_media(),
            get_display_media: engine.supports_get_display_media(),
            hardware_acceleration: true, // TODO: detect
            multi_process: true, // TODO: detect
        }
    }
}