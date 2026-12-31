#!/usr/bin/env bash
# Strip bloatware permanently from Android system.img (run inside WSL as root).
# Option 2 (Mi8937 Rust OS AOSP Lite):
#   - REMOVES Settings (74 MB) + ThemePicker (30 MB) + all unused Android/LineageOS UI apps (~172+ MB).
#   - KEEPS LatinIME (on-screen keyboard), WebView (254 MB), SystemUI & TrebuchetQuickStep stubs, and core Android.
#   - Shrinks ext4 image with `e2fsck -f -y` + `resize2fs -M` to save real storage on Redmi 3S!
#
# Usage: ./strip_dockdroid_system_wsl.sh <path/to/system.img>

set -euo pipefail

SYS_IMG="${1:-/tmp/system-lite.img}"
MNT="/tmp/wd_sys_strip"

if [ ! -f "$SYS_IMG" ]; then
    echo "[ERR] system.img tidak ditemukan: $SYS_IMG" >&2
    exit 1
fi

BEFORE_MB=$(du -m "$SYS_IMG" | cut -f1)
echo "[*] Before strip: ${BEFORE_MB} MB ($SYS_IMG)"

rm -rf "$MNT"
mkdir -p "$MNT"
mount -o loop,rw "$SYS_IMG" "$MNT"
trap 'umount "$MNT" 2>/dev/null || true; rmdir "$MNT" 2>/dev/null || true' EXIT

# Keep intact:
#   - system/product/app/webview (WebView engine for APKs)
#   - system/product/app/LatinIME (on-screen keyboard)
#   - system/system_ext/priv-app/SystemUI (replaced at runtime by 12.4 KB SystemUI stub)
#   - system/system_ext/priv-app/TrebuchetQuickStep (replaced at runtime by 12.4 KB HomeStub.apk)
REMOVE_DIRS=(
    # Option 2 major bloat (verified live on Redmi 3S)
    "system/system_ext/priv-app/Settings"
    "system/system_ext/priv-app/ThemePicker"
    "system/app/NfcNci"
    "system/system_ext/priv-app/StorageManager"
    "system/system_ext/priv-app/EmergencyInfo"
    "system/priv-app/DocumentsUI"
    "system/product/app/Backgrounds"
    "system/product/priv-app/SettingsIntelligence"
    "system/priv-app/SoundPicker"
    "system/priv-app/MtpService"
    "system/app/CompanionDeviceManager"
    "system/system_ext/priv-app/WaydroidUpdater"
    "system/system_ext/priv-app/QuickAccessWallet"
    "system/system_ext/priv-app/Provision"
    "system/system_ext/app/WAPPushManager"
    "system/system_ext/app/Profiles"
    "system/product/priv-app/OneTimeInitializer"
    "system/product/app/ThemesStub"
    "system/product/app/LocalContactsBackup"
    "system/product/app/ApertureLensLauncher"
    "system/priv-app/MmsService"
    # Runtime-masked bloat (now permanently removed from image!)
    "system/system_ext/priv-app/LineageParts"
    "system/product/priv-app/Contacts"
    "system/priv-app/CalendarProvider"
    "system/priv-app/ManagedProvisioning"
    "system/priv-app/StatementService"
    "system/priv-app/TeleService"
    "system/priv-app/Telecom"
    "system/priv-app/TelephonyProvider"
    "system/product/priv-app/Seedvault"
    "system/system_ext/priv-app/Seedvault"
    "system/priv-app/Seedvault"
    # Classic AOSP/LineageOS bloat
    "system/app/BasicDreams"
    "system/app/BookmarkProvider"
    "system/app/BuiltInPrintService"
    "system/app/Camera2"
    "system/app/DeskClock"
    "system/product/app/DeskClock"
    "system/app/EasterEgg"
    "system/app/Email"
    "system/app/Gallery2"
    "system/app/LiveWallpapersPicker"
    "system/app/Music"
    "system/app/PrintRecommendationService"
    "system/app/PrintSpooler"
    "system/app/SoundRecorder"
    "system/app/Stk"
    "system/app/Traceur"
    "system/priv-app/BackupRestoreConfirmation"
    "system/priv-app/CellBroadcastReceiver"
    "system/priv-app/OneTimeInitializer"
    "system/priv-app/SetupWizard"
    "system/priv-app/Tag"
    "system/product/app/Calendar"
    "system/product/app/ExactCalculator"
    "system/product/app/Jelly"
    "system/product/app/PhotoTable"
    "system/product/app/Recorder"
    "system/product/app/WallpaperBackup"
    # Safe 32-bit app-runtime caches (unused when init.zygote64_only.rc disables zygote_secondary)
    "system/framework/arm"
    "system/framework/oat/arm"
    "system/product/app/webview/oat/arm"
    "system/system_ext/framework/oat/arm"
)

removed=0
for rel in "${REMOVE_DIRS[@]}"; do
    target="$MNT/$rel"
    if [ -e "$target" ]; then
        rm -rf "$target"
        echo "[strip] removed $rel"
        removed=$((removed + 1))
    fi
done

PROP_FILE="$MNT/system/build.prop"
if [ -f "$PROP_FILE" ]; then
    sed -i 's/OS2_WAYDROID_LITE/OS2_DOCKDROID_LITE/g' "$PROP_FILE"
    if ! grep -q "OS2_DOCKDROID_LITE" "$PROP_FILE"; then
        cat >> "$PROP_FILE" <<'EOF'

# === OS2_DOCKDROID_LITE ===
ro.statsd.enable=false
persist.traced.enable=0
persist.logd.size=64K
persist.sys.fflag.override.settings_dynamic_homepage=false
debug.hwui.render_dirty_regions=false
persist.waydroid.multi_windows=false
persist.waydroid.suspend=true
EOF
        echo "[strip] appended lite telemetry props to system/build.prop"
    fi
    # Force 64-bit only app ABI list so PackageManager never tries to start zygote_secondary
    sed -i 's/^ro\.system\.product\.cpu\.abilist=.*/ro.system.product.cpu.abilist=arm64-v8a/' "$PROP_FILE"
    sed -i 's/^ro\.system\.product\.cpu\.abilist32=.*/ro.system.product.cpu.abilist32=/' "$PROP_FILE"
    echo "[strip] enforced 64-bit-only abilist in system/build.prop"
fi

sync
umount "$MNT"
rmdir "$MNT" 2>/dev/null || true
trap - EXIT

echo "[*] Checking and shrinking ext4 filesystem..."
e2fsck -f -y "$SYS_IMG" || true
resize2fs -M "$SYS_IMG"

AFTER_MB=$(du -m "$SYS_IMG" | cut -f1)
echo "[OK] Stripped $removed dirs! Size: ${BEFORE_MB} MB -> ${AFTER_MB} MB (saved $((BEFORE_MB - AFTER_MB)) MB)"
