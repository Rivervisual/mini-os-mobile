#!/bin/sh
set -u

killall -9 os-init 2>/dev/null || true
if [ -f /sys/fs/cgroup/dockdroid/android/cgroup.freeze ]; then
    echo 0 > /sys/fs/cgroup/dockdroid/android/cgroup.freeze 2>/dev/null || true
fi
if [ -f /sys/fs/cgroup/dockdroid/android/cgroup.kill ]; then
    echo 1 > /sys/fs/cgroup/dockdroid/android/cgroup.kill 2>/dev/null || true
fi
if [ -s /run/dockdroid/guest.pid ]; then
    kill -9 "$(cat /run/dockdroid/guest.pid 2>/dev/null)" 2>/dev/null || true
fi
killall -9 dockdroid dnsmasq 2>/dev/null || true
rm -f /run/dockdroid/guest.pid /run/dockdroid/boot_ok /run/dockdroid/dnsmasq.pid

mkdir -p /dev/binderfs /run/dockdroid /run/user/0/pulse /var/lib/dockdroid
mountpoint -q /dev/binderfs || mount -t binder binder /dev/binderfs
ln -sf /dev/binderfs/binder /dev/binder
ln -sf /dev/binderfs/hwbinder /dev/hwbinder
ln -sf /dev/binderfs/vndbinder /dev/vndbinder
chmod 666 /dev/binderfs/binder /dev/binderfs/hwbinder /dev/binderfs/vndbinder 2>/dev/null || true

# Tunggu WSLg socket AND RDP/RAIL WM benar-benar siap (menghindari race cold-start 0x0).
i=0
while [ $i -lt 30 ]; do
    if [ -S /mnt/wslg/runtime-dir/wayland-0 ] && grep -q "created wm" /mnt/wslg/weston.log 2>/dev/null; then
        break
    fi
    sleep 0.5
    i=$((i + 1))
done

cp '/mnt/e/1. Project/031 Xiaomi 3S/02-dockdroid/target/x86_64-unknown-linux-musl/release/dockdroid' /var/lib/dockdroid/dockdroid
chmod +x /var/lib/dockdroid/dockdroid

export XDG_RUNTIME_DIR=/mnt/wslg/runtime-dir
export WAYLAND_DISPLAY=wayland-0
exec '/mnt/e/1. Project/031 Xiaomi 3S/04-mini-os/target/x86_64-unknown-linux-musl/release/os-init' --wslg
