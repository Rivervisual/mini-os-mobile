#!/usr/bin/env bash
set -euo pipefail

IMG="/mnt/e/1. Project/031 Xiaomi 3S/01-ports-target/devices/mi8937/images/rootfs.img"
MNT="/tmp/mnt_shrink"
SYS_MNT="/tmp/mnt_sys"
mkdir -p "$MNT" "$SYS_MNT"

cleanup() {
    umount "$SYS_MNT" 2>/dev/null || true
    umount "$MNT" 2>/dev/null || true
}
trap cleanup EXIT

mount -o loop "$IMG" "$MNT"
rm -f "$MNT/root/Brave.apk" "$MNT/var/lib/dockdroid/data/local/tmp/Brave.apk"

SYS="$MNT/var/lib/dockdroid/images/system.img"
e2fsck -f -p "$SYS" >/dev/null || true
mount -o loop,rw "$SYS" "$SYS_MNT"
for dir in \
    "$SYS_MNT/system/app" \
    "$SYS_MNT/system/priv-app" \
    "$SYS_MNT/system/product/app" \
    "$SYS_MNT/system/product/priv-app" \
    "$SYS_MNT/system/system_ext/app" \
    "$SYS_MNT/system/system_ext/priv-app"; do
    if [ -d "$dir" ]; then
        for app in Jelly Eleven Etar Gallery2 DeskClock ExactCalculator Recorder Aperture Email Exchange2 BasicDreams PhotoTable LiveWallpapersPicker WallpaperBackup; do
            rm -rf "$dir/$app"
        done
    fi
done
rm -rf "$SYS_MNT/system/media/audio/ringtones" "$SYS_MNT/system/media/audio/alarms" "$SYS_MNT/system/media/audio/notifications"
umount "$SYS_MNT"
e2fsck -f -p "$SYS" >/dev/null || true
resize2fs -M "$SYS"
echo "system.img size: $(ls -lh "$SYS")"

umount "$MNT"
e2fsck -f -p "$IMG" >/dev/null || true
resize2fs -M "$IMG"
CUR_SZ=$(stat -c%s "$IMG")
NEW_SZ=$((CUR_SZ + 512*1024*1024))
truncate -s "$NEW_SZ" "$IMG"
resize2fs "$IMG" >/dev/null
echo "rootfs.img final size: $(ls -lh "$IMG")"
