#!/usr/bin/env bash
# Pasang runtime DockDroid lengkap (1 pintu /var/lib/dockdroid/) ke rootfs.img perangkat.
# Pemakaian: install_dockdroid_images.sh [--device <nama>] (default: mi8937)
set -euo pipefail

DEVICE="mi8937"
while [ $# -gt 0 ]; do
    case "$1" in
        --device)
            DEVICE="${2:?nama device wajib diisi setelah --device}"
            shift 2
            ;;
        *)
            echo "Argumen tidak dikenal: $1" >&2
            exit 1
            ;;
    esac
done

ROOT_OS="/mnt/e/1. Project/031 Xiaomi 3S/04-mini-os"
ROOT_DD="/mnt/e/1. Project/031 Xiaomi 3S/02-dockdroid"
DEV_DIR="/mnt/e/1. Project/031 Xiaomi 3S/01-ports-target/devices/$DEVICE"
IMG="$DEV_DIR/images/rootfs.img"
RUNTIME="$ROOT_DD/android-runtime/arm64"
if [ -d "$DEV_DIR/vendor-blobs/gpu-overlay" ]; then
    GPU_BLOB="$DEV_DIR/vendor-blobs/gpu-overlay"
else
    GPU_BLOB="$DEV_DIR/vendor-blobs/gpu-full"
fi
DD_BIN="$ROOT_DD/target/aarch64-unknown-linux-musl/release/dockdroid"
APK="$DEV_DIR/images/apks/Brave.apk"
MNT="/tmp/r_wd_mnt"

e2fsck -f -p "$IMG" >/dev/null || true
truncate -s 5120M "$IMG"
resize2fs "$IMG" >/dev/null

rm -rf "$MNT"
mkdir -p "$MNT"
mount -o loop "$IMG" "$MNT"
trap 'umount "$MNT" 2>/dev/null || true; rmdir "$MNT" 2>/dev/null || true' EXIT

DEST="$MNT/var/lib/dockdroid"
mkdir -p "$DEST/images" "$DEST/stubs" "$DEST/overlays/gpu-overlay" "$DEST/data" "$DEST/root" "$MNT/root"

# 1. Binary runner DockDroid (arm64 musl)
if [ -f "$DD_BIN" ]; then
    cp "$DD_BIN" "$DEST/dockdroid"
    chmod 755 "$DEST/dockdroid"
fi

# 2. Image Android generik (utamakan EROFS+LZ4HC jika tersedia, fallback ke ext4) & prop dasar
if [ -f "$RUNTIME/images/system.erofs.img" ]; then
    cp "$RUNTIME/images/system.erofs.img" "$DEST/images/system.img"
elif [ -f "$RUNTIME/images/system.img" ]; then
    cp "$RUNTIME/images/system.img" "$DEST/images/system.img"
else
    python3 -c "import zipfile; zipfile.ZipFile('$RUNTIME/archive/system.zip').extractall('$DEST/images')"
fi
if [ -f "$RUNTIME/images/vendor.erofs.img" ]; then
    cp "$RUNTIME/images/vendor.erofs.img" "$DEST/images/vendor.img"
elif [ -f "$RUNTIME/images/vendor.img" ]; then
    cp "$RUNTIME/images/vendor.img" "$DEST/images/vendor.img"
else
    python3 -c "import zipfile; zipfile.ZipFile('$RUNTIME/archive/vendor.zip').extractall('$DEST/images')"
fi
[ -f "$RUNTIME/dockdroid.prop" ] && cp "$RUNTIME/dockdroid.prop" "$DEST/dockdroid.prop"
[ -f "$RUNTIME/init.zygote64_only.rc" ] && cp "$RUNTIME/init.zygote64_only.rc" "$DEST/init.zygote64_only.rc"

# 3. Stub APK ringan (SystemUI + HomeStub)
cp "$RUNTIME/stubs/SystemUI.apk" "$DEST/stubs/SystemUI.apk"
cp "$RUNTIME/stubs/HomeStub.apk" "$DEST/stubs/HomeStub.apk"

# 4. Overlay hardware khusus perangkat (gpu + codec/audio/camera/bt/modem bila tersedia)
if [ -d "$GPU_BLOB" ]; then
    rm -rf "$DEST/overlays/gpu-overlay"
    mkdir -p "$DEST/overlays/gpu-overlay"
    cp -a "$GPU_BLOB/." "$DEST/overlays/gpu-overlay/"
fi
for ovl in codec-overlay audio-overlay camera-overlay bt-overlay modem-overlay; do
    SRC_OVL="$DEV_DIR/vendor-blobs/$ovl"
    if [ -d "$SRC_OVL" ]; then
        rm -rf "$DEST/overlays/$ovl"
        mkdir -p "$DEST/overlays/$ovl"
        cp -a "$SRC_OVL/." "$DEST/overlays/$ovl/"
    fi
done

[ -f "$APK" ] && cp "$APK" "$MNT/root/Brave.apk"
du -sh "$DEST" "$DEST"/*
df -h "$MNT"
