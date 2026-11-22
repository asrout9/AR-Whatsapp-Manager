# Architecture Decisions Log

## 2026-11-22 — Phase 0: engine verification & verdict

### Environment (re-verified, differs from brief)
- Brief assumed **Fedora 44 / GNOME 50 / libadwaita 1.9**. Actual host: **Fedora 45, GNOME Shell 51.1, GTK 4.24.1, libadwaita 1.10.0, WebKitGTK 2.54.2 (4.1 + 6.0), libsoup3 3.8.1, libportal-gtk4 0.11.0, Wayland only.** Decision: target the newer stack; GNOME 51 smoke-testing is therefore the default, not optional.

### Research findings from the brief — verification status
1. **WebKitGTK WebRTC on Fedora — CONFIRMED NEGATIVE.** Real probe on host: `RTCPeerConnection === undefined` on secure `https://web.whatsapp.com` even with `webkit_settings_set_enable_webrtc(TRUE)`. Binary: 6.0 lib has 0 `RTCPeerConnection` symbols; 4.1 has only doc strings. Build is `ENABLE_WEB_RTC=OFF` (WebKit default OFF; depends on `ENABLE_MEDIA_STREAM`, which is ON ⇒ `getUserMedia`/`getDisplayMedia` present but unusable for calls). Sources: WebKit `WebKitFeatures.cmake`, Arch/Ubuntu/GNOME-Flatpak reports (2025–2026). → **§2.2 verified, and stronger than the brief stated: it is not just "defaults off", the distro build omits the feature entirely.**
2. **Multi-webview instability / wry IPC leak — PARTIALLY RESOLVED.** wry **0.57.3** (2026-11-18) fixes the "destroyed webview + web process never freed" IPC-handler cycle (holds the webview weakly). wry 0.57.1 also injects `window.ipc` **only when an IPC handler is configured** → account webviews with no handler get no bridge (helps §2.5), and added `getDisplayMedia` detection for WebKitGTK < 2.42 (ours is 2.54). The GtkBox-bounds issue (tauri#10420) and draft fix PRs still stand as a risk; A1 remains unproven until built.
3. **Tauri 3 + CEF — CONFIRMED AVAILABLE.** `tauri` 3.0.0-alpha.6, `tauri-runtime-cef` 3.0.0-alpha.7, `cef` 154.5.0 (Chromium 154), GTK4-based. A shipped project moved Linux to CEF via `tauri-runtime-cef` specifically because WebKitGTK 2.54 has no WebRTC; calls/camera/screen-share work through CEF + PipeWire/xdg-desktop-portal on Wayland. → §2.4 verified.
4. **GNOME 51 / libadwaita 1.10 — CONFIRMED (host).** Shell is 51.1, libadwaita 1.10.0.
5. **System-wide sharing — unchanged** (no universal share sheet; .desktop MimeType + D-Bus single-instance + Nautilus + DnD + URL handlers + portals). Still to implement in Phase 4.

### Decision: engine
- **Primary: Path B — CEF (Chromium 154) via Tauri 3 alpha (`tauri-runtime-cef` 3.0.0-alpha.7).** It is the only engine that can meet the hard calls requirement, and its GTK4 stack is more GNOME-native.
- **Fallback: Path A — wry / WebKitGTK 2.54.2 (GTK3)** for a calls-optional variant, with an explicit "calls unavailable" banner.
- Rationale recorded in `PHASE0_VERDICT.md`. Final sign-off pending the build-trial numbers, which are **blocked on installing host build deps** (needs `sudo`, interactive → user action) and a ~1.5 GB CEF download.

### Version pins (crates.io, 2026-11-22)
- Path A: `tauri` 2.12.7, `wry` 0.57.3, `tauri-build`/`tauri-macros` 2.7.6, `tauri-runtime` 2.12.4, `tauri-runtime-wry` 2.12.5, `webkit2gtk` 2.0.2, `gtk` 0.18, `soup3` 0.5. Fedora deps: `gtk3-devel webkit2gtk4.1-devel libsoup3-devel`.
- Path B: `tauri` 3.0.0-alpha.6, `tauri-runtime-cef` 3.0.0-alpha.7, `tauri-runtime` 3.0.0-alpha.5, `tauri-utils`/`tauri-macros` 3.0.0-alpha.4, `cef` 154.5.0, `gtk4` 0.11.5.

### Verified positive facts to build on
- **Per-account session isolation works** with two persistent `WebKit2.WebContext`s on separate data dirs: cookie and localStorage did not leak (real probe).
- **Media API surface is present** on secure origins (getUserMedia/getDisplayMedia/enumerateDevices are functions) — so the *plumbing* exists; only WebRTC peer-connection is missing on WebKit.
- Genuine UA is exposed (`…Version/60.5 Safari/605.1.15`), not spoofed — matches non-negotiable rule 6.

### Blockers (need the user)
- Installing build deps requires `sudo dnf install` on the host (interactive password) — agent cannot do this unattended.
- CEF path downloads ~1.5 GB.
- Final call/persistence verification needs the physical screen, camera/mic, portal approvals, and a phone to scan the QR.

## 2026-11-22 — Path B selected by user; build environment

- User chose **Path B (CEF)** from the Phase 0 options (Recommended). Engine decision: CEF / Chromium 154 via `tauri-runtime-cef` 3.0.0-alpha.7, Tauri 3 alpha, GTK4.
- Host build deps are **not yet installed** (`gtk3-devel`, `gtk4-devel`, `webkit2gtk4.1-devel`, `libadwaita-devel`, `libsoup3-devel` all absent). Install needs interactive `sudo dnf` → **user must run it**.
- **Build filesystem:** the project is on a **fuseblk** mount (`/run/media/...`, NTFS/exFAT). Cargo `target/` on FUSE is slow and error-prone (case-insensitivity, hardlink/symlink limits). Decision: build artifacts go to a **native btrfs** path via `CARGO_TARGET_DIR=$HOME/.cache/arwm/target`. Source stays on the drive.
- **Build entrypoint:** `scripts/build-host.sh` sets `PATH` (adds `~/.cargo/bin`), `CARGO_TARGET_DIR`, `cd src-tauri`, then `exec cargo "$@"`. Run on host: `flatpak-spawn --host sh scripts/build-host.sh <cargo args>`.
- Host toolchain: `rustc`/`cargo` **1.100.0**. Disk free: 319 GB (project fuseblk), 455 GB (btrfs `/`). RAM: 15 GiB total, ~6 GiB available.
- CEF note: the `cef` crate downloads the Chromium 154 binary distribution (~1.5 GB) on first build; each CEF version bump changes the download cache key.

## 2026-11-22 — Path B (CEF) confirmed on real hardware

- Built `spikes/cef-probe` (Tauri 3.0.0-alpha.6 + tauri-runtime-cef 3.0.0-alpha.7, Chromium 154, GTK4) and ran it on the host Wayland session. CEF window opened; page console captured via `WebviewWindowBuilderCefExt::on_console_message`.
- **WebRTC confirmed present in CEF**: `RTCPeerConnection`, `RTCSessionDescription`, `RTCIceCandidate`, `MediaStream`, `getUserMedia`, `getDisplayMedia`, `enumerateDevices` all `"function"` on a secure context; UA `Chrome/154.0.0.0`. This is the exact inverse of WebKitGTK (all but MediaStream/getUserMedia were `undefined`). ⇒ **Path B is the engine.**
- **Version resolution**: `tauri` 3.0.0-alpha.6 requires `tauri-build` `^3.0.0-alpha.4` (pin `=3.0.0-alpha.4`). `tauri-runtime-cef` depends on `tauri` with `default-features=false, features=["gtk4"]` (no wry/GTK3 — no conflict with CEF's GTK4).
- **Build**: artifacts go to `CARGO_TARGET_DIR=$HOME/.cache/arwm/target` (btrfs) to avoid the project's fuseblk mount. `cef-dll-sys` downloads CEF (~1.5 GB) into `target/debug/build/cef-dll-sys/*/out/cef_linux_x86_64/`; running the binary needs `LD_LIBRARY_PATH` pointed there (see `scripts/phase0_measure_cef.sh`). Full build ~10 min; incremental 5–30 s. `generate_context!` requires an icon at `icons/icon.png` (added; generated via Python stdlib, no PIL).
- **Measured (1 window, debug, static page)**: bundle 1.5 GB on disk; ~1.03 GB RSS across 8 processes (browser ~374 MB + 5 zygotes + utility); **idle CPU ~1 core in the browser process** — FLAGGED. `--disable-gpu-vsync` did not help; hardware GL (Intel Iris Xe) is present. Mitigation for Phase 1: offscreen/windowless rendering for hidden/warm accounts, release build, re-measure. This is a rendering/runtime issue, not a capability gap, so it does not change the engine choice.
- **Sandbox**: disabled for the probe (host has no setuid `chrome-sandbox`; unprivileged user namespaces enabled). Production: ship the setuid helper (or rely on userns) and use `SandboxPolicy::Auto`.
- **Risks recorded**: CEF alpha maturity, 4–8 week Chromium bump cadence (each = new pinned CEF + cache key), 1.5 GB bundle / ~1 GB base RSS, GTK3/GTK4 single-major lock, and idle-CPU optimization.