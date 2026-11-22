#!/usr/bin/env sh
# Host build helper for AR Whatsapp Manager.
#
# The project lives on a fuseblk (NTFS/exFAT) drive where cargo's target/ dir
# misbehaves (case-insensitivity, hardlink/symlink limits, slow). Build artifacts
# therefore go to a native btrfs path via CARGO_TARGET_DIR. Source stays put.
#
# Usage (from the host, e.g. via flatpak-spawn --host):
#   flatpak-spawn --host sh scripts/build-host.sh build --release
#   flatpak-spawn --host sh scripts/build-host.sh run --bin phase0_runner
set -eu

export PATH="$HOME/.cargo/bin:$PATH"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$HOME/.cache/arwm/target}"

ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
cd "$ROOT/src-tauri"

echo "[build-host] target dir: $CARGO_TARGET_DIR"
echo "[build-host] cargo:      $(command -v cargo) ($(cargo --version))"
exec cargo "$@"