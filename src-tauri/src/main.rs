//! AR WhatsApp Manager - Main entry point (CEF / Tauri 3).
//!
//! Phase 1a foundation: boots a Tauri 3 app on the CEF (Chromium 154) runtime,
//! verifies WebRTC is present (Phase 0 verdict), loads settings, constructs the
//! account manager and CEF engine, and opens the app shell window.
//!
//! The rich desktop-integration modules (share / dbus / notifications / badge /
//! diagnostics) are kept on disk as reference and wired back in as their phases
//! land; they are intentionally not part of this compiling foundation yet.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::sync::Arc;

use tauri::Manager;
use tauri_runtime_cef::{Cef, CefRuntime, SandboxPolicy, WebviewWindowBuilderCefExt};

mod accounts;
mod commands;
mod deep_link;
mod engine;
mod settings;

use accounts::AccountManager;
use engine::cef::CefEngine;
use engine::{Engine, EngineType};
use settings::Settings;
#[cfg(target_os = "linux")]
use x11_dl::xlib;

/// Application state shared with Tauri commands.
#[derive(Clone)]
pub struct AppState {
    pub account_manager: Arc<AccountManager>,
    pub engine: Arc<dyn Engine>,
    pub settings: Arc<tokio::sync::RwLock<Settings>>,
}

#[cfg(target_os = "windows")]
pub const CHROME_USER_AGENT: &str =
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36";

#[cfg(not(target_os = "windows"))]
pub const CHROME_USER_AGENT: &str =
    "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36";

/// Result alias used by the IPC command surface (errors serialize to a String
/// for the frontend).
pub type Result<T, E = String> = std::result::Result<T, E>;

#[tauri_runtime_cef::cef_entry_point]
fn main() {
    // Initialize logging.
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    tracing::info!("Starting AR WhatsApp Manager (CEF runtime)");

    // Forward deep-link invocations (or duplicate launches) to an already-running instance.
    let initial_deep_link = deep_link::extract_deep_link_from_args(std::env::args());
    if !std::env::args().any(|a| a.starts_with("--type="))
        && deep_link::try_forward_to_running_instance(initial_deep_link.as_deref())
    {
        return;
    }

    // Clean up stale Chromium singleton locks before CEF initializes.
    cleanup_stale_singleton_locks();

    // Load settings before we build the app so the engine type is known.
    let settings = Arc::new(
        tokio::sync::RwLock::new(Settings::load().expect("failed to load settings")),
    );
    let engine_type = settings.blocking_read().engine_type();
    tracing::info!("Configured engine: {:?}", engine_type);

    if engine_type != EngineType::Cef {
        tracing::warn!(
            "Settings request a non-CEF engine ({:?}); this build only ships the \
             CEF engine (Phase 0: WebKitGTK has WebRTC compiled out). Falling back to CEF.",
            engine_type
        );
    }

    // Probe only: disable the Chromium sandbox. This host has no setuid
    // chrome-sandbox helper. The shipped app will use `SandboxPolicy::Auto` and
    // package the setuid helper; see docs/decisions.md.
    let cef = Cef::default()
        .allow_chromium_command_line_args(true)
        .sandbox(SandboxPolicy::Disabled)
        .user_agent(CHROME_USER_AGENT)
        .autoplay(tauri_runtime_cef::AutoplayPolicy::NoUserGestureRequired)
        .component_updates(false)
        .disable_features([
            "ProfileErrorDialog",
            "CalculateNativeWinOcclusion",
            "IntensiveWakeUpThrottling",
            "FreezeBackgroundTabs",
            "HighEfficiencyModeAvailable",
            "AutomaticTabDiscarding",
            "MemorySaverModePolicy",
        ])
        .command_line_arg("no-profile-error-dialog", None::<String>)
        .command_line_arg("disable-background-timer-throttling", None::<String>)
        .command_line_arg("disable-backgrounding-occluded-windows", None::<String>)
        .command_line_arg("disable-renderer-backgrounding", None::<String>)
        .command_line_arg("disable-backing-store-limit", None::<String>)
        .command_line_arg("disable-hang-monitor", None::<String>);

    tauri::Builder::<CefRuntime>::new()
        .runtime(cef)
        .manage(settings)
        .on_web_content_process_terminate(|webview, termination| {
            tracing::warn!(
                "Webview '{}' content process terminated: {:?}",
                webview.label(),
                termination
            );
            if webview.label().starts_with("account-") {
                tracing::info!("Auto-reloading terminated account webview '{}'", webview.label());
                let _ = webview.reload();
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::list_accounts,
            commands::get_active_account,
            commands::create_account,
            commands::update_account,
            commands::delete_account,
            commands::reorder_accounts,
            commands::set_active_account,
            commands::navigate,
            commands::reload,
            commands::set_zoom,
            commands::get_zoom,
            commands::set_view_bounds,
            commands::set_webviews_hidden,
            commands::engine_capabilities,
            commands::engine_diagnostics,
            commands::get_settings,
            commands::update_settings,
            commands::reset_settings,
            commands::get_system_theme,
            commands::set_app_lock,
            commands::remove_app_lock,
            commands::open_data_folder,
            commands::reveal_in_folder,
            commands::is_protocol_handler_registered,
            commands::register_protocol_handler,
            commands::window_minimize,
            commands::window_toggle_maximize,
            commands::window_close,
            commands::window_start_dragging,
            commands::window_start_resize_dragging,
        ])
        .setup(move |app| {
            // The CEF engine needs the AppHandle to create per-account webviews,
            // so it (and everything that owns views) is built here, not before
            // the Builder. This is the key structural change from the old
            // Tauri-2 design that built managers up front.
            let handle = app.handle().clone();

            let settings: Arc<tokio::sync::RwLock<Settings>> =
                app.state::<Arc<tokio::sync::RwLock<Settings>>>().inner().clone();

            let engine: Arc<dyn Engine> =
                Arc::new(CefEngine::new(handle.clone())?);

            let account_manager = Arc::new(AccountManager::with_app(
                settings.clone(),
                engine.clone(),
                Some(handle.clone()),
            )?);

            let app_state = AppState {
                account_manager: account_manager.clone(),
                engine: engine.clone(),
                settings: settings.clone(),
            };
            app.manage(app_state);

            tracing::info!(
                "Engine ready: {:?} (webrtc={}, gum={}, gdm={})",
                engine.engine_type(),
                engine.supports_webrtc(),
                engine.supports_get_user_media(),
                engine.supports_get_display_media()
            );

            let icon_bytes = include_bytes!("../icons/icon.png");
            let icon = tauri::image::Image::from_bytes(icon_bytes).expect("valid window icon");

            let is_system_dark = crate::settings::detect_system_theme() == "dark";
            let initial_theme = if is_system_dark {
                tauri::Theme::Dark
            } else {
                tauri::Theme::Light
            };

            // Open the app shell window (loads the embedded frontend).
            let shell = tauri::WebviewWindowBuilder::new(
                app,
                "main",
                tauri::WebviewUrl::App("index.html".into()),
            )
            .title("AR WhatsApp Manager")
            .theme(Some(initial_theme))
            .icon(icon)?
            .decorations(false)
            .resizable(true)
            .window_classname("ar-whatsapp-manager")
            .inner_size(1200.0, 800.0)
            .min_inner_size(360.0, 500.0)
            .on_console_message(|msg: tauri_runtime_cef::ConsoleMessage| {
                tracing::debug!(
                    target: "shell-console",
                    "[{:?}] {}",
                    msg.level,
                    msg.message
                );
            })
            .build()?;

            #[cfg(target_os = "linux")]
            configure_x11_window_properties("AR WhatsApp Manager", "ar-whatsapp-manager", icon_bytes);

            #[cfg(target_os = "linux")]
            tauri::async_runtime::spawn(async move {
                tokio::time::sleep(std::time::Duration::from_millis(500)).await;
                configure_x11_window_properties("AR WhatsApp Manager", "ar-whatsapp-manager", icon_bytes);
                tokio::time::sleep(std::time::Duration::from_millis(1500)).await;
                configure_x11_window_properties("AR WhatsApp Manager", "ar-whatsapp-manager", icon_bytes);
            });

            let account_mgr_for_close = account_manager.clone();
            let app_handle_for_close = app.handle().clone();
            shell.on_window_event(move |event| {
                if let tauri::WindowEvent::CloseRequested { .. } | tauri::WindowEvent::Destroyed = event {
                    tracing::info!("Main window closing, destroying account views and exiting");
                    let mgr = account_mgr_for_close.clone();
                    let handle = app_handle_for_close.clone();
                    tauri::async_runtime::spawn(async move {
                        let _ = mgr.destroy_all().await;
                        handle.exit(0);
                    });
                }
            });

            // Diagnostic: log the shell window's position/size so we can compare
            // it against the CEF child webviews' absolute X11 coords.
            if let Some(w) = app.get_window("main") {
                tracing::info!(
                    "main window: outer_position={:?} inner_size={:?} scale={:?}",
                    w.outer_position().ok(),
                    w.inner_size().ok(),
                    w.scale_factor()
                );
            }

            // Clean up any leftover "Profile error occurred" CEF dialog windows
            // from a previous run (they are top-level X11 windows parented to root).
            #[cfg(target_os = "linux")]
            cleanup_profile_error_windows();

            // Register whatsapp:// and wa:// URL protocol handlers on Windows if missing
            // or already owned by this app.
            if let Err(err) = deep_link::ensure_protocol_registered(false) {
                tracing::warn!("Failed to ensure protocol registration: {}", err);
            }

            if let Some(url) = initial_deep_link.clone() {
                account_manager.set_pending_deep_link(url);
            }

            // Restore previously saved accounts (creates isolated CEF views).
            account_manager.restore_accounts()?;

            // Listen for subsequent browser/CLI launches via single-instance IPC.
            deep_link::spawn_instance_listener(handle.clone(), account_manager.clone());

            // Phase 1b verification: prove each account renders as a CHILD
            // webview of the single shell window (one window, one titlebar),
            // not as a separate top-level window. Wayland clients cannot
            // position their own top-level windows, so child webviews are the
            // only cross-account embedding strategy that works here.
            //
            // `restore_accounts` spawns the view creation asynchronously, so we
            // count on a short delay (after the child webviews have attached)
            // rather than synchronously here.
            let verify_handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                tokio::time::sleep(std::time::Duration::from_secs(3)).await;
                let windows = verify_handle.windows();
                let webviews = verify_handle.webviews();
                let main_window = verify_handle.get_window("main");
                let main_child_webviews: Vec<String> = main_window
                    .as_ref()
                    .map(|w| w.webviews().iter().map(|wv| wv.label().to_string()).collect())
                    .unwrap_or_default();
                tracing::info!(
                    "Phase 1b: {} window(s) {:?}, {} global webview(s) {:?}; main window has {} child webview(s) {:?}",
                    windows.len(),
                    windows.keys().collect::<Vec<_>>(),
                    webviews.len(),
                    webviews.keys().collect::<Vec<_>>(),
                    main_child_webviews.len(),
                    main_child_webviews
                );
            });

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running Tauri application");
}

#[cfg(target_os = "linux")]
fn cleanup_profile_error_windows() {
    use std::ffi::CString;
    use std::os::raw::c_ulong;
    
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

        // Walk the X11 tree and find windows named "Profile error occurred"
        // with class "mutter-x11-frames", then destroy them.
        unsafe fn walk(xlib: &x11_dl::xlib::Xlib, display: *mut xlib::Display, window: c_ulong) {
            let mut root = 0;
            let mut parent = 0;
            let mut children = std::ptr::null_mut();
            let mut count = 0;
            if (xlib.XQueryTree)(display, window, &mut root, &mut parent, &mut children, &mut count) == 0 {
                return;
            }
            for i in 0..count as usize {
                let child = *children.add(i);
                // Get window name
                let mut name_ptr = std::ptr::null_mut();
                if (xlib.XFetchName)(display, child, &mut name_ptr) != 0 && !name_ptr.is_null() {
                    let name = CString::from_raw(name_ptr).to_string_lossy().to_string();
                    if name == "Profile error occurred" {
                        // Get class hint
                        let mut hint: xlib::XClassHint = std::mem::zeroed();
                        if (xlib.XGetClassHint)(display, child, &mut hint) != 0 {
                            let class_name = if !hint.res_class.is_null() {
                                CString::from_raw(hint.res_class).to_string_lossy().to_string()
                            } else {
                                String::new()
                            };
                            if class_name == "mutter-x11-frames" {
                                tracing::info!("Closing leftover CEF profile error dialog: 0x{:X}", child);
                                (xlib.XDestroyWindow)(display, child);
                            }
                        }
                    }
                }
                walk(xlib, display, child);
            }
            if !children.is_null() {
                (xlib.XFree)(children.cast());
            }
        }

        walk(&xlib, display, root);
        (xlib.XFlush)(display);
        (xlib.XCloseDisplay)(display);
    }
}

#[cfg(target_os = "linux")]
fn cleanup_stale_singleton_locks() {
    let mut check_dirs = Vec::new();
    if let Some(base) = directories::BaseDirs::new() {
        check_dirs.push(base.cache_dir().join("io.github.arwhatsappmanager").join("cef"));
    }
    if let Ok(home) = std::env::var("HOME") {
        check_dirs.push(
            std::path::PathBuf::from(home)
                .join(".cache")
                .join("io.github.arwhatsappmanager")
                .join("cef"),
        );
    }

    for dir in check_dirs {
        let lock_path = dir.join("SingletonLock");
        if let Ok(target) = std::fs::read_link(&lock_path) {
            let target_str = target.to_string_lossy();
            if let Some(pid_str) = target_str.split('-').last() {
                if let Ok(pid) = pid_str.parse::<i32>() {
                    let proc_path = format!("/proc/{}", pid);
                    if !std::path::Path::new(&proc_path).exists() {
                        tracing::info!(
                            "Cleaning up stale CEF lock files for dead PID {} in {:?}",
                            pid,
                            dir
                        );
                        let _ = std::fs::remove_file(&lock_path);
                        let _ = std::fs::remove_file(dir.join("SingletonCookie"));
                        let _ = std::fs::remove_file(dir.join("SingletonSocket"));
                    }
                }
            }
        }
    }
}

#[cfg(not(target_os = "linux"))]
fn cleanup_stale_singleton_locks() {}

#[cfg(target_os = "linux")]
fn configure_x11_window_properties(window_name: &str, app_id: &str, icon_png_bytes: &[u8]) {
    use std::ffi::CString;
    use std::os::raw::c_ulong;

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

        // Format of _NET_WM_ICON is [width, height, ARGB... ARGB...] where each item is c_ulong (CARDINAL)
        let mut icon_data: Vec<c_ulong> = Vec::new();
        if let Ok(img) = image::load_from_memory(icon_png_bytes) {
            let rgba = img.to_rgba8();
            let (w, h) = rgba.dimensions();
            icon_data.reserve(2 + (w * h) as usize);
            icon_data.push(w as c_ulong);
            icon_data.push(h as c_ulong);
            for pixel in rgba.pixels() {
                let [r, g, b, a] = pixel.0;
                let argb = ((a as u32) << 24) | ((r as u32) << 16) | ((g as u32) << 8) | (b as u32);
                icon_data.push(argb as c_ulong);
            }
        }

        unsafe fn walk_and_set(
            xlib: &x11_dl::xlib::Xlib,
            display: *mut xlib::Display,
            window: c_ulong,
            target_name: &str,
            app_id: &str,
            icon_data: &[c_ulong],
        ) {
            let mut root = 0;
            let mut parent = 0;
            let mut children = std::ptr::null_mut();
            let mut count = 0;
            if (xlib.XQueryTree)(display, window, &mut root, &mut parent, &mut children, &mut count) == 0 {
                return;
            }
            for i in 0..count as usize {
                let child = *children.add(i);
                let mut name_ptr = std::ptr::null_mut();
                if (xlib.XFetchName)(display, child, &mut name_ptr) != 0 && !name_ptr.is_null() {
                    let name = CString::from_raw(name_ptr).to_string_lossy().to_string();
                    if name == target_name {
                        let res_name = CString::new(app_id).unwrap();
                        let res_class = CString::new(app_id).unwrap();
                        let mut hint = xlib::XClassHint {
                            res_name: res_name.into_raw(),
                            res_class: res_class.into_raw(),
                        };
                        (xlib.XSetClassHint)(display, child, &mut hint);
                        let _ = CString::from_raw(hint.res_name);
                        let _ = CString::from_raw(hint.res_class);

                        if !icon_data.is_empty() {
                            let icon_atom_name = CString::new("_NET_WM_ICON").unwrap();
                            let cardinal_atom_name = CString::new("CARDINAL").unwrap();
                            let icon_atom = (xlib.XInternAtom)(display, icon_atom_name.as_ptr(), 0);
                            let cardinal_atom = (xlib.XInternAtom)(display, cardinal_atom_name.as_ptr(), 0);
                            if icon_atom != 0 && cardinal_atom != 0 {
                                (xlib.XChangeProperty)(
                                    display,
                                    child,
                                    icon_atom,
                                    cardinal_atom,
                                    32,
                                    xlib::PropModeReplace,
                                    icon_data.as_ptr() as *const u8,
                                    icon_data.len() as i32,
                                );
                            }
                        }
                    }
                }
                walk_and_set(xlib, display, child, target_name, app_id, icon_data);
            }
            if !children.is_null() {
                (xlib.XFree)(children.cast());
            }
        }

        walk_and_set(&xlib, display, root, window_name, app_id, &icon_data);
        (xlib.XFlush)(display);
        (xlib.XCloseDisplay)(display);
    }
}