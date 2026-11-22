# Phase 0 Verdict — Engine Selection

**Status:** Gate decision made (provisional pending build-trial numbers)
**Date:** 2026-11-22
**Host tested:** Fedora Linux 45 Workstation, kernel 7.3.4-300.fc45, **GNOME Shell 51.1**, GTK 4.24.1, libadwaita 1.10.0, libsoup3 3.8.1, libportal-gtk4 0.11.0, **WebKitGTK 2.54.2 (both 4.1 and 6.0)**, Wayland session (no X11).

> Deviation from the brief's assumptions (recorded in `decisions.md`): the brief targeted Fedora 44 / GNOME 50 / libadwaita 1.9. The actual machine is Fedora 45 / GNOME 51.1 / libadwaita 1.10. All findings below are on the newer stack; they make the WebKit conclusion stronger, not weaker.

## How this was tested

Real WebKitGTK 2.54.2 WebViews were run **on the host's live Wayland session** via `flatpak-spawn --host`, driven by GObject-introspection (the `WebKit2-4.1` typelib), so **no `-devel` packages were needed** for the probes. Scripts live in `scripts/`:

- `phase0_webrtc_probe.py` — API surface on `about:blank` and on the secure `https://web.whatsapp.com` origin, with `enable-webrtc`/`enable-media-stream` toggled on.
- `phase0_isolation_probe.py` — cookie + localStorage isolation between two persistent `WebContext`s with separate data dirs.

Findings were corroborated with binary inspection (`nm`/`strings` on the installed `.so`) and crates.io / upstream release notes.

## Test results

| # | Test | Result |
|---|------|--------|
| 1 | `typeof RTCPeerConnection` on stock WebKitGTK, secure origin | **FAIL — `undefined`** (also `RTCSessionDescription`, `RTCIceCandidate` undefined) |
| 2 | `enable-webrtc` set to TRUE via settings | **FAIL — no effect.** `RTCPeerConnection` stays `undefined`. Build lacks `ENABLE_WEB_RTC`. |
| 3 | `enable-media-stream` / `getUserMedia` / `getDisplayMedia` / `enumerateDevices` presence | **PASS (API present)** on secure origin (`"function"`). Actual stream capture not yet verified — needs hardware + portal + human. |
| 4 | web.whatsapp.com loads | **PASS** — title "WhatsApp Web". QR render not captured at load-finished (SPA timing); login + persistence need a phone (human). |
| 5 | enable-webrtc / enable-media-stream defaults | `enable-media-stream` default **TRUE**; `enable-webrtc` default **FALSE** (matches WebKit docs and wry behaviour). |
| 6 | Per-account session isolation (2 `WebContext`s, separate dirs) | **PASS** — A set cookie `p0leak=A`; B saw cookie `""`, localStorage `null`. Cookie + localStorage isolated. |
| 7 | Layout trial A1 — Tauri unstable `Window::add_child` (10 webviews) | **PENDING** — needs host build deps (not installed). |
| 8 | Layout trial A2 — native `GtkStack` via wry `build_gtk` | **PENDING** — needs host build deps. |
| 9 | WebKitGTK IPC-handler leak (200 create/destroy) | **Upstream FIXED** — wry 0.57.3 (2026-11-18) holds the webview weakly so the web process is freed. Runtime re-test PENDING. |
| 10 | Path B — `tauri-runtime-cef` 3.0.0-alpha.7 build, size, memory, CPU, sandbox | **PENDING** — needs host build deps + ~1.5 GB CEF download. Feasibility confirmed by research + a shipping real-world precedent (see below). |

### Why WebKitGTK fails calls (evidence)

- Runtime: `RTCPeerConnection === undefined` even after `webkit_settings_set_enable_webrtc(TRUE)`, on the real `https://web.whatsapp.com` secure origin.
- Binary: `libwebkitgtk-6.0.so.0` contains **0** `RTCPeerConnection` strings; `libwebkit2gtk-4.1.so.0` has only 3 doc/property strings and no heavy libwebrtc symbols → built with `ENABLE_WEB_RTC=OFF`.
- WebKit source: `WEBKIT_OPTION_DEFINE(ENABLE_WEB_RTC … OFF)` and `WEBKIT_OPTION_DEPEND(ENABLE_WEB_RTC ENABLE_MEDIA_STREAM)` — exactly matches the probe (media-stream ON ⇒ `getUserMedia` present; WebRTC OFF ⇒ no `RTCPeerConnection`).
- Independent 2025–2026 reports: Arch `webkit2gtk-4.1` 2.54.1, Ubuntu 22.04/24.04, and the GNOME Flatpak runtime all ship WebKitGTK with WebRTC off; `enable-webrtc` is a no-op there. Fedora's 2.54.2 behaves identically.

`getUserMedia`/`getDisplayMedia` being present is not enough: WhatsApp calls require `RTCPeerConnection` to negotiate media. Without it, calls cannot connect. Enabling WebRTC would require **bundling a custom WebKitGTK built with `-DENABLE_WEB_RTC=ON -DUSE_GSTREAMER_WEBRTC=ON` plus GStreamer `webrtc`/`nice`/`dtls`/`srtp`** — a large, experimental, self-built dependency that is not viable for a normally-distributed desktop app.

## Version pins (verified 2026-11-22, crates.io)

Path A (wry / WebKitGTK, GTK3):
- `tauri` **2.12.7** (stable, 2026-11-18) — features `macros`, `unstable`
- `wry` **0.57.3** (2026-11-18) — pulls `webkit2gtk` 2.0.2, `gtk` 0.18, `soup3`
- `tauri-build`/`tauri-macros` **2.7.6**, `tauri-runtime` **2.12.4**, `tauri-runtime-wry` **2.12.5**
- Fedora build deps: `gtk3-devel webkit2gtk4.1-devel libsoup3-devel`

Path B (CEF / Chromium, GTK4):
- `tauri` **3.0.0-alpha.6** (alpha, 2026-11-06)
- `tauri-runtime-cef` **3.0.0-alpha.7** (2026-11-06) — `cef = 154.5.0` (Chromium 154), `gtk4` 0.11.5
- `tauri-runtime` **3.0.0-alpha.5**, `tauri-utils`/`tauri-macros` **3.0.0-alpha.4**
- CEF binary distribution is large (~1.5 GB extracted; pinned by a cache key per CEF version).

## Real-world precedent for Path B

A shipped project moved its **Linux** target from WebKitGTK to CEF via `tauri-runtime-cef` specifically because "WebKitGTK 2.54 turns WebRTC off" and calls/camera/screen-share could not work. It runs CEF (Chromium) on **GTK4**, uses the **PipeWire capturer + xdg-desktop-portal ScreenCast picker** on Wayland for screen share, and re-executes the binary as CEF's entry point for child processes. This is direct evidence that **Path B delivers the call/screen-share features Path A cannot.**

## Verdict

**Primary (recommended): Path B — CEF (Chromium 154) via Tauri 3 alpha (`tauri-runtime-cef` 3.0.0-alpha.7).**
Reasons:
1. It is the **only** engine that can satisfy the hard requirement that voice/video/group calls and screen share work (§1 capability 4, §5.4).
2. Its Linux stack is **GTK4 + libadwaita**, which matches the GNOME 50/51-native shell requirement better than wry's GTK3.
3. Real-world precedent confirms calls + PipeWire screen share work on Linux with CEF.

**Fallback: Path A — wry / WebKitGTK 2.54.2 (GTK3).** Viable for text, media, files, multi-account, instant switching, share-inbox, etc., but **calls are impossible** (must show an honest "calls unavailable in this build" banner and recommend WhatsApp Call Transfer / phone, per §5.4). Smaller bundle, more mature runtime, GTK3 shell (less native on GNOME 51). Choose only if the user explicitly waives in-app calls.

### Fallback triggers (switch Primary→A or A→B)
- Path B if: CEF build proves unstable on this machine, bundle/RAM exceeds budget, or alpha churn blocks delivery → fall back to Path A **with calls disabled and clearly labelled**.
- Path A if: the user waives the calls requirement (then A is the lean choice).

## Open risks
- **Path B maturity:** Tauri 3 + `tauri-runtime-cef` are alpha; CEF version bumps every 4–8 weeks (each bump = new pinned CEF + new cache key).
- **Size/RAM:** CEF adds hundreds of MB; must be measured against §8 budgets once built.
- **GTK major lock:** a Linux process can load only one GTK major; CEF (GTK4) and wry (GTK3) cannot coexist — engine choice is per-build, not per-view.
- **Human-only items remain unverified:** real mic/cam/`getDisplayMedia` grants and WhatsApp QR login/persistence — these need the physical screen, camera/mic, portal prompts, and a phone.

## What is still PENDING (blocked on host build deps + human)
1. A1/A2 layout trials, switch latency, drag smoothness, memory, 200-cycle leak re-test.
2. CEF build: bundle size, RAM (1/3/6 accounts), idle CPU, sandbox status, build time.
3. Real `getUserMedia` (mic+cam) and `getDisplayMedia` (PipeWire/ScreenCast portal).
4. WhatsApp QR login + session persistence across restart.

These require installing the WebKitGTK/GTK/CEF `-devel` packages on the host (`sudo dnf install …`) and, for CEF, a ~1.5 GB download — see `decisions.md`. Everything that could be verified without a build was verified above.