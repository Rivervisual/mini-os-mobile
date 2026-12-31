#!/bin/sh
# Auto-start Mini OS + GPU Mali-G76 MC4 di Redmi Note 8 Pro (begonia)
# Dipanggil otomatis oleh /init (boot-minios-begonia-auto.img)
set +e

CACHE=/mnt/cache/minios
G=/gpuroot-real
LOG=/tmp/compositor.log

echo "[autostart] memulai Mini OS dari $CACHE..."

# 1. Populate /dev nodes & fix permissions
/bin/busybox mdev -s 2>/dev/null || true
if [ ! -c /dev/null ]; then
  rm -f /dev/null
  mknod -m 666 /dev/null c 1 3
fi
chmod 666 /dev/null /dev/zero /dev/urandom /dev/mali0 /dev/ion /dev/fb0 /dev/binder /dev/hwbinder /dev/vndbinder 2>/dev/null || true

# 2. Wait briefly for UFS partitions (sdc39=vendor, sdc40=system)
for i in 1 2 3 4 5 6 7 8 9 10; do
  [ -b /dev/sdc39 ] && [ -b /dev/sdc40 ] && break
  /bin/busybox mdev -s 2>/dev/null || true
  sleep 0.5
done

# 3. Copy runtime files into RAM rootfs
mkdir -p /etc /run /root/gpu /var/lib/dockdroid/images $G
cp -f "$CACHE/device.toml" /etc/device.toml
cp -f "$CACHE/os-init" /os-init
chmod 755 /os-init
ln -sf /dev/sdc39 /var/lib/dockdroid/images/vendor.img

# 4. Mount Android 10 system + vendor (read-only) + APEX runtime
grep -q " $G " /proc/mounts || mount -t ext4 -o ro,noload /dev/sdc40 $G
grep -q " $G/vendor " /proc/mounts || mount -t ext4 -o ro,noload /dev/sdc39 $G/vendor
grep -q " $G/mnt " /proc/mounts || mount -t tmpfs tmpfs $G/mnt
grep -q " $G/dev " /proc/mounts || mount --bind /dev $G/dev
grep -q " $G/proc " /proc/mounts || mount --bind /proc $G/proc
grep -q " $G/sys " /proc/mounts || mount --bind /sys $G/sys

if ! grep -q " $G/apex " /proc/mounts; then
  mount -t tmpfs tmpfs $G/apex
  for d in com.android.conscrypt com.android.media com.android.media.swcodec com.android.resolv com.android.tzdata; do
    mkdir -p "$G/apex/$d"
    mount --bind "$G/system/apex/$d" "$G/apex/$d" 2>/dev/null || true
  done
  mkdir -p "$G/apex/com.android.runtime"
  mount --bind "$G/system/apex/com.android.runtime.release" "$G/apex/com.android.runtime" 2>/dev/null || true
fi

# 5. Copy compositor & envd into /gpuroot-real/mnt
cp -f "$CACHE/envd" "$G/mnt/envd"
cp -f "$CACHE/compositor" "$G/mnt/compositor"
chmod 755 "$G/mnt/envd" "$G/mnt/compositor"

# 6. Prepare properties & Android 10 HIDL services for Mali-G76
rm -rf "$G/dev/__properties__" /run/os-renderer.log /run/os-gpu.log
: > "$LOG"
export LD_LIBRARY_PATH=/vendor/lib64:/vendor/lib64/egl:/vendor/lib64/hw:/system/lib64:/apex/com.android.runtime/lib64/bionic:/apex/com.android.vndk.current/lib64

chroot "$G" /mnt/envd \
  ro.hardware.gralloc=mt6785 ro.hardware.egl=mali \
  hwservicemanager.ready=true servicemanager.ready=true \
  /vendor/build.prop /vendor/default.prop /system/build.prop >> "$LOG" 2>&1 || true

chroot "$G" /system/bin/hwservicemanager >> "$LOG" 2>&1 &
chroot "$G" /system/bin/servicemanager >> "$LOG" 2>&1 &
sleep 1
chroot "$G" /vendor/bin/hw/android.hardware.configstore@1.1-service >> "$LOG" 2>&1 &
sleep 1
chroot "$G" /vendor/bin/hw/android.hardware.graphics.allocator@2.0-service >> "$LOG" 2>&1 &
sleep 1

# 7. Write compositor launcher for os-init
cat > /root/gpu/start.sh << 'EOF'
#!/bin/sh
exec 3>&1 1>&2
G=/gpuroot-real
export LD_LIBRARY_PATH=/vendor/lib64:/vendor/lib64/egl:/vendor/lib64/hw:/system/lib64:/apex/com.android.runtime/lib64/bionic:/apex/com.android.vndk.current/lib64
export GFX_EGL=auto
export GFX_NO_AHB=0
export GFX_DISPLAY_NODE=/dev/fb0
export GFX_PANEL=1080x2340
export GFX_CANVAS=720x1560
exec chroot $G /mnt/compositor 1>&3 2>> /tmp/compositor.log
EOF
chmod 755 /root/gpu/start.sh

# 8. Turn backlight on & launch Mini OS
echo 1400 > /sys/class/leds/lcd-backlight/brightness 2>/dev/null || true
DISPLAY_BACKEND=hwc GFX_DISPLAY_NODE=/dev/fb0 GFX_EGL=auto /os-init > /os-init.log 2>&1 &
echo "[autostart] os-init launched (pid=$!)"
