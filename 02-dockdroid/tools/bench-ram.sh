#!/bin/sh
# Cek PSS (KB) runner DockDroid dan memori sistem.
pss() { awk '/^Pss:/{s+=$2} END{print s+0}' "/proc/$1/smaps_rollup" 2>/dev/null; }
echo "== DockDroid =="
for p in $(pidof dockdroid); do echo "pid $p PSS_KB=$(pss $p)"; done
echo "== Sistem =="; free -m
[ -f /proc/pressure/memory ] && cat /proc/pressure/memory
[ -f /sys/block/zram0/mm_stat ] && echo "zram mm_stat: $(cat /sys/block/zram0/mm_stat)"
