//! Build script for AR WhatsApp Manager.
//!
//! Generates the Tauri context (config + capabilities + frontend assets). The
//! CEF runtime reuses the standard `tauri-build` pipeline; see the verified
//! spike in `spikes/cef-probe/build.rs`.

fn main() {
    tauri_build::build()
}