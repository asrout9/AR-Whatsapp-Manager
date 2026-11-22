# Performance Benchmarks

*Phase 0 note (2026-11-22): only qualitative/automated checks that need no native build have been run so far (WebRTC API probe, per-account session isolation). All quantitative rows below are still TBD — they require the host build dependencies (not installed; see `decisions.md`) plus a human for camera/mic/portal/QR steps. Numbers will be filled as each phase lands.*

## Test Environment

- **OS**: Fedora Linux 45 (Workstation), kernel 7.3.4-300.fc45, **GNOME Shell 51.1**, Wayland
- **GUI toolkit**: GTK 4.24.1, libadwaita 1.10.0, libsoup3 3.8.1
- **Engine candidates**: WebKitGTK 2.54.2 (4.1 GTK3 / 6.0 GTK4) — *WebRTC unavailable*; CEF Chromium 154 via `tauri-runtime-cef` 3.0.0-alpha.7 (GTK4)
- **CPU**: TBD
- **RAM**: TBD
- **GPU**: TBD

## Benchmarks

### Startup Time

| Metric | Target | Measured |
|--------|--------|----------|
| Process start → shell painted | < 600ms | TBD |
| Shell interactive | < 800ms | TBD |
| Last active account loaded | < 1.5s | TBD |
| All 6 accounts warmed | < 4s | TBD |

### Account Switching

| Metric | Target | Measured (p50) | Measured (p95) | Measured (p99) |
|--------|--------|----------------|----------------|----------------|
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
| With message polling | < 1% | TBD | TBD | N/A |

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
- Tauri's built-in `devtools` for frontend

## Regression Prevention

- CI runs `cargo bench` on every PR
- Performance budgets enforced in `benches/` (to be created)
- Alert on >10% regression in any metric