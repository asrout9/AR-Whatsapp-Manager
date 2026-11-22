//! D-Bus service for single-instance and system integration

use std::sync::Arc;
use anyhow::Result;
use zbus::{Connection, ConnectionBuilder, dbus_interface};
use tracing::{info, debug, error};
use crate::accounts::AccountManager;
use crate::share::ShareManager;
use crate::notifications::NotificationManager;

const DBUS_NAME: &str = "io.github.arwhatsappmanager";
const DBUS_PATH: &str = "/io/github/arwhatsappmanager";

pub struct DBusService {
    account_manager: Arc<AccountManager>,
    share_manager: Arc<ShareManager>,
    notification_manager: Arc<NotificationManager>,
    connection: Option<Arc<Connection>>,
}

impl DBusService {
    pub fn new(
        account_manager: Arc<AccountManager>,
        share_manager: Arc<ShareManager>,
        notification_manager: Arc<NotificationManager>,
    ) -> Result<Self> {
        Ok(Self {
            account_manager,
            share_manager,
            notification_manager,
            connection: None,
        })
    }
    
    pub async fn start(&mut self) -> Result<()> {
        info!("Starting D-Bus service");
        
        let connection = ConnectionBuilder::session()?
            .name(DBUS_NAME)?
            .serve_at(DBUS_PATH, DBusInterface::new(
                self.account_manager.clone(),
                self.share_manager.clone(),
                self.notification_manager.clone(),
            ))?
            .build()
            .await?;
        
        self.connection = Some(Arc::new(connection));
        info!("D-Bus service started on session bus");
        
        Ok(())
    }
    
    pub fn activate(&self) -> Result<()> {
        // Emit activation signal or call frontend to show window
        // TODO: Implement via Tauri event
        Ok(())
    }
}

#[derive(Clone)]
struct DBusInterface {
    account_manager: Arc<AccountManager>,
    share_manager: Arc<ShareManager>,
    notification_manager: Arc<NotificationManager>,
}

impl DBusInterface {
    fn new(
        account_manager: Arc<AccountManager>,
        share_manager: Arc<ShareManager>,
        notification_manager: Arc<NotificationManager>,
    ) -> Self {
        Self {
            account_manager,
            share_manager,
            notification_manager,
        }
    }
}

#[dbus_interface(name = "io.github.arwhatsappmanager")]
impl DBusInterface {
    /// Share files/text to a specific account
    async fn share(&self, files: Vec<String>, text: Option<String>, account: Option<String>) -> zbus::fdo::Result<()> {
        debug!("D-Bus Share called: files={:?}, text={:?}, account={:?}", files, text, account);
        
        if let Some(text) = text {
            self.share_manager.stage_text(text, account.clone()).await
                .map_err(|e| zbus::fdo::Error::Failed(e.to_string()))?;
        }
        
        if !files.is_empty() {
            self.share_manager.stage_files(files, account).await
                .map_err(|e| zbus::fdo::Error::Failed(e.to_string()))?;
        }
        
        Ok(())
    }
    
    /// Open/activate a specific account
    async fn open_account(&self, account_id: String) -> zbus::fdo::Result<()> {
        debug!("D-Bus OpenAccount called: {}", account_id);
        self.account_manager.set_active_account(&account_id)
            .map_err(|e| zbus::fdo::Error::Failed(e.to_string()))?;
        Ok(())
    }
    
    /// Activate the application window
    async fn activate(&self) -> zbus::fdo::Result<()> {
        debug!("D-Bus Activate called");
        // TODO: Send activate signal to frontend
        Ok(())
    }
    
    /// Get list of accounts
    async fn get_accounts(&self) -> zbus::fdo::Result<Vec<String>> {
        let accounts = self.account_manager.list_accounts()
            .map_err(|e| zbus::fdo::Error::Failed(e.to_string()))?;
        Ok(accounts.iter().map(|a| a.id.clone()).collect())
    }
    
    /// Get active account
    async fn get_active_account(&self) -> zbus::fdo::Result<Option<String>> {
        Ok(self.account_manager.get_active_account().await)
    }
    
    /// Quit the application
    async fn quit(&self) -> zbus::fdo::Result<()> {
        info!("D-Bus Quit called");
        // TODO: Send quit signal to Tauri
        Ok(())
    }
}

// D-Bus service file content for installation
pub const DBUS_SERVICE_FILE: &str = r#"
[D-BUS Service]
Name=io.github.arwhatsappmanager
Exec=@BINDIR@/ar-whatsapp-manager --dbus
SystemdService=ar-whatsapp-manager.service
"#;

// D-Bus activation .service file for systemd
pub const SYSTEMD_SERVICE_FILE: &str = r#"
[Unit]
Description=AR WhatsApp Manager D-Bus Service
After=graphical-session.target

[Service]
Type=dbus
BusName=io.github.arwhatsappmanager
ExecStart=@BINDIR@/ar-whatsapp-manager --dbus
Restart=on-failure

[Install]
WantedBy=default.target
"#;