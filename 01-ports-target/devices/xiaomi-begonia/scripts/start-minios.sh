#!/bin/sh
# Auto-start Mini OS + GPU Mali-G76 MC4 di Redmi Note 8 Pro (begonia)
# Dipanggil otomatis oleh /init (boot-minios-begonia-auto.img)
set +e

CACHE=/mnt/cache/minios
G=/gpuroot-real
LOG=/tmp/compositor.log

echo "[autostart] memulai Mini OS dari $CACHE..."

# Helper: jaga permission node penting (mdev -s mereset ke 0660 root:root!)
fix_dev_perms() {
  chmod 666 /dev/null /dev/zero /dev/urandom /dev/mali0 /dev/ion /dev/fb0 \
    /dev/binder /dev/hwbinder /dev/vndbinder \
    /dev/hbinder /dev/hhwbinder /dev/hvndbinder \
    /dev/wmtWifi /dev/wmtdetect /dev/stpwmt \
    /dev/stpbt /dev/stpgps /dev/fm \
    /dev/vhci /dev/rfkill /dev/uhid 2>/dev/null || true
}

# 1. Populate /dev nodes & fix permissions
/bin/busybox mdev -s 2>/dev/null || true
if [ ! -c /dev/null ]; then
  rm -f /dev/null
  mknod -m 666 /dev/null c 1 3
fi
fix_dev_perms

# 2. Wait briefly for UFS partitions (sdc39=vendor, sdc40=system)
for i in 1 2 3 4 5 6 7 8 9 10; do
  [ -b /dev/sdc39 ] && [ -b /dev/sdc40 ] && break
  /bin/busybox mdev -s 2>/dev/null || true
  sleep 0.5
done
fix_dev_perms

# 3. Copy runtime files into RAM rootfs
mkdir -p /etc /run /root/gpu /mnt/userdata /var/lib/dockdroid/images $G
cp -f "$CACHE/device.toml" /etc/device.toml
cp -f "$CACHE/os-init" /os-init
chmod 755 /os-init
if [ -b /dev/sdc46 ]; then
  grep -q " /mnt/userdata " /proc/mounts || mount -t ext4 -o rw /dev/sdc46 /mnt/userdata 2>/dev/null || true
fi
if [ -d /mnt/userdata/dockdroid/images ]; then
  grep -q " /var/lib/dockdroid " /proc/mounts || mount --bind /mnt/userdata/dockdroid /var/lib/dockdroid
else
  ln -sf /dev/sdc39 /var/lib/dockdroid/images/vendor.img
fi

# 4. Mount Android 10 system + vendor (read-only) + APEX runtime
grep -q " $G " /proc/mounts || mount -t ext4 -o ro,noload /dev/sdc40 $G
grep -q " $G/vendor " /proc/mounts || mount -t ext4 -o ro,noload /dev/sdc39 $G/vendor
grep -q " $G/mnt " /proc/mounts || mount -t tmpfs tmpfs $G/mnt
# Mount kalibrasi nvdata (sdc8) & nvcfg (sdc7) read-only untuk driver CONSYS/Wi-Fi
mkdir -p "$G/mnt/vendor/nvdata" "$G/mnt/vendor/nvcfg"
if [ -b /dev/sdc8 ]; then
  grep -q " $G/mnt/vendor/nvdata " /proc/mounts || mount -t ext4 -o ro,noload /dev/sdc8 "$G/mnt/vendor/nvdata" 2>/dev/null || true
fi
if [ -b /dev/sdc7 ]; then
  grep -q " $G/mnt/vendor/nvcfg " /proc/mounts || mount -t ext4 -o ro,noload /dev/sdc7 "$G/mnt/vendor/nvcfg" 2>/dev/null || true
fi
grep -q " $G/dev " /proc/mounts || mount --bind /dev $G/dev
# Isolate host GPU binder nodes if kernel exposes hbinder/hhwbinder/hvndbinder (so DockDroid owns /dev/*binder)
if [ -c /dev/hbinder ] && [ -c /dev/hhwbinder ] && [ -c /dev/hvndbinder ]; then
  chmod 666 /dev/hbinder /dev/hhwbinder /dev/hvndbinder 2>/dev/null || true
  mount --bind /dev/hbinder "$G/dev/binder" 2>/dev/null || true
  mount --bind /dev/hhwbinder "$G/dev/hwbinder" 2>/dev/null || true
  mount --bind /dev/hvndbinder "$G/dev/vndbinder" 2>/dev/null || true
fi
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
  persist.vendor.connsys.chipid=0x6785 \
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

# 9. Bring up MT6785 CONSYS Wi-Fi in background (non-blocking)
(
  mkdir -p /lib /vendor
  ln -sfn "$G/vendor/firmware" /lib/firmware
  ln -sfn "$G/vendor/firmware" /vendor/firmware
  # Start userspace firmware helper (serves /sys/class/firmware/* from vendor/firmware)
  (
    i=0
    while [ $i -lt 100 ]; do
      for d in /sys/class/firmware/*; do
        [ -d "$d" ] || continue
        f="$(basename "$d")"
        if [ -f "$G/vendor/firmware/$f" ]; then
          echo 1 > "$d/loading" 2>/dev/null || true
          cat "$G/vendor/firmware/$f" > "$d/data" 2>/dev/null || true
          echo 0 > "$d/loading" 2>/dev/null || true
        else
          echo -1 > "$d/loading" 2>/dev/null || true
        fi
        echo "[wifi-fw] $f" >> /tmp/wifi.log
      done
      sleep 0.2
      i=$((i + 1))
    done
  ) &
  # Correct Android 10 MT6785 load order: wmt_drv -> wmt_loader -> wmt_helper -> wmt_chrdev_wifi -> wlan_drv_gen4m
  # (Loading wlan_drv_gen4m before wmt_loader triggers EMI MPU violation at 0xbc140000!)
  # PENTING: selalu panggil fix_dev_perms setelah mdev -s agar /dev/null & /dev/*binder tidak kembali ke 0660!
  if [ ! -e /dev/wmtdetect ] && [ -f "$G/vendor/lib/modules/wmt_drv.ko" ]; then
    insmod "$G/vendor/lib/modules/wmt_drv.ko" >> /tmp/wifi.log 2>&1 || true
  fi
  /bin/busybox mdev -s 2>/dev/null || true
  fix_dev_perms
  if [ -x "$CACHE/prop_stub" ]; then
    cp -f "$CACHE/prop_stub" "$G/mnt/prop_stub"
    chmod 755 "$G/mnt/prop_stub"
    chroot "$G" /mnt/prop_stub /dev/socket/property_service >> /tmp/wifi.log 2>&1 &
    sleep 0.3
  fi
  if [ -e /dev/wmtdetect ]; then
    chroot "$G" /vendor/bin/wmt_loader >> /tmp/wifi.log 2>&1
    echo "[wifi] wmt_loader rc=$?" >> /tmp/wifi.log
  fi
  /bin/busybox mdev -s 2>/dev/null || true
  fix_dev_perms
  # Setelah wmt_loader selesai, set vendor.connsys.driver.ready=yes di /dev/__properties__
  # agar /vendor/bin/wmt_launcher asli lolos loop property_get().
  # (Unlink lama aman: hwservicemanager/compositor sudah memegang mmap fd lama.)
  rm -rf "$G/dev/__properties__"
  chroot "$G" /mnt/envd \
    ro.hardware.gralloc=mt6785 ro.hardware.egl=mali \
    hwservicemanager.ready=true servicemanager.ready=true \
    persist.vendor.connsys.chipid=0x6785 \
    vendor.connsys.driver.ready=yes \
    /vendor/build.prop /vendor/default.prop /system/build.prop >> /tmp/wifi.log 2>&1 || true
  ls -la /dev/stpwmt >> /tmp/wifi.log 2>&1 || true
  # Opsi A: jalankan /vendor/bin/wmt_launcher asli Xiaomi (argumen sama persis init_connectivity.rc)
  if [ -x "$G/vendor/bin/wmt_launcher" ] && [ -e /dev/stpwmt ]; then
    chroot "$G" /vendor/bin/wmt_launcher -p /vendor/firmware/ >> /tmp/wifi.log 2>&1 &
    WLP=$!
    echo "[wifi] wmt_launcher pid=$WLP" >> /tmp/wifi.log
  elif [ -x "$CACHE/wmt_helper" ] && [ -e /dev/stpwmt ]; then
    cp -f "$CACHE/wmt_helper" "$G/mnt/wmt_helper"
    chmod 755 "$G/mnt/wmt_helper"
    chroot "$G" /mnt/wmt_helper /vendor/firmware >> /tmp/wifi.log 2>&1 &
  fi
  sleep 2
  if [ ! -e /dev/wmtWifi ] && [ -f "$G/vendor/lib/modules/wmt_chrdev_wifi.ko" ]; then
    insmod "$G/vendor/lib/modules/wmt_chrdev_wifi.ko" >> /tmp/wifi.log 2>&1 || true
    insmod "$G/vendor/lib/modules/wlan_drv_gen4m.ko" >> /tmp/wifi.log 2>&1 || true
  fi
  /bin/busybox mdev -s 2>/dev/null || true
  fix_dev_perms
  sleep 2
  if [ -n "$WLP" ] && [ -d "/proc/$WLP/fd" ]; then
    echo "[wifi] wmt_launcher fds:" >> /tmp/wifi.log
    ls -la "/proc/$WLP/fd" >> /tmp/wifi.log 2>&1 || true
  fi
  if [ -e /dev/wmtWifi ]; then
    echo 1 > /dev/wmtWifi 2>> /tmp/wifi.log || true
  fi
  # Load remaining CONSYS modules (BT, GPS, FM) after WMT is up
  for m in bt_drv.ko gps_drv.ko fmradio_drv.ko; do
    if [ -f "$G/vendor/lib/modules/$m" ]; then
      insmod "$G/vendor/lib/modules/$m" >> /tmp/wifi.log 2>&1 || true
    fi
  done
  /bin/busybox mdev -s 2>/dev/null || true
  fix_dev_perms
  echo "[wifi] init sequence done" >> /tmp/wifi.log
  # 9-bt. Auto-start Bluetooth stack (stpbt_vhci + dbus-daemon + bluetoothd) jika bundle tersedia
  if [ -x "$CACHE/bt/bin/stpbt_vhci" ] && [ -e /dev/stpbt ]; then
    mkdir -p /sbin /run/dbus /var/lib /etc "$CACHE/bt/var/lib/bluetooth"
    [ -e /var/run ] || ln -sf /run /var/run
    [ -f /etc/passwd ] || echo "root:x:0:0:root:/root:/bin/sh" > /etc/passwd
    [ -f /etc/group ] || echo "root:x:0:" > /etc/group
    rm -rf /var/lib/bluetooth
    ln -sfn "$CACHE/bt/var/lib/bluetooth" /var/lib/bluetooth
    ln -sfn "$CACHE/bt/etc/bluetooth" /etc/bluetooth
    ln -sfn "$CACHE/bt/etc/dbus-1" /etc/dbus-1
    for b in bluetoothd bluetoothctl dbus-daemon rfkill stpbt_vhci; do
      [ -x "$CACHE/bt/bin/$b" ] && ln -sf "$CACHE/bt/bin/$b" "/sbin/$b"
    done
    if ! pidof stpbt_vhci >/dev/null 2>&1; then
      "$CACHE/bt/bin/stpbt_vhci" > /tmp/stpbt_vhci.log 2>&1 &
      b_wait=0
      while [ $b_wait -lt 10 ] && [ ! -e /sys/class/bluetooth/hci0 ]; do
        sleep 0.5
        b_wait=$((b_wait + 1))
      done
    fi
    "$CACHE/bt/bin/rfkill" unblock bluetooth >> /tmp/stpbt_vhci.log 2>&1 || true
    if ! pidof dbus-daemon >/dev/null 2>&1; then
      rm -f /run/dbus/pid /run/dbus/system_bus_socket
      "$CACHE/bt/bin/dbus-daemon" --config-file="$CACHE/bt/etc/dbus-1/system.conf" --fork >> /tmp/stpbt_vhci.log 2>&1 || true
    fi
    if ! pidof bluetoothd >/dev/null 2>&1; then
      "$CACHE/bt/bin/bluetoothd" -f "$CACHE/bt/etc/bluetooth/main.conf" > /tmp/bluetoothd.log 2>&1 &
    fi
  fi
  # 9a. Pasang symlink Alpine native wpa_supplicant/wpa_cli & udhcpc script jika bundle tersedia
  if [ -x "$CACHE/wifi/bin/wpa_supplicant" ]; then
    mkdir -p /sbin /usr/share/udhcpc /run/wpa_supplicant
    chmod 700 /run/wpa_supplicant
    ln -sf "$CACHE/wifi/bin/wpa_supplicant" /sbin/wpa_supplicant
    ln -sf "$CACHE/wifi/bin/wpa_cli" /sbin/wpa_cli
    if [ -x "$CACHE/wifi/bin/udhcpc.script" ]; then
      ln -sf "$CACHE/wifi/bin/udhcpc.script" /usr/share/udhcpc/default.script
    fi
  fi
  # Pastikan wlan0 selalu UP agar siap scan; auto-connect jika wpa_supplicant.conf tersedia
  ip link set wlan0 up 2>/dev/null || true
  if [ -f "$CACHE/wpa_supplicant.conf" ] && [ -x /sbin/wpa_supplicant ]; then
    mkdir -p /run/wpa_supplicant
    chmod 700 /run/wpa_supplicant
    if ! pidof wpa_supplicant >/dev/null 2>&1; then
      /sbin/wpa_supplicant -B -Dnl80211 -i wlan0 -c "$CACHE/wpa_supplicant.conf" -P /run/wpa_supplicant.pid >> /tmp/wifi.log 2>&1 || true
      w=0
      while [ $w -lt 10 ]; do
        /sbin/wpa_cli -p /run/wpa_supplicant -i wlan0 status 2>/dev/null | grep -q "wpa_state=COMPLETED" && break
        sleep 1
        w=$((w + 1))
      done
    fi
    if ! ip -4 addr show wlan0 2>/dev/null | grep -q "inet "; then
      /bin/busybox udhcpc -i wlan0 -b -q -s /usr/share/udhcpc/default.script >> /tmp/wifi.log 2>&1 || true
    fi
    /sbin/wpa_cli -p /run/wpa_supplicant -i wlan0 status >> /tmp/wifi.log 2>&1 || true
  fi
  echo "[wifi] wlan0 state: $(cat /sys/class/net/wlan0/operstate 2>/dev/null || echo missing)" >> /tmp/wifi.log
  # 9b. Persistensi NAT (ip_forward=1 + iptables MASQUERADE & FORWARD untuk dock0 <-> wlan0)
  echo 1 > /proc/sys/net/ipv4/ip_forward 2>/dev/null || true
  if command -v iptables >/dev/null 2>&1 && iptables -L -n >/dev/null 2>&1; then
    iptables -t nat -C POSTROUTING -s 192.168.250.0/24 -o wlan0 -j MASQUERADE 2>/dev/null \
      || iptables -t nat -A POSTROUTING -s 192.168.250.0/24 -o wlan0 -j MASQUERADE >> /tmp/wifi.log 2>&1 || true
    iptables -C FORWARD -i dock0 -o wlan0 -j ACCEPT 2>/dev/null \
      || iptables -A FORWARD -i dock0 -o wlan0 -j ACCEPT >> /tmp/wifi.log 2>&1 || true
    iptables -C FORWARD -i wlan0 -o dock0 -m state --state RELATED,ESTABLISHED -j ACCEPT 2>/dev/null \
      || iptables -A FORWARD -i wlan0 -o dock0 -m state --state RELATED,ESTABLISHED -j ACCEPT >> /tmp/wifi.log 2>&1 || true
  fi
  # 9c. Pastikan gpu-overlay Mali-G76 terpasang di /var/lib/dockdroid/overlays/gpu-overlay
  if [ -f "$CACHE/gpu-overlay/lib64/egl/libEGL_mali.so" ] && [ ! -f /var/lib/dockdroid/overlays/gpu-overlay/lib64/egl/libEGL_mali.so ]; then
    mkdir -p /var/lib/dockdroid/overlays/gpu-overlay
    cp -a "$CACHE/gpu-overlay/." /var/lib/dockdroid/overlays/gpu-overlay/ 2>> /tmp/wifi.log || true
  fi
  # 9d. Jalankan dhcpd_mini pada bridge dock0 begitu interface muncul
  if [ -x "$CACHE/dhcpd_mini" ]; then
    w=0
    while [ $w -lt 60 ] && [ ! -d /sys/class/net/dock0 ]; do sleep 1; w=$((w + 1)); done
    if [ -d /sys/class/net/dock0 ] && ! pidof dhcpd_mini >/dev/null 2>&1; then
      "$CACHE/dhcpd_mini" dock0 >> /tmp/dhcpd.log 2>&1 &
    fi
  fi
  # Wait for DockDroid guest.pid and ensure static IPv4 stays on eth0 (netd may flush it)
  for i in 1 2 3 4 5 6 7 8 9 10 11 12; do
    if [ -f /run/dockdroid/guest.pid ]; then
      GPID=$(cat /run/dockdroid/guest.pid 2>/dev/null)
      if [ -n "$GPID" ] && [ -x /var/lib/dockdroid/dockdroid ]; then
        /var/lib/dockdroid/dockdroid exec "$GPID" /system/bin/ip addr show eth0 2>/dev/null | grep -q "192.168.250.2" && break
        /var/lib/dockdroid/dockdroid exec "$GPID" /system/bin/ip addr add 192.168.250.2/24 dev eth0 >/dev/null 2>&1 || true
        /var/lib/dockdroid/dockdroid exec "$GPID" /system/bin/ip route add default via 192.168.250.1 dev eth0 >/dev/null 2>&1 || true
      fi
    fi
    sleep 1
  done
) &
