//! CEF (Chromium) engine implementation.
//!
//! Each account is an isolated Chromium profile. Tauri's CEF runtime maps a
//! per-webview `data_store_identifier` (a 16-byte value) to its own request
//! context cache path, so cookies / localStorage / IndexedDB for one account can
//! never be read by another. The same identifier always maps to the same on-disk
//! profile across runs, which is what gives us persistent WhatsApp sessions.
//!
//! # Embedding model (child webviews)
//!
//! Each account is a **child webview attached to the main app window** via
//! `Window::add_child` (the `unstable` Tauri API), positioned at the content-area
//! rect the React shell reports through `set_view_bounds`. Because the webview is
//! a child of the main window — not a separate top-level window — this works on
//! **Wayland** (where clients cannot position their own top-level windows) and
//! yields a single window with a single title bar. Bounds are relative to the
//! parent window's client area, so no screen-coordinate conversion is needed.

use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use tauri::{PhysicalPosition, PhysicalSize, Manager, Position, Rect, Size, Webview, WebviewUrl};
use tauri_runtime_cef::{
    CefRuntime, ConsoleMessage, RuntimeStyle, WebviewBuilderCefExt,
};
use tracing::{debug, warn};

use crate::engine::{
    AccountView, AccountViewEvent, Bounds, Engine, EngineType, EventCallback, ViewState,
};

#[cfg(target_os = "windows")]
pub const CHROME_USER_AGENT: &str =
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36";

#[cfg(not(target_os = "windows"))]
pub const CHROME_USER_AGENT: &str =
    "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36";

#[cfg(target_os = "windows")]
const CHROME_APP_VERSION: &str =
    "5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36";

#[cfg(not(target_os = "windows"))]
const CHROME_APP_VERSION: &str =
    "5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36";

const WHATSAPP_URL: &str = "https://web.whatsapp.com/";

/// How often (ms) to pulse an account's title check and keep-alive.
const TITLE_POLL_INTERVAL_MS: u64 = 3000;

/// CEF/Chromium version this binary is built against. The `cef` crate version is
/// `<cef_api>+<chromium>` (e.g. `154.5.0+154.0.34`), pinned in Cargo.toml.
const CEF_CHROMIUM_VERSION: &str = "154.0.34";

/// Convert our `Bounds` into a Tauri `Rect` (physical, relative to the parent
/// window's client area).
fn to_rect(b: Bounds) -> Rect {
    Rect {
        position: Position::Physical(PhysicalPosition::from((b.x, b.y))),
        size: Size::Physical(PhysicalSize::from((b.width, b.height))),
    }
}

/// Resolve the target downloads folder using active settings if available, or
/// the OS Downloads folder. Uses `try_read` to never block the CEF UI thread.
fn resolve_downloads_dir(app: &tauri::AppHandle<CefRuntime>) -> std::path::PathBuf {
    if let Some(settings_lock) =
        app.try_state::<Arc<tokio::sync::RwLock<crate::settings::Settings>>>()
    {
        if let Ok(settings) = settings_lock.try_read() {
            return settings.downloads_dir();
        }
    }
    crate::settings::default_downloads_dir()
}

/// Sanitize a suggested download filename for safe filesystem storage on Windows and POSIX.
fn sanitize_filename(suggested: &std::path::Path) -> String {
    let raw = suggested
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();

    let cleaned: String = raw
        .chars()
        .map(|c| match c {
            '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*' => '_',
            c if c.is_control() => '_',
            c => c,
        })
        .collect();

    let trimmed = cleaned.trim().trim_end_matches(|c| c == '.' || c == ' ');
    if trimmed.is_empty() || trimmed == "." || trimmed == ".." {
        "download".to_string()
    } else {
        trimmed.to_string()
    }
}

/// Pick a non-colliding file path in `dir` for `file_name` (appending ` (1)`, ` (2)`, etc.).
fn unique_download_path(dir: &std::path::Path, file_name: &str) -> std::path::PathBuf {
    let candidate = dir.join(file_name);
    if !candidate.exists() {
        return candidate;
    }

    let path = std::path::Path::new(file_name);
    let stem = path
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "download".to_string());
    let ext = path.extension().map(|e| e.to_string_lossy().into_owned());

    for i in 1..=999u32 {
        let name = match &ext {
            Some(e) if !e.is_empty() => format!("{} ({}).{}", stem, i, e),
            _ => format!("{} ({})", stem, i),
        };
        let next = dir.join(name);
        if !next.exists() {
            return next;
        }
    }

    let ts = chrono::Utc::now().timestamp_millis();
    let fallback = match &ext {
        Some(e) if !e.is_empty() => format!("{}-{}.{}", stem, ts, e),
        _ => format!("{}-{}", stem, ts),
    };
    dir.join(fallback)
}

/// CEF engine. Holds the `AppHandle` needed to spawn per-account child webviews.
#[derive(Debug)]
pub struct CefEngine {
    app: tauri::AppHandle<CefRuntime>,
}

impl CefEngine {
    pub fn new(app: tauri::AppHandle<CefRuntime>) -> anyhow::Result<Self> {
        Ok(Self { app })
    }

    /// Derive a stable 16-byte data-store identifier from an account id.
    ///
    /// The account id is a UUID string; we hash it so any id (UUID or not) maps
    /// to a stable, distinct Chromium profile directory.
    fn store_id_for(account_id: &str) -> [u8; 16] {
        use std::collections::hash_map::DefaultHasher;
        use std::hash::{Hash, Hasher};

        let mut h1 = DefaultHasher::new();
        (account_id, 0u8).hash(&mut h1);
        let a = h1.finish().to_be_bytes();

        let mut h2 = DefaultHasher::new();
        (account_id, 1u8).hash(&mut h2);
        let b = h2.finish().to_be_bytes();

        let mut id = [0u8; 16];
        id[..8].copy_from_slice(&a);
        id[8..].copy_from_slice(&b);
        id
    }
}

#[async_trait]
impl Engine for CefEngine {
    async fn create_account_view(
        &self,
        account_id: &str,
        profile_dir: &str,
    ) -> anyhow::Result<Box<dyn AccountView>> {
        std::fs::create_dir_all(profile_dir)?;
        let store_id = Self::store_id_for(account_id);
        Ok(Box::new(CefAccountView::new(
            self.app.clone(),
            account_id.to_string(),
            profile_dir.to_string(),
            store_id,
        )))
    }

    fn engine_type(&self) -> EngineType {
        EngineType::Cef
    }

    fn version(&self) -> String {
        format!("CEF/Chromium {}", CEF_CHROMIUM_VERSION)
    }

    fn supports_webrtc(&self) -> bool {
        true
    }

    fn supports_get_user_media(&self) -> bool {
        true
    }

    fn supports_get_display_media(&self) -> bool {
        true
    }

    async fn run_diagnostics(&self) -> anyhow::Result<serde_json::Value> {
        Ok(serde_json::json!({
            "engine": "cef",
            "version": self.version(),
            "webrtc_supported": self.supports_webrtc(),
            "get_user_media_supported": self.supports_get_user_media(),
            "get_display_media_supported": self.supports_get_display_media(),
        }))
    }
}

/// A single account's isolated Chromium view, embedded as a child webview of the
/// main app window.
pub struct CefAccountView {
    app: tauri::AppHandle<CefRuntime>,
    account_id: String,
    profile_dir: String,
    store_id: [u8; 16],
    webview: Arc<Mutex<Option<Webview<CefRuntime>>>>,
    state: ViewState,
    zoom: f64,
    /// Last content-area rect requested by the shell. `None` until the shell
    /// reports one; a sensible default is used until then.
    bounds: Option<Bounds>,
    event_callback: Option<EventCallback>,
}

impl std::fmt::Debug for CefAccountView {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CefAccountView")
            .field("account_id", &self.account_id)
            .field("profile_dir", &self.profile_dir)
            .field("state", &self.state)
            .field("zoom", &self.zoom)
            .field("bounds", &self.bounds)
            .finish_non_exhaustive()
    }
}

impl CefAccountView {
    fn new(
        app: tauri::AppHandle<CefRuntime>,
        account_id: String,
        profile_dir: String,
        store_id: [u8; 16],
    ) -> Self {
        Self {
            app,
            account_id,
            profile_dir,
            store_id,
            webview: Arc::new(Mutex::new(None)),
            state: ViewState::Cold,
            zoom: 1.0,
            bounds: None,
            event_callback: None,
        }
    }

    /// Initial content-area rect used when creating the child webview (starts hidden).
    fn initial_bounds(&self) -> Bounds {
        self.bounds.unwrap_or(Bounds {
            x: 0,
            y: 0,
            width: 1,
            height: 1,
        })
    }

    /// Emit an event to the registered callback, if any.
    fn emit(&self, event: AccountViewEvent) {
        if let Some(cb) = &self.event_callback {
            cb(event);
        }
    }

    /// Build the underlying CEF child webview attached to the main window.
    ///
    /// `Window::add_child` creates a child webview rendered inside the parent
    /// window at the given bounds. This is the Wayland-compatible embedding path.
    fn build_webview(&self) -> anyhow::Result<Webview<CefRuntime>> {
        let window = self
            .app
            .get_window("main")
            .ok_or_else(|| anyhow::anyhow!("main window not found"))?;

        let label = format!("account-{}", self.account_id);
        let url: tauri::Url = WHATSAPP_URL
            .parse()
            .expect("WHATSAPP_URL is a valid URL");
        let store_id = self.store_id;
        let rect = to_rect(self.initial_bounds());

        // Console messages and download events forward to the account's event callback.
        // `EventCallback` is an `Arc`, so the `'static` builder closures can own cheap clones.
        let console_cb = self.event_callback.clone();
        let load_cb = self.event_callback.clone();
        let download_cb = self.event_callback.clone();
        let app_for_download = self.app.clone();

        let init_script = format!(r#"
(function() {{
  try {{
    Object.defineProperty(navigator, 'userAgent', {{
      get: () => '{ua}',
      configurable: true
    }});
    Object.defineProperty(navigator, 'appVersion', {{
      get: () => '{app_ver}',
      configurable: true
    }});
  }} catch(e) {{}}

  let lastTitle = '';
  function checkTitle() {{
    try {{
      const t = document.title;
      if (t && t !== lastTitle) {{
        lastTitle = t;
        console.log('__ARWM_TITLE__:' + t);
      }}
    }} catch(e) {{}}
  }}

  setInterval(checkTitle, 1000);
  window.addEventListener('DOMContentLoaded', () => {{
    checkTitle();
    const titleEl = document.querySelector('title');
    if (titleEl) {{
      new MutationObserver(checkTitle).observe(titleEl, {{ childList: true, characterData: true, subtree: true }});
    }}
  }});

  // Keep-alive heartbeat: prevents background WebSocket drop during idle
  setInterval(function() {{
    try {{
      if (window.dispatchEvent) {{
        window.dispatchEvent(new CustomEvent('arwm_idle_ping'));
      }}
    }} catch(e) {{}}
  }}, 5000);

  window.addEventListener('load', checkTitle);
  window.addEventListener('focus', checkTitle);
  document.addEventListener('visibilitychange', () => {{
    if (document.visibilityState === 'visible') {{
      checkTitle();
    }}
  }});
}})();
"#, ua = CHROME_USER_AGENT, app_ver = CHROME_APP_VERSION);

        let relative_profile = format!("account-{}", self.account_id);
        tracing::info!(
            "Creating isolated CEF child webview for account '{}' with profile directory '{}'",
            self.account_id,
            relative_profile
        );

        let builder = Webview::builder(label, WebviewUrl::External(url))
            .data_directory(std::path::PathBuf::from(&relative_profile))
            .data_store_identifier(store_id)
            .bounds(rect)
            .user_agent(CHROME_USER_AGENT)
            .initialization_script(init_script)
            // Alloy style is lighter than Chrome and avoids Chrome UI chrome we
            // do not want in an embedded account view.
            .browser_runtime_style(RuntimeStyle::Alloy)
            .on_page_load(move |_wv, payload| {
                if let tauri::webview::PageLoadEvent::Finished = payload.event() {
                    if let Some(cb) = &load_cb {
                        cb(AccountViewEvent::LoadFinished(true));
                    }
                }
            })
            .on_console_message(move |msg: ConsoleMessage| {
                if msg.message.starts_with("__ARWM_TITLE__:") {
                    let title = msg.message["__ARWM_TITLE__:".len()..].to_string();
                    if let Some(cb) = &console_cb {
                        cb(AccountViewEvent::TitleChanged(title));
                        cb(AccountViewEvent::LoadFinished(true));
                    }
                } else if msg.message == "__ARWM_BLANK_RECOVERY__" {
                    tracing::warn!("Recovering blank WhatsApp Web webview via reload for account");
                } else if let Some(cb) = &console_cb {
                    cb(AccountViewEvent::ConsoleMessage(msg.message));
                }
            })
            .on_download(move |_wv, event| {
                match event {
                    tauri::webview::DownloadEvent::Requested { url: _, destination } => {
                        let downloads_dir = resolve_downloads_dir(&app_for_download);
                        if let Err(err) = std::fs::create_dir_all(&downloads_dir) {
                            tracing::error!(
                                "Failed to create downloads directory {:?}: {}",
                                downloads_dir,
                                err
                            );
                            return false;
                        }
                        let file_name = sanitize_filename(destination);
                        let target = unique_download_path(&downloads_dir, &file_name);
                        let resolved_name = target
                            .file_name()
                            .map(|n| n.to_string_lossy().into_owned())
                            .unwrap_or(file_name);
                        *destination = target.clone();
                        if let Some(cb) = &download_cb {
                            cb(AccountViewEvent::DownloadStarted {
                                file_name: resolved_name,
                                destination: target.to_string_lossy().into_owned(),
                            });
                        }
                        true
                    }
                    tauri::webview::DownloadEvent::Finished { url: _, path, success } => {
                        let file_name = path
                            .as_ref()
                            .and_then(|p| p.file_name())
                            .map(|n| n.to_string_lossy().into_owned())
                            .unwrap_or_else(|| "file".to_string());
                        if let Some(cb) = &download_cb {
                            cb(AccountViewEvent::DownloadFinished {
                                file_name,
                                path: path.map(|p| p.to_string_lossy().into_owned()),
                                success,
                            });
                        }
                        true
                    }
                    _ => true,
                }
            });

        let webview = window.add_child(builder)?;
        // Start hidden; only the active account is shown via `show()`.
        webview.hide()?;
        Ok(webview)
    }

    /// Spawn the title-poll loop for this view (called once after `create`).
    ///
    /// Evaluates `checkTitle()` periodically using lightweight `eval` (execute_java_script).
    /// If the title changed, `checkTitle()` outputs `__ARWM_TITLE__:` to console, which is
    /// handled by `on_console_message`. This avoids allocating DevTools observers.
    fn spawn_title_poll(&self) {
        let webview_slot = self.webview.clone();

        tauri::async_runtime::spawn(async move {
            let mut interval =
                tokio::time::interval(std::time::Duration::from_millis(TITLE_POLL_INTERVAL_MS));
            interval.tick().await;

            loop {
                interval.tick().await;

                let webview = webview_slot.lock().unwrap().clone();
                let Some(wv) = webview else { break };

                if wv.eval("if (typeof checkTitle === 'function') { checkTitle(); }").is_err() {
                    break;
                }
            }
        });
    }

    /// Position + show the child webview over the shell content area, and focus it.
    fn show_inner(&self, webview: &Webview<CefRuntime>) -> anyhow::Result<()> {
        let bounds = self.bounds.unwrap_or_else(|| self.initial_bounds());
        // CRITICAL FOR LINUX/CEF: Must unhide/map the window BEFORE setting bounds,
        // so that CEF's internal `was_resized()` notification runs on a VISIBLE window.
        // If `set_bounds` runs while hidden, CEF will ignore the resize or drop the backing store,
        // resulting in a blank/white screen when unmapped.
        webview.show()?;
        webview.set_bounds(to_rect(bounds))?;
        let _ = webview.set_focus();

        #[cfg(target_os = "linux")]
        {
            raise_active_account_window();
            tauri::async_runtime::spawn(async move {
                tokio::time::sleep(std::time::Duration::from_millis(50)).await;
                raise_active_account_window();
                tokio::time::sleep(std::time::Duration::from_millis(200)).await;
                raise_active_account_window();
            });
        }

        // Wake up page / compositor and force repaint after idle/occlusion
        let _ = webview.eval(
            r#"
            (function() {
              try {
                if (document.hidden) {
                  try {
                    Object.defineProperty(document, 'hidden', { value: false, configurable: true });
                    Object.defineProperty(document, 'visibilityState', { value: 'visible', configurable: true });
                  } catch(e) {}
                  document.dispatchEvent(new Event('visibilitychange'));
                }
                window.dispatchEvent(new Event('focus'));
                window.dispatchEvent(new Event('resize'));
                if (window.requestAnimationFrame) {
                  window.requestAnimationFrame(function() {});
                }
                if (typeof checkTitle === 'function') {
                  checkTitle();
                }
              } catch(e) {}
            })();
            "#,
        );
        Ok(())
    }
}

#[async_trait]
impl AccountView for CefAccountView {
    async fn create(&mut self, account_id: &str, profile_dir: &str) -> anyhow::Result<()> {
        self.account_id = account_id.to_string();
        self.profile_dir = profile_dir.to_string();
        let webview = self.build_webview()?;
        *self.webview.lock().unwrap() = Some(webview);
        self.state = ViewState::Warm;
        self.emit(AccountViewEvent::LoadStarted);
        self.spawn_title_poll();
        debug!("Created CEF account view: {}", self.account_id);
        Ok(())
    }

    async fn show(&mut self) -> anyhow::Result<()> {
        self.state = ViewState::Active;
        let webview = self.webview.lock().unwrap().clone();
        if let Some(wv) = webview {
            self.show_inner(&wv)?;

            // Auto-recovery health check: if the webview became blank or navigated away during idle
            let account_id = self.account_id.clone();
            let wv_clone = wv.clone();
            tauri::async_runtime::spawn(async move {
                tokio::time::sleep(std::time::Duration::from_millis(600)).await;
                // If url is about:blank or empty, navigate to WhatsApp Web
                if let Ok(url) = wv_clone.url() {
                    let url_str = url.as_str();
                    if url_str == "about:blank" || url_str.is_empty() {
                        tracing::warn!(
                            "Account {} webview is on about:blank upon wake, navigating to WhatsApp Web...",
                            account_id
                        );
                        let _ = wv_clone.navigate(WHATSAPP_URL.parse().expect("valid url"));
                        return;
                    }
                }

                // Check if document has rendered content or is completely blank/broken after idle
                let _ = wv_clone.eval(
                    r#"
                    (function() {
                      try {
                        const app = document.querySelector('#app');
                        const sidePane = document.querySelector('#pane-side');
                        const qrCode = document.querySelector('[data-testid="qrcode"]');
                        const landing = document.querySelector('[data-testid="intro-title"]');
                        const startup = document.querySelector('#initial_startup');
                        const canvas = document.querySelector('canvas');
                        
                        const isHealthy = Boolean(
                          sidePane || qrCode || landing || startup || canvas || (app && app.children.length > 0)
                        );
                        
                        if (!isHealthy && window.location.href.indexOf('whatsapp.com') !== -1) {
                          console.log('__ARWM_BLANK_RECOVERY__');
                          window.location.reload();
                        }
                      } catch(e) {}
                    })();
                    "#,
                );
            });
        } else {
            warn!("show() called before create() for {}", self.account_id);
        }
        Ok(())
    }

    async fn hide(&mut self) -> anyhow::Result<()> {
        if let Some(wv) = self.webview.lock().unwrap().as_ref() {
            wv.hide()?;
            self.state = ViewState::Warm;
        }
        Ok(())
    }

    async fn set_bounds(&mut self, bounds: Bounds) -> anyhow::Result<()> {
        self.bounds = Some(bounds);
        if let Some(wv) = self.webview.lock().unwrap().as_ref() {
            if self.state == ViewState::Active {
                debug!("Showing active view on set_bounds: {}", self.account_id);
                wv.show()?;
                wv.set_bounds(to_rect(bounds))?;
                let _ = wv.set_focus();
                #[cfg(target_os = "linux")]
                raise_active_account_window();
            }
        }
        Ok(())
    }

    async fn set_zoom(&mut self, zoom: f64) -> anyhow::Result<()> {
        self.zoom = zoom.clamp(0.5, 3.0);
        if let Some(wv) = self.webview.lock().unwrap().as_ref() {
            wv.set_zoom(self.zoom)?;
        }
        Ok(())
    }

    async fn get_zoom(&mut self) -> anyhow::Result<f64> {
        Ok(self.zoom)
    }

    async fn navigate(&mut self, url: &str) -> anyhow::Result<()> {
        if let Some(wv) = self.webview.lock().unwrap().as_ref() {
            let url: tauri::Url = url.parse()?;
            wv.navigate(url)?;
        }
        Ok(())
    }

    async fn reload(&mut self) -> anyhow::Result<()> {
        if let Some(wv) = self.webview.lock().unwrap().as_ref() {
            wv.reload()?;
        }
        Ok(())
    }

    async fn eval_js(&mut self, js: &str) -> anyhow::Result<Option<String>> {
        let webview = self.webview.lock().unwrap().clone();
        let Some(wv) = webview else {
            return Ok(None);
        };

        // `eval_with_callback` takes an `Fn` callback, so use an `mpsc::Sender`
        // whose `send` borrows `&self`. Receive on a blocking thread so we never
        // block the async executor.
        let (tx, rx) = std::sync::mpsc::channel::<String>();
        wv.eval_with_callback(js.to_string(), move |result| {
            let _ = tx.send(result);
        })?;

        let value = tokio::task::spawn_blocking(move || {
            rx.recv_timeout(std::time::Duration::from_secs(5)).ok()
        })
        .await
        .ok()
        .flatten();

        Ok(value)
    }

    async fn inject_css(&mut self, css: &str) -> anyhow::Result<()> {
        let escaped = css.replace('\\', "\\\\").replace('`', "\\`");
        let js = format!(
            "(function(){{var s=document.createElement('style');s.textContent=`{}`;\
             (document.head||document.documentElement).appendChild(s);}})();",
            escaped
        );
        self.eval_js(&js).await.map(|_| ())
    }

    fn set_event_callback(&mut self, callback: EventCallback) {
        self.event_callback = Some(callback);
    }

    fn state(&self) -> ViewState {
        self.state
    }

    async fn destroy(&mut self) -> anyhow::Result<()> {
        self.state = ViewState::Cold;
        if let Some(wv) = self.webview.lock().unwrap().take() {
            let _ = wv.hide();
            let _ = wv.close();
        }
        Ok(())
    }
}

/// Linux X11 helper: Ensure the active CEF account child window is raised above
/// the main shell window in the X11 sibling stacking order, so the shell never
/// clips or obscures the WhatsApp Web view.
#[cfg(target_os = "linux")]
pub fn raise_active_account_window() {
    unsafe {
        let xlib = match x11_dl::xlib::Xlib::open() {
            Ok(x) => x,
            Err(_) => return,
        };
        let display = (xlib.XOpenDisplay)(std::ptr::null());
        if display.is_null() {
            return;
        }
        let root = (xlib.XRootWindow)(display, (xlib.XDefaultScreen)(display));

        let mut root_return = 0;
        let mut parent_return = 0;
        let mut children = std::ptr::null_mut();
        let mut nchildren = 0;

        if (xlib.XQueryTree)(display, root, &mut root_return, &mut parent_return, &mut children, &mut nchildren) != 0 {
            if !children.is_null() {
                let toplevels = std::slice::from_raw_parts(children, nchildren as usize);
                for &w in toplevels {
                    let mut name = std::ptr::null_mut();
                    if (xlib.XFetchName)(display, w, &mut name) != 0 && !name.is_null() {
                        let title = std::ffi::CStr::from_ptr(name).to_string_lossy();
                        (xlib.XFree)(name.cast());
                        if title == "AR WhatsApp Manager" {
                            raise_account_in_toplevel(&xlib, display, w);
                        }
                    }
                }
                (xlib.XFree)(children.cast());
            }
        }
        (xlib.XFlush)(display);
        (xlib.XCloseDisplay)(display);
    }
}

#[cfg(target_os = "linux")]
unsafe fn raise_account_in_toplevel(
    xlib: &x11_dl::xlib::Xlib,
    display: *mut x11_dl::xlib::Display,
    toplevel: std::os::raw::c_ulong,
) {
    let mut root = 0;
    let mut parent = 0;
    let mut children = std::ptr::null_mut();
    let mut nchildren = 0;

    if (xlib.XQueryTree)(display, toplevel, &mut root, &mut parent, &mut children, &mut nchildren) != 0 {
        if !children.is_null() {
            let container_children = std::slice::from_raw_parts(children, nchildren as usize);
            for &container in container_children {
                let mut c_root = 0;
                let mut c_parent = 0;
                let mut c_children = std::ptr::null_mut();
                let mut c_nchildren = 0;
                if (xlib.XQueryTree)(display, container, &mut c_root, &mut c_parent, &mut c_children, &mut c_nchildren) != 0 {
                    if !c_children.is_null() {
                        let subwindows = std::slice::from_raw_parts(c_children, c_nchildren as usize);
                        let mut shell_xid = None;
                        let mut account_xids = Vec::new();

                        for &sw in subwindows {
                            let mut attrs = std::mem::MaybeUninit::<x11_dl::xlib::XWindowAttributes>::uninit();
                            if (xlib.XGetWindowAttributes)(display, sw, attrs.as_mut_ptr()) != 0 {
                                let a = attrs.assume_init();
                                if a.map_state == x11_dl::xlib::IsViewable {
                                    if a.x == 0 && a.y == 0 {
                                        shell_xid = Some(sw);
                                    } else {
                                        account_xids.push(sw);
                                    }
                                }
                            }
                        }

                        if let Some(shell) = shell_xid {
                            (xlib.XLowerWindow)(display, shell);
                        }
                        for acc_xid in account_xids {
                            (xlib.XRaiseWindow)(display, acc_xid);
                        }

                        (xlib.XFree)(c_children.cast());
                    }
                }
            }
            (xlib.XFree)(children.cast());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{sanitize_filename, unique_download_path};
    use std::path::Path;

    #[test]
    fn test_sanitize_filename_handles_unsafe_and_empty() {
        assert_eq!(sanitize_filename(Path::new("report.pdf")), "report.pdf");
        assert_eq!(sanitize_filename(Path::new("foo/bar:baz?.txt")), "baz_.txt");
        assert_eq!(sanitize_filename(Path::new("file<>\"|*.png.")), "file_____.png");
        assert_eq!(sanitize_filename(Path::new("")), "download");
        assert_eq!(sanitize_filename(Path::new("..")), "download");
    }

    #[test]
    fn test_unique_download_path_avoids_collisions() {
        let dir = std::env::temp_dir().join(format!("arwm-dl-test-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();

        let first = unique_download_path(&dir, "photo.jpg");
        assert_eq!(first.file_name().unwrap().to_string_lossy(), "photo.jpg");
        std::fs::write(&first, b"a").unwrap();

        let second = unique_download_path(&dir, "photo.jpg");
        assert_eq!(second.file_name().unwrap().to_string_lossy(), "photo (1).jpg");
        std::fs::write(&second, b"b").unwrap();

        let third = unique_download_path(&dir, "photo.jpg");
        assert_eq!(third.file_name().unwrap().to_string_lossy(), "photo (2).jpg");

        let _ = std::fs::remove_dir_all(&dir);
    }
}