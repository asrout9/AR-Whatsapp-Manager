# Performance Benchmarks

## Test Environment

- **OS**: Fedora Linux 45 (Workstation), kernel 7.3.4-300.fc45, **GNOME Shell 51.1**, Wayland
- **GUI toolkit**: GTK 4.24.1, libadwaita 1.10.0, libsoup3 3.8.1
- **Engine (chosen)**: CEF / Chromium 154 via `tauri-runtime-cef` 3.0.0-alpha.7, Tauri 3.0.0-alpha.6, GTK4 (0.11.5)
- **CPU**: 8 logical cores (`nproc` = 8)
- **GPU**: Intel Iris Xe (TGL GT2), Mesa 26.2.7, `/dev/dri/renderD128`
- **RAM**: 15 GiB total

## Phase 0 measured — Path B (CEF), single window, DEBUG build, static page

Measured on the host via `scripts/phase0_measure_cef.sh` (CEF window held open, sampled after 12 s settle, 8 s CPU window). These are **baseline** figures for the CEF runtime itself, not the final app.

| Metric | Target | Measured | Notes |
|--------|--------|----------|-------|
| Bundle size (on disk) | — | **1.5 GB** | CEF distribution (libcef.so + resources). |
| Processes (1 window) | — | **8** | browser + 5 pre-forked zygotes + utility. |
| Total RSS (1 window) | — | **~1.03 GB** | browser ~374 MB; zygotes 90–127 MB each; utility ~124 MB. |
| Idle CPU (1 visible window) | < 1–2% | **~1 core (browser process)** | **FLAGGED** — see below. |
| Sandbox | — | Disabled for probe | no setuid `chrome-sandbox`; unprivileged userns available ⇒ `Auto` likely OK; ship setuid helper in production. |
| Build time | — | full ~10 min; incremental 5–30 s | incl. CEF download + all deps. |

### Idle-CPU flag (Path B risk)
A single visible CEF window pinned the **browser process** at ~100% of one core while all other processes were 0%. Host has hardware GL (Intel Iris Xe) yet the browser process spins; a one-off `GetVSyncParametersIfAvailable() failed` appears. `--disable-gpu-vsync` had no effect. This is a **rendering/runtime** issue (not a capability gap) and must be resolved in Phase 1:
- Primary mitigation: **offscreen/windowless rendering for hidden/warm accounts** (only the active account is composited).
- Re-measure in **release** build on a normal interactive session.
- Investigate CEF GL/vsync/ozone flags and the repeated page loads observed during the probe.

> Path A (WebKitGTK) perf is N/A for calls (no WebRTC); its text/media perf would be measured only if the calls-optional fallback is chosen.

## Budgets to enforce in later phases (template)

### Startup Time
| Metric | Target | Measured |
|--------|--------|----------|
| Process start → shell painted | < 600ms | TBD |
| Shell interactive | < 800ms | TBD |
| Last active account loaded | < 1.5s | TBD |
| All 6 accounts warmed | < 4s | TBD |

### Account Switching
| Metric | Target | p50 | p95 | p99 |
|--------|--------|-----|-----|-----|
| Click → visible | < 50ms | TBD | TBD | TBD |
| Hide previous + show next | < 30ms | TBD | TBD | TBD |
| Focus restored to composer | < 10ms | TBD | TBD | TBD |
| No white flash | 0 frames | TBD | TBD | TBD |

### Memory Usage
| Configuration | Shell (MB) | Per Account (MB) | Total (MB) |
|---------------|------------|------------------|------------|
| 1 account | TBD | TBD | TBD |
| 3 accounts | TBD | TBD | TBD |
| 6 accounts | TBD | TBD | TBD |
| 6 accounts (hibernated) | TBD | TBD | TBD |

### CPU Usage (Idle)
| State | Shell | Account (active) | Account (warm) | Account (hibernated) |
|-------|-------|------------------|----------------|----------------------|
| Idle % | < 1% | TBD | < 0.5% | 0% |

### Sidebar Drag
| Metric | Target | Measured |
|--------|--------|----------|
| Frame time (p99) | < 16.67ms | TBD |
| Dropped frames | 0 | TBD |
| Input latency | < 8ms | TBD |

### WebRTC/Call Performance
| Metric | Target | Measured |
|--------|--------|----------|
| Call setup time | < 2s | TBD |
| Video encode latency | < 50ms | TBD |
| Screen share fps | 30fps | TBD |
| Audio round-trip | < 100ms | TBD |

## Profiling Tools
- `perf record -g -- cargo run --release`
- `heaptrack` for memory
- `sysprof` for system-wide
- CEF/Chromium `chrome://tracing` and DevTools for the renderer

## Regression Prevention
- CI runs `cargo bench` on every PR
- Performance budgets enforced in `benches/` (to be created)
- Alert on >10% regression in any metric