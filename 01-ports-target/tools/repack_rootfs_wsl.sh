#!/usr/bin/env bash
set -euo pipefail

OLD="/mnt/e/1. Project/031 Xiaomi 3S/01-ports-target/devices/mi8937/images/rootfs.img"
NEW="/mnt/e/1. Project/031 Xiaomi 3S/01-ports-target/devices/mi8937/images/rootfs_new.img"
M_OLD="/tmp/mnt_old_rfs"
M_NEW="/tmp/mnt_new_rfs"
mkdir -p "$M_OLD" "$M_NEW"

cleanup() {
    umount "$M_OLD" 2>/dev/null || true
    umount "$M_NEW" 2>/dev/null || true
}
trap cleanup EXIT

mount -o loop,ro "$OLD" "$M_OLD"
USED_MB=$(du -sm "$M_OLD" | awk '{print $1}')
TARGET_MB=$((USED_MB + 512))
echo "Actual used: ${USED_MB} MB -> Creating compact image: ${TARGET_MB} MB"

rm -f "$NEW"
truncate -s "${TARGET_MB}M" "$NEW"
mkfs.ext4 -F -L "rust-os-rootfs" "$NEW" >/dev/null
mount -o loop "$NEW" "$M_NEW"
cp -a "$M_OLD"/. "$M_NEW"/

umount "$M_NEW"
umount "$M_OLD"
mv -f "$NEW" "$OLD"
ls -lh "$OLD"
