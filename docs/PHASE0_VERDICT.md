# Phase 0 Verdict — Engine Selection

**Status:** DECIDED — Path B (CEF) confirmed on real hardware
**Date:** 2026-11-22
**Host tested:** Fedora Linux 45 Workstation, kernel 7.3.4-300.fc45, **GNOME Shell 51.1**, GTK 4.24.1, libadwaita 1.10.0, libsoup3 3.8.1, libportal-gtk4 0.11.0, **WebKitGTK 2.54.2 (4.1 + 6.0)**, Intel Iris Xe (Mesa 26.2.7), Wayland session (no X11).

> Deviation from the brief's assumptions (see `decisions.md`): the brief targeted Fedora 44 / GNOME 50 / libadwaita 1.9; the machine is Fedora 45 / GNOME 51.1 / libadwaita 1.10. Findings are on the newer stack.

## How this was tested
Real engines were run on the host's live Wayland session.
- **WebKitGTK**: `scripts/phase0_webrtc_probe.py`, `scripts/phase0_isolation_probe.py` (GObject-introspection, no `-devel` needed).
- **CEF**: a real **Tauri 3 + `tauri-runtime-cef` 3.0.0-alpha.7** app (`spikes/cef-probe/`, Chromium 154) built and run on the host; the page's console output captured via `WebviewWindowBuilderCefExt::on_console_message`; perf via `scripts/phase0_measure_cef.sh`.
- Corroborated with binary inspection (`nm`/`strings`) and crates.io / upstream sources.

## Test results

| # | Test | Result |
|---|------|--------|
| 1 | WebKitGTK `typeof RTCPeerConnection` (secure origin) | **FAIL — `undefined`** (4.1 and 6.0 built with `ENABLE_WEB_RTC=OFF`) |
| 2 | WebKitGTK `enable-webrtc=TRUE` | **FAIL — no-op**, still `undefined` |
| 3 | WebKitGTK getUserMedia/getDisplayMedia/enumerateDevices | present (`function`) but unusable for calls without `RTCPeerConnection` |
| 4 | Per-account session isolation (WebKit) | **PASS** — cookie + localStorage isolated across two `WebContext`s |
| 5 | **CEF Chromium 154 `RTCPeerConnection` etc.** | **PASS — all `function`** (RTCPeerConnection, RTCSessionDescription, RTCIceCandidate, MediaStream, getUserMedia, getDisplayMedia, enumerateDevices); `isSecureContext: true`; UA `Chrome/154.0.0.0` |
| 6 | CEF bundle size (on disk) | **1.5 GB** (libcef.so + resources) |
| 7 | CEF memory, one window | **~1.03 GB RSS** across 8 processes (browser ~374 MB + 5 pre-forked zygotes + utility) |
| 8 | CEF idle CPU, one window (static page, debug) | **~1 core** in the browser process — **FLAGGED** (see risks) |
| 9 | CEF sandbox | Disabled for probe (no setuid `chrome-sandbox`; unprivileged userns available ⇒ `Auto` likely works) |
| 10 | CEF build time | full (incl. CEF download + deps) ~10 min; incremental 5–30 s |

### The decisive contrast (real hardware)
- **WebKitGTK 2.54.2**: `RTCPeerConnection === undefined` on the secure `https://web.whatsapp.com` origin even with `enable-webrtc=TRUE`. ⇒ **No calls.**
- **CEF Chromium 154**: `RTCPeerConnection === "function"` (and the whole WebRTC/media stack). ⇒ **Calls feasible.**

`getUserMedia`/`getDisplayMedia` presence is not enough on WebKit: WhatsApp calls need `RTCPeerConnection` to negotiate media, which is compiled out. Enabling it would require bundling a custom WebKitGTK built with `-DENABLE_WEB_RTC=ON -DUSE_GSTREAMER_WEBRTC=ON` + GStreamer webrtc/nice/dtls/srtp — not viable for a distributed desktop app.

## Version pins (verified 2026-11-22, crates.io)
- **Path B (chosen):** `tauri` **3.0.0-alpha.6** (`default-features=false`, `features=["gtk4"]`), `tauri-runtime-cef` **3.0.0-alpha.7**, `tauri-build` **3.0.0-alpha.4**, `cef` **154.5.0** (Chromium 154), `gtk4` 0.11.5. Host deps: `gtk4-devel libadwaita-devel libsoup3-devel`.
- **Path A (fallback):** `tauri` 2.12.7, `wry` 0.57.3 (fixes the WebKit IPC-handler leak; injects `window.ipc` only when a handler exists), `webkit2gtk` 2.0.2, `gtk` 0.18. Host deps: `gtk3-devel webkit2gtk4.1-devel libsoup3-devel`.

## Verdict
**PRIMARY (confirmed): Path B — CEF (Chromium 154) via Tauri 3 (`tauri-runtime-cef` 3.0.0-alpha.7).**
It is the **only** engine that satisfies the hard requirement that voice/video/group calls and screen share work (§1.4, §5.4). Its Linux stack is **GTK4 + libadwaita**, matching the GNOME 50/51-native shell requirement better than wry's GTK3. Confirmed working: full WebRTC + media APIs on the real secure context.

**FALLBACK: Path A — wry / WebKitGTK 2.54.2 (GTK3)**, for a calls-optional variant only, with an explicit "calls unavailable in this build" banner + Call Transfer/phone recommendation (§5.4). Smaller bundle, mature runtime.

### Fallback triggers
- **B→A**: CEF idle-CPU/memory proves unfixable within budget, bundle/RAM unacceptable, or alpha churn blocks delivery ⇒ ship Path A with calls disabled and clearly labelled.
- **A→B**: any requirement to actually place calls ⇒ B.

## Open risks (Path B)
1. **Idle CPU**: browser process spins ~1 core for a *visible* window in this environment (persisted with `--disable-gpu-vsync`; hardware GL is present). Must be resolved in Phase 1 — primary mitigation: **offscreen/windowless rendering for hidden/warm accounts** (the app only composites the active account anyway), plus release build and re-measure on a normal session. This is a tunable runtime/rendering problem, not a capability gap.
2. **Memory/bundle**: ~1.5 GB on disk, ~1 GB base RSS for one window (pre-forked zygotes dominate). Multi-account shares the browser process (per-account ≈ one renderer), but base cost is high; must be budgeted against §8.
3. **Alpha maturity**: Tauri 3 + CEF are alpha; CEF bumps every 4–8 weeks (each = new pinned CEF + cache key).
4. **GTK major lock**: CEF (GTK4) and wry (GTK3) cannot coexist in one process — engine is per-build, not per-view.
5. **Human-only items still unverified**: real mic/cam + `getDisplayMedia` (PipeWire/ScreenCast portal) grants, and WhatsApp QR login/persistence — need the physical screen, camera/mic, portal approvals, and a phone.

## Still PENDING (needs human + more build work)
- Real `getUserMedia` (mic+cam) and `getDisplayMedia` portal grants.
- WhatsApp QR login + session persistence across restart.
- Multi-account layout/switch-latency/drag at 60 fps, memory with 1/3/6 accounts, 200-cycle create/destroy leak.
These are Phase 1–2 activities now that the engine is chosen.