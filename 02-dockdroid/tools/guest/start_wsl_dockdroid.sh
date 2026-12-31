#!/bin/sh
# Jalankan DockDroid + Brave Browser langsung di WSL2 (os-project) + WSLg native!
# Tanpa QEMU, tanpa WHPX, tanpa Weston terpisah: HWC Android langsung ke /mnt/wslg/runtime-dir/wayland-0.
set -u

export PATH=/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin
DD_BIN="/mnt/e/1. Project/031 Xiaomi 3S/02-dockdroid/target/x86_64-unknown-linux-musl/release/dockdroid"
if [ ! -x "$DD_BIN" ]; then
  DD_BIN="/root/dockdroid"
fi
if [ ! -x "$DD_BIN" ]; then
  echo "[ERR] Binary dockdroid tidak ditemukan."
  exit 1
fi

echo "[1/5] Preparing BinderFS & runtime directories..."
mkdir -p /dev/binderfs /run/dockdroid /var/lib/dockdroid/root /run/user/0/pulse
chmod 755 /run /run/dockdroid /run/user/0 2>/dev/null || true
if ! mountpoint -q /dev/binderfs 2>/dev/null; then
  mount -t binder binder /dev/binderfs
fi
ln -sf /dev/binderfs/binder /dev/binder
ln -sf /dev/binderfs/hwbinder /dev/hwbinder
ln -sf /dev/binderfs/vndbinder /dev/vndbinder
chmod 666 /dev/binderfs/binder /dev/binderfs/hwbinder /dev/binderfs/vndbinder 2>/dev/null || true

# Pastikan WSLg Wayland socket tersedia
WL_SOCK="/mnt/wslg/runtime-dir/wayland-0"
PA_SOCK="/mnt/wslg/PulseServer"
if [ ! -S "$WL_SOCK" ]; then
  echo "[ERR] WSLg Wayland socket tidak ditemukan di $WL_SOCK"
  exit 1
fi
chmod 666 "$WL_SOCK" 2>/dev/null || true

# Hentikan instance dockdroid lama jika ada
OLD_GPID=$(cat /run/dockdroid/guest.pid 2>/dev/null || echo "")
if [ -n "$OLD_GPID" ]; then
  kill -9 "$OLD_GPID" 2>/dev/null || true
fi
killall dockdroid 2>/dev/null || true
rm -f /run/dockdroid/guest.pid /run/dockdroid/ctl
sleep 0.3

echo "[2/5] Starting control socket..."
python3 -c "import socket,os,time; p='/run/dockdroid/ctl'; os.path.exists(p) and os.unlink(p); s=socket.socket(socket.AF_UNIX); s.bind(p); s.listen(1); c,_=s.accept(); time.sleep(86400)" </dev/null >/tmp/ctl-wsl.log 2>&1 &
sleep 0.3

# Prop untuk WSL2 (12 GB RAM, 16 core, WSLg native Wayland)
cp /var/lib/dockdroid/dockdroid.prop /tmp/dd-wsl.prop 2>/dev/null || touch /tmp/dd-wsl.prop
cat >> /tmp/dd-wsl.prop <<'EOF'
# === DockDroid WSL2 tuning ===
ro.config.low_ram=false
ro.sys.fw.bg_apps_limit=12
dalvik.vm.heapstartsize=8m
dalvik.vm.heapgrowthlimit=192m
dalvik.vm.heapsize=512m
dalvik.vm.heapminfree=2m
dalvik.vm.heapmaxfree=8m
dalvik.vm.heaptargetutilization=0.75
ro.statsd.enable=false
persist.traced.enable=0
persist.logd.size=64K
persist.waydroid.multi_windows=false
qemu.hw.mainkeys=1
EOF

echo "[3/5] Starting DockDroid container (direct -> WSLg wayland-0)..."
"$DD_BIN" start \
  --system /var/lib/dockdroid/images/system.img \
  --vendor /var/lib/dockdroid/images/vendor.img \
  --data /var/lib/dockdroid/data \
  --run /run/dockdroid \
  --root /var/lib/dockdroid/root \
  --prop /tmp/dd-wsl.prop \
  --wayland-sock "$WL_SOCK" \
  --pulse-sock "$PA_SOCK" \
  --init /init \
  --freeze-delay-ms 1500 \
  --strip-lite \
  --net \
  </dev/null >/tmp/dd-wsl.log 2>&1 &

i=0
while [ $i -lt 30 ]; do
  [ -s /run/dockdroid/guest.pid ] && break
  sleep 0.2; i=$((i+1))
done
GPID=$(cat /run/dockdroid/guest.pid 2>/dev/null || echo "")
if [ -z "$GPID" ]; then
  echo "[ERR] guest.pid tidak muncul. Cek /tmp/dd-wsl.log:"
  cat /tmp/dd-wsl.log
  exit 1
fi
echo "      guest pid = $GPID"

echo "[4/5] Waiting for Android sys.boot_completed=1..."
j=0; BOOT=""
while [ $j -lt 90 ]; do
  BOOT=$("$DD_BIN" exec "$GPID" /system/bin/getprop sys.boot_completed 2>/dev/null | tr -d '\r\n')
  if [ "$BOOT" = "1" ]; then
    echo "      Android READY di WSL2 dalam ${j}s!"
    break
  fi
  sleep 1; j=$((j+1))
done
if [ "$BOOT" != "1" ]; then
  echo "[ERR] Android belum selesai boot. Cek /tmp/dd-wsl.log:"
  cat /tmp/dd-wsl.log
  exit 1
fi

echo "[5/5] Launching Brave Browser (native WSLg window)..."
"$DD_BIN" exec "$GPID" /system/bin/service call waydroidplatform 2 s16 waydroid.active_apps s16 com.brave.browser || true
"$DD_BIN" exec "$GPID" /system/bin/service call waydroidplatform 7 s16 com.brave.browser || true
echo "=== DONE! Brave aktif di jendela WSLg Windows (tanpa QEMU!) ==="
