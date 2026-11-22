//! Account profile directory management

use std::path::PathBuf;
use anyhow::Result;
use tracing::{info, debug};

/// Manages isolated profile directories for each account
pub struct ProfileManager {
    base_dir: PathBuf,
}

impl ProfileManager {
    pub fn new(base_dir: PathBuf) -> Result<Self> {
        std::fs::create_dir_all(&base_dir)?;
        Ok(Self { base_dir })
    }
    
    /// Get profile directory for an account
    pub fn profile_dir(&self, account_id: &str) -> PathBuf {
        self.base_dir.join(account_id)
    }
    
    /// Create profile directory structure
    pub fn create_profile(&self, account_id: &str) -> Result<PathBuf> {
        let profile_dir = self.profile_dir(account_id);
        
        // Create subdirectories
        std::fs::create_dir_all(profile_dir.join("data"))?;
        std::fs::create_dir_all(profile_dir.join("cache"))?;
        std::fs::create_dir_all(profile_dir.join("config"))?;
        
        info!("Created profile for account: {}", account_id);
        Ok(profile_dir)
    }
    
    /// Wipe profile directory (on account deletion)
    pub fn wipe_profile(&self, account_id: &str) -> Result<()> {
        let profile_dir = self.profile_dir(account_id);
        if profile_dir.exists() {
            std::fs::remove_dir_all(&profile_dir)?;
            info!("Wiped profile for account: {}", account_id);
        }
        Ok(())
    }
    
    /// Get size of profile directory
    pub fn profile_size(&self, account_id: &str) -> Result<u64> {
        let profile_dir = self.profile_dir(account_id);
        let mut size = 0;
        
        if profile_dir.exists() {
            for entry in walkdir::WalkDir::new(&profile_dir) {
                let entry = entry?;
                if entry.file_type().is_file() {
                    size += entry.metadata()?.len();
                }
            }
        }
        
        Ok(size)
    }
    
    /// List all profile directories
    pub fn list_profiles(&self) -> Result<Vec<String>> {
        let mut profiles = Vec::new();
        
        if self.base_dir.exists() {
            for entry in std::fs::read_dir(&self.base_dir)? {
                let entry = entry?;
                if entry.file_type()?.is_dir() {
                    profiles.push(entry.file_name().to_string_lossy().to_string());
                }
            }
        }
        
        Ok(profiles)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;
    
    #[test]
    fn test_profile_creation() {
        let temp = TempDir::new().unwrap();
        let manager = ProfileManager::new(temp.path().to_path_buf()).unwrap();
        
        let profile = manager.create_profile("test-account").unwrap();
        assert!(profile.exists());
        assert!(profile.join("data").exists());
        assert!(profile.join("cache").exists());
        assert!(profile.join("config").exists());
    }
    
    #[test]
    fn test_profile_wipe() {
        let temp = TempDir::new().unwrap();
        let manager = ProfileManager::new(temp.path().to_path_buf()).unwrap();
        
        let profile = manager.create_profile("test-account").unwrap();
        assert!(profile.exists());
        
        manager.wipe_profile("test-account").unwrap();
        assert!(!profile.exists());
    }
}