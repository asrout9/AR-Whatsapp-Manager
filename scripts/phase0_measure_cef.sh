#!/bin/sh
# Phase 0 Path B (CEF) measurement v2: per-process CPU/RSS + page-load count.
# Runs on the HOST (flatpak-spawn --host sh scripts/phase0_measure_cef.sh).
set -u

export WAYLAND_DISPLAY=wayland-0
export XDG_RUNTIME_DIR=/run/user/1000
export DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/1000/bus
export GDK_BACKEND=wayland

CEF_DIR=$(dirname "$(find "$HOME/.cache/arwm/target/debug/build" -name libcef.so | head -1)")
export LD_LIBRARY_PATH="$CEF_DIR:${LD_LIBRARY_PATH:-}"
BIN="$HOME/.cache/arwm/target/debug/cef-probe"

echo "BUNDLE_SIZE=$(du -sh "$CEF_DIR" | cut -f1)"

CEF_PROBE_HOLD=1 "$BIN" >/tmp/cef_hold.out 2>&1 &
PID=$!

# Let startup fully settle before sampling.
sleep 12

HZ=$(getconf CLK_TCK)
NCPU=$(nproc)

# Snapshot per-pid (ticks,rss) at t0.
snap() { for p in $(pgrep -x cef-probe 2>/dev/null); do
  t=$(awk '{print $14+$15}' "/proc/$p/stat" 2>/dev/null)
  r=$(awk '/VmRSS/{print $2}' "/proc/$p/status" 2>/dev/null)
  ty=$(tr '\0' ' ' < "/proc/$p/cmdline" 2>/dev/null | sed -n 's/.*--type=\([^ ]*\).*/\1/p')
  echo "$p $t $r ${ty:-browser}"
done; }

snap > /tmp/cef_t0.txt
sleep 8
snap > /tmp/cef_t1.txt

echo "PAGE_LOADS=$(grep -c PHASE0_CEF_RESULT /tmp/cef_hold.out)"
echo "PROCESSES=$(wc -l < /tmp/cef_t0.txt)"

# Total RSS (KB -> MB) and total CPU% (one core / total).
awk 'BEGIN{FS=" "} {rss+=$3} END{printf "TOTAL_RSS_MB=%.1f\n", rss/1024}' /tmp/cef_t0.txt

# Join t0/t1 by pid to compute deltas and per-process CPU over 8s.
awk 'NR==FNR{t[$1]=$2; next} {d=$2-t[$1]; cpu=(d/'"$HZ"')/8*100; printf "PID %s type=%s rss=%sKB cpu_one_core=%.1f%%\n",$1,$4,$3,cpu; tot+=d} END{printf "TOTAL_CPU_one_core_pct=%.1f\n",(tot/'"$HZ"')/8*100; printf "TOTAL_CPU_total_pct=%.2f\n",(tot/'"$HZ"')/8/'"$NCPU"'*100}' /tmp/cef_t0.txt /tmp/cef_t1.txt

kill "$PID" 2>/dev/null
pkill -x cef-probe 2>/dev/null
echo "DONE"