#!/bin/sh
# Benchmark DockDroid di VM x86_64 (dijalankan di dalam rootfs Alpine).
# Menggunakan system.img & vendor.img Android yang SAMA PERSIS.
set -u

chmod 755 /run
mkdir -p /run/dbus /run/user/0 /run/user/0/pulse /run/dockdroid /dev/binderfs /var/lib/dockdroid/root
chmod 700 /run/user/0
touch /run/user/0/pulse/native
ln -sf /dev/binderfs/binder /dev/binder
ln -sf /dev/binderfs/hwbinder /dev/hwbinder
ln -sf /dev/binderfs/vndbinder /dev/vndbinder
chmod 666 /dev/binderfs/binder /dev/binderfs/hwbinder /dev/binderfs/vndbinder 2>/dev/null || true
export XDG_RUNTIME_DIR=/run/user/0 WAYLAND_DISPLAY=wayland-1

avail() { awk '/MemAvailable/{print $2}' /proc/meminfo; }
now()   { awk '{print $1}' /proc/uptime; }
pss()   { for p in $(pidof "$1" 2>/dev/null); do awk '/^Pss:/{s+=$2}END{print s+0}' /proc/$p/smaps_rollup 2>/dev/null; done | awk '{s+=$1}END{print s+0}'; }
cpu()   { awk '/^cpu /{print $2+$3+$4+$6+$7+$8, $5}' /proc/stat; }
busy_pct() {
  set -- $1 $(cpu); sleep $1; set -- $@ $(cpu)
  awk -v b0=$2 -v i0=$3 -v b1=$4 -v i1=$5 'BEGIN{d=(b1-b0)+(i1-i0); if(d>0) printf "%.2f", 100*(b1-b0)/d; else print 0}'
}

A0=$(avail)
echo "BASE_AVAIL_KB=$A0"

weston --backend=headless --renderer=pixman --width=720 --height=1280 --socket=wayland-1 --no-config </dev/null >/tmp/weston.log 2>&1 &
sleep 2
AW=$(avail)
echo "AFTER_WESTON_AVAIL_KB=$AW"

# Buat ctl socket dummy supaya dockdroid masuk ke loop utama.
# (Kita cukup listen di unix socket menggunakan python3 hanya selama socket dibuat, atau langsung matikan.)
python3 -c "import socket,os; p='/run/dockdroid/ctl'; os.path.exists(p) and os.unlink(p); s=socket.socket(socket.AF_UNIX); s.bind(p); s.listen(1); c,_=s.accept(); import time; time.sleep(600)" </dev/null >/tmp/ctl.log 2>&1 &
CTL_PID=$!
sleep 0.5

# Siapkan prop file DockDroid tanpa daemon Python.
cp /var/lib/dockdroid/dockdroid.prop /tmp/dd.prop 2>/dev/null || touch /tmp/dd.prop
cat >> /tmp/dd.prop <<'EOF'
# === DockDroid Low-RAM tuning ===
ro.config.low_ram=true
ro.sys.fw.bg_apps_limit=4
dalvik.vm.heapstartsize=8m
dalvik.vm.heapgrowthlimit=128m
dalvik.vm.heapsize=256m
dalvik.vm.heapminfree=2m
dalvik.vm.heapmaxfree=8m
dalvik.vm.heaptargetutilization=0.75
ro.statsd.enable=false
persist.traced.enable=0
persist.logd.size=64K
EOF

TS=$(now)
/var/lib/dockdroid/dockdroid start \
  --system /var/lib/dockdroid/images/system.img \
  --vendor /var/lib/dockdroid/images/vendor.img \
  --data /var/lib/dockdroid/data \
  --run /run/dockdroid \
  --root /var/lib/dockdroid/root \
  --prop /tmp/dd.prop \
  --wayland-sock /run/user/0/wayland-1 \
  --pulse-sock /run/user/0/pulse/native \
  --init /init \
  --freeze-delay-ms 1500 \
  --strip-lite \
  --net \
  </dev/null >/tmp/dd.log 2>&1 &
DD_PID=$!

# Tunggu guest.pid muncul
i=0
while [ $i -lt 30 ]; do
  [ -s /run/dockdroid/guest.pid ] && break
  sleep 0.2; i=$((i+1))
done
GPID=$(cat /run/dockdroid/guest.pid 2>/dev/null || echo "")
echo "GPID=$GPID"
echo "DD_PID=$DD_PID"

if [ -z "$GPID" ] || ! kill -0 "$GPID" 2>/dev/null; then
  echo "BOOT_COMPLETED=0"
  echo "DD_LOG_BEGIN"; cat /tmp/dd.log; echo "DD_LOG_END"
echo "NET_CHECK_BEGIN"
ip addr show dock0 2>&1 || true
cat /proc/sys/net/ipv4/ip_forward 2>&1 || true
echo "NET_CHECK_END"
  exit 1
fi

# Debug info cepat
echo "OVERLAY_BEGIN"; ls -laR /var/lib/dockdroid/overlays 2>/dev/null; echo "OVERLAY_END"
echo "BINDER_DEV_BEGIN"; ls -la /dev/binder* /dev/binderfs 2>/dev/null; echo "BINDER_DEV_END"

# Tunggu proses Android stabil / sys.boot_completed (hindari Alpine nsenter yg segfault!)
j=0; BOOT=""
while [ $j -lt 90 ]; do
  if ! kill -0 "$GPID" 2>/dev/null || grep -q '^State:[[:space:]]*Z' "/proc/$GPID/status" 2>/dev/null; then
    echo "GUEST_EXITED=1 (at ${j}s)"
    break
  fi
  if [ $((j % 5)) -eq 0 ]; then
    echo "[t=${j}s] $(ps -o pid,args 2>/dev/null | grep -E 'servicemanager|system_server|surfaceflinger|zygote' | grep -v grep | wc -l) core procs"
  fi
  # Deteksi selesai boot: cek pesan kernel init sys.boot_completed=1 (tanpa nsenter).
  if dmesg | grep -q 'processing action (sys.boot_completed=1)'; then
    BOOT="1"
    break
  fi
  sleep 1; j=$((j+1))
done
T1=$(now)
echo "BOOT_COMPLETED=${BOOT:-0}"
echo "T_BOOT_S=$(awk -v a=$T1 -v b=$TS 'BEGIN{printf "%.1f", a-b}')"
echo "DD_LOG_BEGIN"; cat /tmp/dd.log; echo "DD_LOG_END"
echo "NET_CHECK_BEGIN"
ip addr show dock0 2>&1 || true
cat /proc/sys/net/ipv4/ip_forward 2>&1 || true
echo "NET_CHECK_END"

if [ "${BOOT:-0}" = "1" ]; then
  sleep 15
  A1=$(avail)
  echo "ANDROID_AVAIL_KB=$A1"
  echo "ANDROID_USED_KB=$((AW - A1))"
  echo "TOTAL_USED_KB=$((A0 - A1))"
  echo "PSS_dockdroid_KB=$(pss dockdroid)"
  echo "PSS_weston_KB=$(pss weston)"
  echo "ZYGOTE_PROCS_BEGIN"
  ps -o pid,vsz,rss,args 2>/dev/null | grep -iE 'zygote' | grep -v grep || true
  echo "ZYGOTE_PROCS_END"
  echo "TOP_PSS_BEGIN"
  for d in /proc/[0-9]*; do
    p=$(basename "$d")
    mem=$(awk '/^Pss:/{s+=$2}END{print s+0}' "$d/smaps_rollup" 2>/dev/null || echo 0)
    [ "$mem" -gt 10000 ] 2>/dev/null && echo "$mem $(tr '\0' ' ' < "$d/cmdline" 2>/dev/null | cut -c1-60)"
  done | sort -rn | head -12
  echo "TOP_PSS_END"
  echo "CPU_IDLE_ACTIVE_PCT=$(busy_pct 10)"
  echo "FROZEN_TEST_BEGIN"
  echo 1 > /sys/fs/cgroup/dockdroid/android/cgroup.freeze
  sleep 3
  echo "CPU_FROZEN_PCT=$(busy_pct 10)"
  echo "FROZEN_AVAIL_KB=$(avail)"
  echo 0 > /sys/fs/cgroup/dockdroid/android/cgroup.freeze
  echo "FROZEN_TEST_END"
fi

echo "DD_BENCH_DONE=1"
kill "$DD_PID" "$CTL_PID" 2>/dev/null || true
