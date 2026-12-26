//! Engine abstraction for account webviews.
//!
//! An `Engine` creates isolated `AccountView`s, one per WhatsApp account. On this
//! build the only engine is CEF (Chromium); the WebKitGTK engine is documented in
//! `docs/PHASE0_VERDICT.md` as unusable because WebRTC is compiled out of the
//! system WebKitGTK.

use std::fmt::Debug;
use std::sync::Arc;

use async_trait::async_trait;
use serde::{Deserialize, Serialize};

pub mod cef;

/// Type of web engine.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EngineType {
    Wry,
    Cef,
}

impl Default for EngineType {
    fn default() -> Self {
        // CEF is the only engine that ships: see docs/PHASE0_VERDICT.md.
        Self::Cef
    }
}

/// Bounds for webview positioning, in logical pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bounds {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

/// Permission type requested by web content.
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

/// Account view state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ViewState {
    Cold,
    Warm,
    Active,
    Hibernated,
}

/// Events emitted by account views.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum AccountViewEvent {
    TitleChanged(String),
    ConsoleMessage(String),
    LoadStarted,
    LoadFinished(bool),
    Crash,
    DownloadStarted {
        file_name: String,
        destination: String,
    },
    DownloadFinished {
        file_name: String,
        path: Option<String>,
        success: bool,
    },
}

/// Callback for account view events.
///
/// An `Arc` so the same callback can be shared with the `'static` CEF builder
/// closures (console-message sink) and the title-poll task, all of which must be
/// `Send + Sync + 'static`.
pub type EventCallback = Arc<dyn Fn(AccountViewEvent) + Send + Sync>;

/// Trait for account webview engines.
///
/// Implementations own the native browser for a single account. All methods take
/// `&mut self` because the native handles they drive are not `Sync`; the owning
/// `AccountManager` serialises access through a `RwLock`. The trait object is
/// `Send + Sync` so it can be stored in the shared `AccountManager` map and
/// moved across `tokio::spawn` tasks.
#[async_trait]
pub trait AccountView: Send + Sync + Debug {
    /// Create the native view, loading `url` into an isolated profile.
    async fn create(&mut self, account_id: &str, profile_dir: &str) -> anyhow::Result<()>;

    async fn show(&mut self) -> anyhow::Result<()>;
    async fn hide(&mut self) -> anyhow::Result<()>;

    /// Set bounds (position and size) in logical pixels.
    async fn set_bounds(&mut self, bounds: Bounds) -> anyhow::Result<()>;

    async fn set_zoom(&mut self, zoom: f64) -> anyhow::Result<()>;
    async fn get_zoom(&mut self) -> anyhow::Result<f64>;

    async fn navigate(&mut self, url: &str) -> anyhow::Result<()>;
    async fn reload(&mut self) -> anyhow::Result<()>;

    /// Evaluate JavaScript, returning the JSON-stringified result if available.
    async fn eval_js(&mut self, js: &str) -> anyhow::Result<Option<String>>;

    /// Inject CSS into the page.
    async fn inject_css(&mut self, css: &str) -> anyhow::Result<()>;

    fn set_event_callback(&mut self, callback: EventCallback);
    fn state(&self) -> ViewState;

    async fn destroy(&mut self) -> anyhow::Result<()>;
}

/// Engine factory trait.
#[async_trait]
pub trait Engine: Send + Sync + Debug {
    /// Create a new account view bound to an isolated profile directory.
    async fn create_account_view(
        &self,
        account_id: &str,
        profile_dir: &str,
    ) -> anyhow::Result<Box<dyn AccountView>>;

    fn engine_type(&self) -> EngineType;
    fn version(&self) -> String;

    fn supports_webrtc(&self) -> bool;
    fn supports_get_user_media(&self) -> bool;
    fn supports_get_display_media(&self) -> bool;

    async fn run_diagnostics(&self) -> anyhow::Result<serde_json::Value>;
}

/// Engine capabilities snapshot.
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
            hardware_acceleration: true,
            multi_process: true,
        }
    }
}