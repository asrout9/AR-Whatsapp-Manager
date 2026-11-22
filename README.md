# AR WhatsApp Manager

A native GNOME application for managing multiple WhatsApp Web accounts with isolated sessions, instant switching, and deep Linux integration.

## Features

- **Multiple Accounts**: Add, rename, recolor, reorder, and remove WhatsApp accounts with fully isolated sessions (cookies, IndexedDB, localStorage, cache)
- **Instant Switching**: Switch between accounts in under 50ms with no reload, no flash, no UI hang
- **System-wide Sharing**: Send files, pictures, and links from anywhere in the desktop to a chosen account via context menus, drag-and-drop, or deep links
- **Full WhatsApp Web Support**: Everything WhatsApp Web supports works inside each account - text, media, documents, contacts, polls, voice notes, voice/video calls, group calls, screen share
- **GNOME 50 Native**: Matches libadwaita 1.9 design language with proper theming, animations, and accessibility
- **Deep Linux Integration**: Notifications with actions, launcher badge, background mode, portal support, D-Bus service
- **Per-account Settings**: Zoom, hibernation, proxy, mute, pin, custom avatar/emoji
- **App Lock**: Optional PIN lock with Argon2id hashing and auto-lock timeout
- **Privacy**: No message content logging, session data protected by directory permissions

## Screenshots

*Coming soon*

## Installation

### Flatpak (Recommended)
```bash
flatpak install flathub io.github.arwhatsappmanager
```

### Fedora/RHEL (RPM)
```bash
sudo dnf install ar-whatsapp-manager
```

### Arch Linux (AUR)
```bash
yay -S ar-whatsapp-manager
```

### From Source
```bash
# Prerequisites: Rust 1.78+, Node.js 20+, npm, webkit2gtk-4.1, libadwaita-1
git clone https://github.com/ar-whatsapp-manager/ar-whatsapp-manager
cd ar-whatsapp-manager
npm ci
npm run build
cargo build --release
./target/release/ar-whatsapp-manager
```

## Usage

1. Launch AR WhatsApp Manager
2. Click "Add Account" in the sidebar
3. Name your account, choose a color/emoji
4. Scan the QR code with your phone to link the account
5. Repeat for additional accounts
6. Switch between accounts with Ctrl+1-9, Ctrl+Tab, or click the sidebar

### Keyboard Shortcuts

| Shortcut | Action |
|----------|--------|
| Ctrl+1-9 | Switch to account 1-9 |
| Ctrl+Tab | Next account |
| Ctrl+Shift+Tab | Previous account |
| Ctrl+K | Quick switcher |
| Ctrl+= | Zoom in |
| Ctrl+- | Zoom out |
| Ctrl+0 | Reset zoom |
| Ctrl+N | New account |
| Ctrl+, | Settings |
| Escape | Close dialogs/pickers |

### System-wide Sharing

Right-click any file in Nautilus → "Open With" → "AR WhatsApp Manager" → Select account → Click attach in WhatsApp Web

Or drag files directly onto account avatars in the sidebar.

## Configuration

Settings are stored in `~/.config/ar-whatsapp-manager/settings.toml` and account data in `~/.local/share/ar-whatsapp-manager/accounts/`.

## Disclaimer

**This is an unofficial wrapper for WhatsApp Web.** It is not affiliated with, endorsed by, or connected to Meta Platforms, Inc. or WhatsApp LLC. Use at your own risk. WhatsApp may ban accounts detected using unofficial clients, though this wrapper hosts the official web.whatsapp.com page.

## Known Limitations

- Voice/video calls depend on WebRTC support in the underlying web engine (WebKitGTK or Chromium)
- WhatsApp Web features roll out gradually; some accounts may not have the Calls tab yet
- Screen sharing requires PipeWire and xdg-desktop-portal
- No bulk/scheduled messaging (by design - this is not an automation tool)

## Building from Source

### Prerequisites

- Rust 1.78+
- Node.js 20+
- npm 10+
- webkit2gtk-4.1 development headers
- libadwaita-1 development headers
- pkg-config

### Build Commands

```bash
# Development
npm run dev          # Start Vite dev server
cargo tauri dev      # Run Tauri in dev mode

# Production
npm run build        # Build frontend
cargo build --release # Build backend
cargo tauri build    # Create bundles (requires tauri-cli)
```

## Project Structure

```
ar-whatsapp-manager/
├── src/                    # React frontend
│   ├── components/         # Shared UI components
│   ├── features/           # Feature modules (sidebar, accounts, settings, etc.)
│   ├── styles/             # CSS with Adwaita design tokens
│   ├── store.ts            # Zustand state management
│   └── i18n/               # Internationalization
├── src-tauri/              # Rust backend
│   ├── src/
│   │   ├── accounts/       # Account management & storage
│   │   ├── engine/         # Web engine abstraction (wry/CEF)
│   │   ├── share/          # System-wide sharing
│   │   ├── dbus/           # D-Bus service
│   │   ├── notifications/  # Desktop notifications
│   │   ├── settings/       # Settings management
│   │   ├── badge/          # Launcher badge
│   │   └── diagnostics/    # Health monitoring
│   ├── capabilities/       # Tauri capabilities
│   └── tauri.conf.json     # Tauri configuration
├── packaging/              # Distribution packaging
│   ├── flatpak/
│   ├── rpm/
│   ├── desktop/
│   └── icons/
└── docs/                   # Documentation
```

## License

MIT OR Apache-2.0

## Contributing

Contributions welcome! Please read our contributing guidelines before submitting PRs.

## Support

- Report issues: https://github.com/ar-whatsapp-manager/issues
- Discussions: https://github.com/ar-whatsapp-manager/discussions