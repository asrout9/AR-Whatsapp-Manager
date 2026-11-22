# Architecture Overview

## High-Level Components

```
┌─────────────────────────────────────────────────────────────────┐
│                      Tauri Application                          │
├─────────────────────────────────────────────────────────────────┤
│  ┌──────────────────┐  ┌────────────────────────────────────┐  │
│  │  React Shell     │  │  Account Webviews (Engine)         │  │
│  │  (Main Window)   │  │  ┌──────┐ ┌──────┐ ┌──────┐        │  │
│  │  ┌────────────┐  │  │  │ Acc 1│ │ Acc 2│ │ Acc 3│  ...  │  │
│  │  │ Header Bar │  │  │  │ Web  │ │ Web  │ │ Web  │        │  │
│  │  ├────────────┤  │  │  │ View │ │ View │ │ View │        │  │
│  │  │ Sidebar    │  │  │  └──────┘ └──────┘ └──────┘        │  │
│  │  │ Accounts   │  │  │         Engine Abstraction         │  │
│  │  │ Content    │  │  │  ┌──────────────────────────────┐  │  │
│  │  └────────────┘  │  │  │ Wry (WebKitGTK)  OR  CEF      │  │  │
│  └──────────────────┘  │  └──────────────────────────────┘  │  │
└─────────────────────────────────────────────────────────────────┘
```

## Engine Abstraction

The `Engine` trait (`src-tauri/src/engine/mod.rs`) defines the interface for account webviews:

```rust
trait Engine {
    async fn create_account_view(&self, account_id: &str, profile_dir: &str) -> Result<Box<dyn AccountView>>;
    fn engine_type(&self) -> EngineType;
    fn supports_webrtc(&self) -> bool;
    // ...
}

trait AccountView {
    async fn create(&mut self, account_id: &str, profile_dir: &str) -> Result<()>;
    async fn show(&mut self) -> Result<()>;
    async fn hide(&mut self) -> Result<()>;
    async fn set_bounds(&mut self, bounds: Bounds) -> Result<()>;
    async fn set_zoom(&mut self, zoom: f64) -> Result<()>;
    async fn navigate(&mut self, url: &str) -> Result<()>;
    // ...
}
```

Two implementations:
- **WryEngine** (`wry_gtk.rs`): Uses Tauri's unstable multi-webview API with WebKitGTK
- **CefEngine** (`cef.rs`): Uses Tauri 3's CEF runtime (Chromium)

## Account Lifecycle

```
Cold → Warm → Active
  ↑      ↓       ↓
  └──── Hibernate (destroy view, keep session on disk)
```

- **Cold**: Not created, only metadata in SQLite
- **Warm**: View created, hidden, session loaded
- **Active**: View visible, receiving input
- **Hibernated**: View destroyed, session persisted to disk

Warm-up on startup: last active account first, then others staggered 300-500ms apart.

## Data Flow

```
User Action (Click account)
    ↓
Frontend emits switch event
    ↓
Tauri command: set_active_account
    ↓
AccountManager.do_switch_account()
    ↓
Hide current view (hide())
    ↓
Show new view (show())
    ↓
Update active_account_id
    ↓
Frontend re-renders with new account
```

## IPC Isolation

- **Shell webview** (React): Full Tauri IPC access, capabilities defined in `capabilities/shell.json`
- **Account webviews**: **Zero** Tauri IPC capabilities. `withGlobalTauri: false` in tauri.conf.json. Navigation allowlist restricts to `web.whatsapp.com` and media/CDN domains.

## Settings Architecture

- **Settings** struct (`settings/mod.rs`): Typed, versioned, atomic writes via figment
- **Storage**: TOML file at `~/.config/ar-whatsapp-manager/settings.toml`
- **Live updates**: Changes emitted to frontend via Tauri events

## Sharing System

```
External Trigger (CLI, D-Bus, Drag-drop, .desktop)
    ↓
ShareManager.stage_files()
    ↓
Files staged in memory + account picker shown
    ↓
User selects account
    ↓
Account switched + files staged for file-chooser
    ↓
User clicks attach in WhatsApp Web
    ↓
Engine file-chooser handler returns staged files
    ↓
Files attached (user clicks Send)
```

## Notifications

- `notify-rust` for `org.freedesktop.Notifications`
- Actions: "Open" → switches to account
- Call notifications: "Answer"/"Decline" actions
- Launcher badge via Unity LauncherEntry D-Bus API

## Security Model

- CSP: `default-src 'self'; script-src 'self'; ...` (no inline scripts)
- Account webviews: No Tauri IPC, strict navigation allowlist
- Permissions: Auto-grant only mic/camera/notifications/clipboard/display-capture for whatsapp.com
- App lock: Argon2id hash in settings, session data in 0700 directories
- No message content logging (only account UUIDs)

## Performance Targets

| Metric | Target |
|--------|--------|
| Cold start to shell painted | < 600ms |
| Account switch (p95) | < 50ms |
| Sidebar drag | 60fps |
| Shell idle CPU | < 1% |
| 6 accounts idle CPU | < 2% total |
| Shell memory | < 150MB |

## Phase 0 Decision Points

The engine choice (WebKitGTK vs CEF) is determined by Phase 0 testing on Fedora 44:

1. **WebKitGTK Path A**: If `RTCPeerConnection`, `getUserMedia`, `getDisplayMedia` work on stock Fedora WebKitGTK, and multi-webview layout is stable
2. **CEF Path B**: Fallback if WebRTC fails or layout issues; larger bundle but guaranteed WebRTC

See `docs/PHASE0_VERDICT.md` for test results and final decision.