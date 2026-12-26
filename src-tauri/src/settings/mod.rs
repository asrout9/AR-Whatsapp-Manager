//! Settings management

use std::path::PathBuf;
use anyhow::Result;
use serde::{Deserialize, Serialize};
use directories::ProjectDirs;
use tracing::info;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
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
#[serde(default, rename_all = "camelCase")]
pub struct EngineSettings {
    pub engine_type: crate::engine::EngineType,
    pub hardware_acceleration: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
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
#[serde(rename_all = "lowercase")]
pub enum ThemeMode {
    #[serde(alias = "System", alias = "system")]
    System,
    #[serde(alias = "Light", alias = "light")]
    Light,
    #[serde(alias = "Dark", alias = "dark")]
    Dark,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SidebarDensity {
    #[serde(alias = "Compact", alias = "compact")]
    Compact,
    #[serde(alias = "Comfortable", alias = "comfortable")]
    Comfortable,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ContentSettings {
    pub default_zoom: f64,
    pub font_size_scaling: f64,
    pub spellcheck_languages: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct NotificationSettings {
    pub enabled: bool,
    pub show_preview: bool,
    pub show_sender: bool,
    pub sound_enabled: bool,
    pub sound_path: Option<String>,
    pub dnd_schedule: Option<DndSchedule>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct DndSchedule {
    pub enabled: bool,
    pub start_time: String, // HH:MM
    pub end_time: String,   // HH:MM
    pub days: Vec<u8>,      // 1=Mon, 7=Sun
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct PrivacySettings {
    pub app_lock_enabled: bool,
    /// App-lock PIN hash. Stored as a plain string here; the argon2 hashing and
    /// `secrecy` wrapper are reintroduced with the app-lock command surface.
    #[serde(skip)]
    pub app_lock_hash: Option<String>,
    pub auto_lock_timeout_minutes: u32,
    pub blur_on_unfocus: bool,
    pub hide_previews_when_locked: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct BehaviorSettings {
    pub start_on_login: bool,
    pub run_in_background_on_close: bool,
    pub start_minimized: bool,
    pub default_account_on_launch: Option<String>,
    pub open_links_in: LinkTarget,
    pub downloads_folder: Option<PathBuf>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum LinkTarget {
    #[serde(alias = "SystemBrowser", alias = "systemBrowser", alias = "system_browser")]
    SystemBrowser,
    #[serde(alias = "CurrentAccount", alias = "currentAccount", alias = "current_account")]
    CurrentAccount,
    #[serde(alias = "NewTab", alias = "newTab", alias = "new_tab")]
    NewTab,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct PerformanceSettings {
    pub warmup_policy: WarmupPolicy,
    pub idle_hibernation_timeout_minutes: u32,
    pub hardware_acceleration: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum WarmupPolicy {
    #[serde(alias = "None", alias = "none")]
    None,
    #[serde(alias = "LastActiveOnly", alias = "lastActiveOnly", alias = "last_active_only")]
    LastActiveOnly,
    #[serde(alias = "AllAccounts", alias = "allAccounts", alias = "all_accounts")]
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
            engine_type: crate::engine::EngineType::Cef,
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

impl Default for DndSchedule {
    fn default() -> Self {
        Self {
            enabled: false,
            start_time: "22:00".to_string(),
            end_time: "08:00".to_string(),
            days: vec![1, 2, 3, 4, 5, 6, 7],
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

        // Load from TOML if present, otherwise fall back to defaults.
        let mut settings: Settings = if config_path.exists() {
            let text = std::fs::read_to_string(&config_path)?;
            toml::from_str(&text)?
        } else {
            Settings::default()
        };

        settings.data_dir = data_dir;
        settings.config_path = config_path;

        info!("Settings loaded from: {:?}", settings.config_path);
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

    pub fn is_app_lock_enabled(&self) -> bool {
        self.privacy.app_lock_enabled
    }

    /// Resolve the active downloads directory from settings, falling back to the
    /// OS Downloads folder.
    pub fn downloads_dir(&self) -> PathBuf {
        if let Some(custom) = &self.behavior.downloads_folder {
            if !custom.as_os_str().is_empty() {
                return custom.clone();
            }
        }
        default_downloads_dir()
    }
}

/// Return the OS Downloads directory, falling back to `~/Downloads` or temp dir.
pub fn default_downloads_dir() -> PathBuf {
    if let Some(user_dirs) = directories::UserDirs::new() {
        if let Some(dl) = user_dirs.download_dir() {
            return dl.to_path_buf();
        }
        return user_dirs.home_dir().join("Downloads");
    }
    std::env::temp_dir()
}

/// Detect system dark / light mode preference
pub fn detect_system_theme() -> &'static str {
    #[cfg(target_os = "linux")]
    {
        // 1. Check org.gnome.desktop.interface color-scheme
        if let Ok(output) = std::process::Command::new("gsettings")
            .args(["get", "org.gnome.desktop.interface", "color-scheme"])
            .output()
        {
            let s = String::from_utf8_lossy(&output.stdout).to_lowercase();
            if s.contains("dark") {
                return "dark";
            }
            if s.contains("light") || s.contains("default") {
                return "light";
            }
        }
        // 2. Check org.gnome.desktop.interface gtk-theme
        if let Ok(output) = std::process::Command::new("gsettings")
            .args(["get", "org.gnome.desktop.interface", "gtk-theme"])
            .output()
        {
            let s = String::from_utf8_lossy(&output.stdout).to_lowercase();
            if s.contains("dark") {
                return "dark";
            }
        }
    }
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x08000000;
        if let Ok(output) = std::process::Command::new("reg")
            .args([
                "query",
                r"HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize",
                "/v",
                "AppsUseLightTheme",
            ])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
        {
            let s = String::from_utf8_lossy(&output.stdout).to_lowercase();
            if s.contains("0x0") {
                return "dark";
            }
        }
    }
    "light"
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;
    
    #[test]
    fn test_settings_defaults() {
        let settings = Settings::default();
        assert_eq!(settings.engine.engine_type, crate::engine::EngineType::Cef);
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