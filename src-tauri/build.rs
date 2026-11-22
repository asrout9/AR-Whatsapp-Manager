//! Build script for AR WhatsApp Manager

use std::env;
use std::path::PathBuf;

fn main() {
    // Tell cargo to rerun if these files change
    println!("cargo:rerun-if-changed=tauri.conf.json");
    println!("cargo:rerun-if-changed=capabilities/");
    println!("cargo:rerun-if-changed=packaging/desktop/");
    println!("cargo:rerun-if-changed=packaging/icons/");
    
    // Set version from Cargo.toml
    let version = env!("CARGO_PKG_VERSION");
    println!("cargo:rustc-env=APP_VERSION={}", version);
    
    // Generate icon resources if needed
    generate_icon_resources();
    
    // Compile GResource for GTK (if using native GTK widgets)
    compile_gtk_resources();
}

fn generate_icon_resources() {
    // TODO: Generate icon theme resources from SVG
    // For now, just ensure PNG exports exist
    let icon_dir = PathBuf::from("packaging/icons");
    let sizes = [16, 24, 32, 48, 64, 128, 256, 512];
    
    for size in sizes {
        let png_path = icon_dir.join(format!("{}x{}.png", size, size));
        if !png_path.exists() {
            eprintln!("Warning: Icon not found: {:?}", png_path);
        }
    }
}

fn compile_gtk_resources() {
    // TODO: Compile gresource.xml for GTK resources (icons, CSS, UI files)
    // This would be used for native GTK sidebar/widgets
}