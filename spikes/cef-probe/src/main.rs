// Phase 0 Path B (CEF) spike.
//
// Boots a Tauri 3 app on the CEF (Chromium 154) runtime, opens one window that
// loads ui/index.html, and captures the page's console output. The page logs a
// line beginning with "PHASE0_CEF_RESULT:" describing which browser media APIs
// exist (notably RTCPeerConnection). When that line is seen we print it and exit
// so the run is fully automatable.

use tauri_runtime_cef::{Cef, CefRuntime, SandboxPolicy, WebviewWindowBuilderCefExt};

#[tauri_runtime_cef::cef_entry_point]
fn main() {
    // Probe only: disable the Chromium sandbox. This host has no setuid
    // chrome-sandbox helper; unprivileged user namespaces are enabled but we do
    // not rely on them for a throwaway spike. The shipped app will use `Auto`
    // and package the setuid helper.
    let cef = Cef::default().sandbox(SandboxPolicy::Disabled);

    tauri::Builder::<CefRuntime>::new()
        .runtime(cef)
        .setup(|app| {
            let handle = app.handle().clone();
            let _win = tauri::WebviewWindowBuilder::new(
                &*app,
                "probe",
                tauri::WebviewUrl::App("index.html".into()),
            )
            .title("CEF Probe")
            .inner_size(900.0, 650.0)
            .on_console_message(move |msg| {
                println!("[console:{:?}] {}", msg.level, msg.message);
                if msg.message.contains("PHASE0_CEF_RESULT:") {
                    println!("RESULT {}", msg.message);
                    // Auto-exit for CI/automation unless CEF_PROBE_HOLD is set
                    // (then the window stays open so memory/CPU can be sampled).
                    if std::env::var("CEF_PROBE_HOLD").is_err() {
                        let h = handle.clone();
                        std::thread::spawn(move || {
                            std::thread::sleep(std::time::Duration::from_millis(800));
                            h.exit(0);
                        });
                    }
                }
            })
            .build()
            .expect("failed to build probe window");
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}