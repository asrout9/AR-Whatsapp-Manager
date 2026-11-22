//! AR WhatsApp Manager - Main entry point

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::sync::Arc;

mod accounts;
mod engine;
mod share;
mod dbus;
mod notifications;
mod settings;
mod badge;
mod diagnostics;
mod phase0_test;

use accounts::AccountManager;
use engine::{Engine, EngineType};
use settings::Settings;
use notifications::NotificationManager;
use share::ShareManager;
use dbus::DBusService;
use badge::BadgeManager;
use diagnostics::DiagnosticsManager;

#[derive(Clone)]
struct AppState {
    account_manager: Arc<AccountManager>,
    engine: Arc<dyn Engine>,
    settings: Arc<tokio::sync::RwLock<Settings>>,
    notification_manager: Arc<NotificationManager>,
    share_manager: Arc<ShareManager>,
    dbus_service: Arc<DBusService>,
    badge_manager: Arc<BadgeManager>,
    diagnostics: Arc<DiagnosticsManager>,
}

fn main() -> anyhow::Result<()> {
    // Initialize logging
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    tracing::info!("Starting AR WhatsApp Manager");

    // Load settings
    let settings = Arc::new(tokio::sync::RwLock::new(Settings::load()?));
    
    // Determine engine type from settings
    let engine_type = settings.blocking_read().engine_type();
    tracing::info!("Using engine: {:?}", engine_type);

    // Create engine instance
    let engine: Arc<dyn Engine> = match engine_type {
        EngineType::Wry => {
            #[cfg(feature = "engine-wry")]
            {
                Arc::new(engine::wry_gtk::WryEngine::new(settings.clone())?)
            }
            #[cfg(not(feature = "engine-wry"))]
            {
                anyhow::bail!("Wry engine not compiled in. Enable 'engine-wry' feature or use CEF engine.")
            }
        }
        EngineType::Cef => {
            #[cfg(feature = "engine-cef")]
            {
                Arc::new(engine::cef::CefEngine::new(settings.clone())?)
            }
            #[cfg(not(feature = "engine-cef"))]
            {
                anyhow::bail!("CEF engine not compiled in. Enable 'engine-cef' feature.")
            }
        }
    };

    // Initialize managers
    let account_manager = Arc::new(AccountManager::new(settings.clone(), engine.clone())?);
    let notification_manager = Arc::new(NotificationManager::new(settings.clone(), account_manager.clone())?);
    let share_manager = Arc::new(ShareManager::new(account_manager.clone())?);
    let dbus_service = Arc::new(DBusService::new(
        account_manager.clone(),
        share_manager.clone(),
        notification_manager.clone(),
    )?);
    let badge_manager = Arc::new(BadgeManager::new(account_manager.clone())?);
    let diagnostics = Arc::new(DiagnosticsManager::new(engine.clone(), account_manager.clone())?);

    let app_state = AppState {
        account_manager: account_manager.clone(),
        engine: engine.clone(),
        settings: settings.clone(),
        notification_manager: notification_manager.clone(),
        share_manager: share_manager.clone(),
        dbus_service: dbus_service.clone(),
        badge_manager: badge_manager.clone(),
        diagnostics: diagnostics.clone(),
    };

    // Start D-Bus service (single instance)
    let mut dbus_service_clone = (*dbus_service).clone();
    tauri::async_runtime::spawn(async move {
        if let Err(e) = dbus_service_clone.start().await {
            tracing::error!("Failed to start D-Bus service: {}", e);
        }
    });

    // Restore accounts on startup
    account_manager.restore_accounts()?;

    // Handle CLI arguments (--share, etc.)
    handle_cli_args(&app_state)?;

    // Build Tauri app
    tauri::Builder::default()
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(app_state)
        .setup(|app| {
            // Set up global shortcuts
            setup_global_shortcuts(app, &app_state)?;
            
            // Set up window event handlers
            setup_window_handlers(app, &app_state)?;
            
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            // Account management
            accounts::commands::create_account,
            accounts::commands::update_account,
            accounts::commands::delete_account,
            accounts::commands::list_accounts,
            accounts::commands::reorder_accounts,
            accounts::commands::set_active_account,
            accounts::commands::get_active_account,
            
            // Engine operations
            engine::commands::navigate,
            engine::commands::reload,
            engine::commands::set_zoom,
            engine::commands::get_zoom,
            engine::commands::eval_init_script,
            
            // Settings
            settings::commands::get_settings,
            settings::commands::update_settings,
            settings::commands::reset_settings,
            settings::commands::open_data_folder,
            
            // Share
            share::commands::stage_files,
            share::commands::stage_text,
            share::commands::clear_staged_files,
            share::commands::get_staged_files,
            share::commands::pick_account_for_share,
            share::commands::complete_share,
            
            // Notifications
            notifications::commands::get_notification_settings,
            notifications::commands::update_notification_settings,
            
            // Badge
            badge::commands::get_unread_counts,
            
            // Diagnostics
            diagnostics::commands::get_diagnostics,
            diagnostics::commands::export_logs,
            
            // App lock
            accounts::commands::verify_app_lock,
            accounts::commands::set_app_lock,
            accounts::commands::remove_app_lock,
        ])
        .run(tauri::generate_context!())
        .expect("Error running Tauri application");

    Ok(())
}

fn handle_cli_args(app_state: &AppState) -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    
    if args.len() > 1 {
        match args[1].as_str() {
            "--share" => {
                let files: Vec<String> = args[2..].iter()
                    .filter(|a| !a.starts_with("--"))
                    .cloned()
                    .collect();
                let account = args.iter()
                    .position(|a| a == "--account")
                    .and_then(|i| args.get(i + 1))
                    .cloned();
                
                if !files.is_empty() {
                    app_state.share_manager.stage_files(files, account)?;
                    app_state.dbus_service.activate()?;
                }
            }
            "--stage-text" => {
                if args.len() > 2 {
                    let text = args[2].clone();
                    let account = args.iter()
                        .position(|a| a == "--account")
                        .and_then(|i| args.get(i + 1))
                        .cloned();
                    app_state.share_manager.stage_text(text, account)?;
                    app_state.dbus_service.activate()?;
                }
            }
            "--activate" => {
                app_state.dbus_service.activate()?;
            }
            "--new-account" => {
                // TODO: Emit event to frontend to show create account dialog
            }
            _ => {}
        }
    }
    
    Ok(())
}

fn setup_global_shortcuts(app: &tauri::App, app_state: &AppState) -> anyhow::Result<()> {
    let global_shortcut = app.global_shortcut();
    
    // Ctrl+1..9 for account switching
    for i in 1..=9 {
        let shortcut = format!("Ctrl+{}", i);
        let account_manager = app_state.account_manager.clone();
        global_shortcut.on_shortcut(shortcut.clone(), move || {
            let _ = account_manager.switch_to_index(i - 1);
        })?;
    }
    
    // Ctrl+Tab / Ctrl+Shift+Tab for next/prev account
    global_shortcut.on_shortcut("Ctrl+Tab", move || {
        let _ = app_state.account_manager.switch_next();
    })?;
    
    global_shortcut.on_shortcut("Ctrl+Shift+Tab", move || {
        let _ = app_state.account_manager.switch_prev();
    })?;
    
    // Ctrl+K for quick switcher
    global_shortcut.on_shortcut("Ctrl+K", move || {
        let _ = app_state.account_manager.show_quick_switcher();
    })?;
    
    // Ctrl+=, Ctrl+-, Ctrl+0 for zoom
    global_shortcut.on_shortcut("Ctrl+=", move || {
        let _ = app_state.account_manager.zoom_in();
    })?;
    
    global_shortcut.on_shortcut("Ctrl+-", move || {
        let _ = app_state.account_manager.zoom_out();
    })?;
    
    global_shortcut.on_shortcut("Ctrl+0", move || {
        let _ = app_state.account_manager.zoom_reset();
    })?;
    
    Ok(())
}

fn setup_window_handlers(app: &tauri::App, app_state: &AppState) -> anyhow::Result<()> {
    let window = app.get_webview_window("main").unwrap();
    let account_manager = app_state.account_manager.clone();
    let settings = app_state.settings.clone();
    let notification_manager = app_state.notification_manager.clone();
    let share_manager = app_state.share_manager.clone();
    
    // Handle window close - minimize to background if enabled
    window.on_window_event(move |event| {
        if let tauri::WindowEvent::CloseRequested { api, .. } = event {
            let settings = settings.blocking_read();
            if settings.run_in_background_on_close() {
                api.prevent_close();
                let _ = window.hide();
                let _ = notification_manager.show_background_notification();
            }
        }
    });
    
    // Handle focus change for app lock blur
    window.on_window_event(move |event| {
        if let tauri::WindowEvent::Focused(focused) = event {
            let settings = settings.blocking_read();
            if !focused && settings.blur_on_unfocus() {
                let _ = account_manager.blur_all_accounts();
            }
        }
    });
    
    Ok(())
}