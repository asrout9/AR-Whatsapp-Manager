//! Settings management

use std::sync::Arc;
use std::path::PathBuf;
use anyhow::Result;
use serde::{Deserialize, Serialize};
use config::{Config, File, FileFormat, Environment};
use figment::{Figment, providers::{Toml, Env, Format}};
use directories::ProjectDirs;
use tracing::{info, debug};
use argon2::{Argon2, PasswordHash, PasswordVerifier, password_hash::{SaltString, rand_core::OsRng}};
use zeroize::Zeroize;
use secrecy::{SecretString, ExposeSecret};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    // Engine
    pub engine: EngineSettings,
    
    // Appearance
    pub appearance: AppearanceSettings,
    
    // WhatsApp content
    pub content: ContentSettings,
    
    // Notifications
    pub notifications: NotificationSettings,
    
    // Privacy & Security
    pub privacy: PrivacySettings,
    
    // Behavior
    pub behavior: BehaviorSettings,
    
    // Performance
    pub performance: PerformanceSettings,
    
    // Internal (not user-facing)
    #[serde(skip)]
    pub data_dir: PathBuf,
    
    #[serde(skip)]
    pub config_path: PathBuf,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EngineSettings {
    pub engine_type: crate::engine::EngineType,
    pub hardware_acceleration: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppearanceSettings {
    pub theme: ThemeMode,
    pub accent_color: Option<String>,
    pub ui_scale: f64,
    pub sidebar_width: u32,
    pub sidebar_density: SidebarDensity,
    pub show_account_names: bool,
    pub reduced_motion: bool,
    pub follow_system_theme: bool,
    pub follow_system_accent: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ThemeMode {
    System,
    Light,
    Dark,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SidebarDensity {
    Compact,
    Comfortable,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContentSettings {
    pub default_zoom: f64,
    pub font_size_scaling: f64,
    pub spellcheck_languages: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NotificationSettings {
    pub enabled: bool,
    pub show_preview: bool,
    pub show_sender: bool,
    pub sound_enabled: bool,
    pub sound_path: Option<String>,
    pub dnd_schedule: Option<DndSchedule>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DndSchedule {
    pub enabled: bool,
    pub start_time: String, // HH:MM
    pub end_time: String,   // HH:MM
    pub days: Vec<u8>,      // 1=Mon, 7=Sun
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PrivacySettings {
    pub app_lock_enabled: bool,
    #[serde(skip)]
    pub app_lock_hash: Option<SecretString>,
    pub auto_lock_timeout_minutes: u32,
    pub blur_on_unfocus: bool,
    pub hide_previews_when_locked: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BehaviorSettings {
    pub start_on_login: bool,
    pub run_in_background_on_close: bool,
    pub start_minimized: bool,
    pub default_account_on_launch: Option<String>,
    pub open_links_in: LinkTarget,
    pub downloads_folder: Option<PathBuf>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LinkTarget {
    SystemBrowser,
    CurrentAccount,
    NewTab,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PerformanceSettings {
    pub warmup_policy: WarmupPolicy,
    pub idle_hibernation_timeout_minutes: u32,
    pub hardware_acceleration: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WarmupPolicy {
    None,
    LastActiveOnly,
    AllAccounts,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            engine: EngineSettings::default(),
            appearance: AppearanceSettings::default(),
            content: ContentSettings::default(),
            notifications: NotificationSettings::default(),
            privacy: PrivacySettings::default(),
            behavior: BehaviorSettings::default(),
            performance: PerformanceSettings::default(),
            data_dir: PathBuf::new(),
            config_path: PathBuf::new(),
        }
    }
}

impl Default for EngineSettings {
    fn default() -> Self {
        Self {
            engine_type: crate::engine::EngineType::Wry,
            hardware_acceleration: true,
        }
    }
}

impl Default for AppearanceSettings {
    fn default() -> Self {
        Self {
            theme: ThemeMode::System,
            accent_color: None,
            ui_scale: 1.0,
            sidebar_width: 260,
            sidebar_density: SidebarDensity::Comfortable,
            show_account_names: true,
            reduced_motion: false,
            follow_system_theme: true,
            follow_system_accent: true,
        }
    }
}

impl Default for ContentSettings {
    fn default() -> Self {
        Self {
            default_zoom: 1.0,
            font_size_scaling: 1.0,
            spellcheck_languages: vec!["en-US".to_string()],
        }
    }
}

impl Default for NotificationSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            show_preview: true,
            show_sender: true,
            sound_enabled: true,
            sound_path: None,
            dnd_schedule: None,
        }
    }
}

impl Default for PrivacySettings {
    fn default() -> Self {
        Self {
            app_lock_enabled: false,
            app_lock_hash: None,
            auto_lock_timeout_minutes: 15,
            blur_on_unfocus: true,
            hide_previews_when_locked: true,
        }
    }
}

impl Default for BehaviorSettings {
    fn default() -> Self {
        Self {
            start_on_login: false,
            run_in_background_on_close: true,
            start_minimized: false,
            default_account_on_launch: None,
            open_links_in: LinkTarget::SystemBrowser,
            downloads_folder: None,
        }
    }
}

impl Default for PerformanceSettings {
    fn default() -> Self {
        Self {
            warmup_policy: WarmupPolicy::LastActiveOnly,
            idle_hibernation_timeout_minutes: 30,
            hardware_acceleration: true,
        }
    }
}

impl Settings {
    pub fn load() -> Result<Self> {
        let project_dirs = ProjectDirs::from("io.github", "arwhatsappmanager", "ARWhatsappManager")
            .ok_or_else(|| anyhow::anyhow!("Could not determine config directory"))?;
        
        let data_dir = PathBuf::from(project_dirs.data_local_dir());
        let config_dir = PathBuf::from(project_dirs.config_dir());
        std::fs::create_dir_all(&config_dir)?;
        std::fs::create_dir_all(&data_dir)?;
        
        let config_path = config_dir.join("settings.toml");
        
        let mut settings: Settings = Figment::new()
            .merge(Toml::file(&config_path))
            .merge(Env::prefixed("ARWM_").global())
            .extract()?;
        
        settings.data_dir = data_dir;
        settings.config_path = config_path;
        
        info!("Settings loaded from: {:?}", config_path);
        Ok(settings)
    }
    
    pub fn save(&self) -> Result<()> {
        let toml = toml::to_string_pretty(self)?;
        std::fs::write(&self.config_path, toml)?;
        info!("Settings saved to: {:?}", self.config_path);
        Ok(())
    }
    
    pub fn accounts_data_dir(&self) -> String {
        self.data_dir.join("accounts").to_string_lossy().to_string()
    }
    
    pub fn engine_type(&self) -> crate::engine::EngineType {
        self.engine.engine_type
    }
    
    pub fn run_in_background_on_close(&self) -> bool {
        self.behavior.run_in_background_on_close
    }
    
    pub fn blur_on_unfocus(&self) -> bool {
        self.privacy.blur_on_unfocus
    }
    
    // App lock methods
    pub fn verify_app_lock(&self, pin: &str) -> Result<bool> {
        if let Some(hash) = &self.privacy.app_lock_hash {
            let parsed_hash = PasswordHash::new(hash.expose_secret())?;
            let argon2 = Argon2::default();
            Ok(argon2.verify_password(pin.as_bytes(), &parsed_hash).is_ok())
        } else {
            Ok(false)
        }
    }
    
    pub fn set_app_lock(&mut self, pin: &str) -> Result<()> {
        let salt = SaltString::generate(&mut OsRng);
        let argon2 = Argon2::default();
        let hash = argon2.hash_password(pin.as_bytes(), &salt)?.to_string();
        self.privacy.app_lock_hash = Some(SecretString::new(hash.into()));
        self.privacy.app_lock_enabled = true;
        self.save()?;
        Ok(())
    }
    
    pub fn remove_app_lock(&mut self) -> Result<()> {
        self.privacy.app_lock_hash = None;
        self.privacy.app_lock_enabled = false;
        self.save()?;
        Ok(())
    }
    
    pub fn is_app_lock_enabled(&self) -> bool {
        self.privacy.app_lock_enabled
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;
    
    #[test]
    fn test_settings_defaults() {
        let settings = Settings::default();
        assert_eq!(settings.engine.engine_type, crate::engine::EngineType::Wry);
        assert_eq!(settings.appearance.theme, ThemeMode::System);
        assert_eq!(settings.content.default_zoom, 1.0);
    }
    
    #[test]
    fn test_app_lock() {
        let mut settings = Settings::default();
        assert!(!settings.is_app_lock_enabled());
        
        settings.set_app_lock("test1234").unwrap();
        assert!(settings.is_app_lock_enabled());
        assert!(settings.verify_app_lock("test1234").unwrap());
        assert!(!settings.verify_app_lock("wrong").unwrap());
        
        settings.remove_app_lock().unwrap();
        assert!(!settings.is_app_lock_enabled());
    }
}