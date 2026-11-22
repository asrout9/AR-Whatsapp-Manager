//! AR WhatsApp Manager - Library root

pub mod accounts;
pub mod engine;
pub mod share;
pub mod dbus;
pub mod notifications;
pub mod settings;
pub mod badge;
pub mod diagnostics;
pub mod phase0_test;

// Re-export commonly used types
pub use accounts::{Account, AccountManager, SessionState};
pub use engine::{Engine, EngineType, AccountView, ViewState, Bounds, EngineCapabilities};
pub use settings::Settings;
pub use share::{ShareManager, SharedFile, SharePayload};