#!/bin/sh
# Pasang microG minimal (GmsCore + FakeStore) + Aurora Store + F-Droid ke container DockDroid.
# Pastikan container DockDroid sudah READY (sys.boot_completed=1).
set -eu

DD_BIN="/root/dockdroid"
[ -x /usr/local/bin/dockdroid ] && DD_BIN="/usr/local/bin/dockdroid"
GPID=$(cat /run/dockdroid/guest.pid 2>/dev/null || echo "")
if [ -z "$GPID" ]; then
    echo "[ERR] DockDroid belum berjalan (guest.pid tidak ditemukan)."
    exit 1
fi

echo 0 > /sys/fs/cgroup/dockdroid/android/cgroup.freeze 2>/dev/null || true

TMP_DIR="/var/lib/dockdroid/data/local/tmp"
mkdir -p "$TMP_DIR"

for apk in microg-gmscore.apk microg-fakestore.apk aurora-store.apk f-droid.apk; do
    if [ -f "/root/apks/$apk" ]; then
        echo "[install] $apk ..."
        cp "/root/apks/$apk" "$TMP_DIR/$apk"
        chmod 644 "$TMP_DIR/$apk"
        "$DD_BIN" exec "$GPID" /system/bin/pm install -r -g "/data/local/tmp/$apk" || true
        rm -f "$TMP_DIR/$apk"
    else
        echo "[skip] /root/apks/$apk tidak ditemukan"
    fi
done

echo "[OK] Selesai! Paket microG/store terpasang:"
"$DD_BIN" exec "$GPID" /system/bin/pm list packages 2>/dev/null | grep -iE 'gms|vending|aurora|fdroid' || true
