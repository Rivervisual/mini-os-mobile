#!/usr/bin/env bash
set -euo pipefail

ROOTFS_IMG="$1"
TARBALL="$2"
BLOBS_DIR="$3"
MNT_DIR="/tmp/mi8937_rootfs_mnt"

QEMU_BIN="$(command -v qemu-aarch64-static || command -v qemu-aarch64 || true)"
if [ -z "$QEMU_BIN" ]; then
    echo "[rootfs] Installing qemu-user in WSL..."
    apt-get update -qq
    apt-get install -y -qq qemu-use
    QEMU_BIN="$(command -v qemu-aarch64-static || command -v qemu-aarch64)"
fi

echo "[rootfs] Creating 3072 MB sparse ext4 image at $ROOTFS_IMG..."
rm -f "$ROOTFS_IMG"
truncate -s 3072M "$ROOTFS_IMG"
mkfs.ext4 -F -L "rust-os-rootfs" "$ROOTFS_IMG" >/dev/null

rm -rf "$MNT_DIR"
mkdir -p "$MNT_DIR"
mount -o loop "$ROOTFS_IMG" "$MNT_DIR"

cleanup() {
    umount "$MNT_DIR/dev" 2>/dev/null || true
    umount "$MNT_DIR/proc" 2>/dev/null || true
    umount "$MNT_DIR/sys" 2>/dev/null || true
    umount "$MNT_DIR" 2>/dev/null || true
    rm -rf "$MNT_DIR"
}
trap cleanup EXIT

echo "[rootfs] Extracting Alpine aarch64 minirootfs..."
tar -xzf "$TARBALL" -C "$MNT_DIR"

QEMU_NAME="$(basename "$QEMU_BIN")"
cp "$QEMU_BIN" "$MNT_DIR/usr/bin/$QEMU_NAME"
cp /etc/resolv.conf "$MNT_DIR/etc/resolv.conf" 2>/dev/null || echo "nameserver 1.1.1.1" > "$MNT_DIR/etc/resolv.conf"

mount --bind /dev "$MNT_DIR/dev"
mount --bind /proc "$MNT_DIR/proc"
mount --bind /sys "$MNT_DIR/sys"

echo "[rootfs] Installing Mi8937 hardware, Wayland & Mesa GPU..."
chroot "$MNT_DIR" "/usr/bin/$QEMU_NAME" /bin/sh -c "
    apk update &&
    apk add --no-cache wpa_supplicant iw alsa-utils v4l-utils libqmi iproute2 \
        wayland-libs-client mesa-dri-gallium mesa-egl mesa-gles seatd weston \
        dbus nftables iptables curl ca-certificates
"

echo "[rootfs] Copying Mi8937 audio & wifi configs..."
mkdir -p "$MNT_DIR/etc/mi8937/audio" "$MNT_DIR/etc/mi8937/wifi"
cp "$BLOBS_DIR"/audio/* "$MNT_DIR/etc/mi8937/audio/" 2>/dev/null || true
cp "$BLOBS_DIR"/wifi/* "$MNT_DIR/etc/mi8937/wifi/" 2>/dev/null || true

rm -f "$MNT_DIR/usr/bin/$QEMU_NAME"
echo "[OK] rootfs.img siap: $ROOTFS_IMG"
