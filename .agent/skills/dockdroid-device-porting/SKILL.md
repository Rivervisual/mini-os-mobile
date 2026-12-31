---
name: dockdroid-device-porting
description: End-to-end guide for AI agents working on the 3-folder Mi8937 Rust OS workspace (04-mini-os, 02-dockdroid, 01-ports-target), including DockDroid layout, 64-bit-only ROM rules, safe builds/tests, and porting to new devices.
---

# DockDroid & Multi-Device Porting — End-to-End Agent Guide

## 1. Repository Map (3-Folder Architecture)
Workspace root: `e:\1. Project\031 Xiaomi 3S\`

- **`04-mini-os/`** — Native Mini OS (`os-init`, `os-ui`, `os-hal`, `compositor`). Shared across all devices.
- **`02-dockdroid/`** — Pure-Rust Android container runtime (0% Python, 0% LXC) + generic Android ROM images.
  - `crates/` — Rust runner (`dockdroid-core`, `dockdroid-container`, `dockdroid-power`, `dockdroid-display`, `dockdroid-notify`, `dockdroid-net`, `dockdroid-mem`, `dockdroid-cli`, `dockdroid-mcp`, `dockdroid-selftest`).
  - `android-runtime/arm64/` — Git-ignored generic ARM64 runtime bundle:
    - `images/system.img` (stripped, 64-bit-only app ABI, `e2fsck` verified)
    - `images/vendor.img`
    - `stubs/{SystemUI.apk, HomeStub.apk}`
    - `dockdroid.prop` (base properties; `waydroid.host_data_path=/var/lib/dockdroid/data`)
    - `init.zygote64_only.rc` (disables `zygote_secondary` / `app_process32`)
    - `archive/{system.zip, vendor.zip}` (untouched backups — never delete or overwrite)
  - `android-runtime/x86_64/archive/` — Git-ignored x86_64 backups (`system.zip`, `vendor.zip`).
- **`01-ports-target/`** — Device & chipset porting definitions (see `01-ports-target/README.md`).
  - `platforms/<vendor>-<soc>/kernel/` — shared per SoC (`SUMBER.txt`, `config`, `build.sh`, `patches/`, `dtb.bin`).
  - `devices/<brand>-<codename>/` — per device model (`device.toml`, `boot-meta.json`, `README.md`, optional `vendor-blobs/{gpu-overlay, codec-overlay}`).
- **`.Anything else/legacy-waydroid/`** — Archived legacy Python/LXC scripts (do not reactivate).

## 2. On-Device Runtime Layout (Single Door: `/var/lib/dockdroid/`)
```text
/etc/device.toml                      # Hardware profile for this device
/run/dockdroid/                       # tmpfs runtime state (ctl, notif.sock, guest.pid)
/var/lib/dockdroid/
├── dockdroid                         # ARM64 static musl binary (~410 KB)
├── dockdroid.prop                    # Base guest properties
├── init.zygote64_only.rc             # Bound over /system/etc/init/hw/init.zygote64_32.rc
├── images/{system.img, vendor.img}   # Generic ROM (same across all ARM64 devices)
├── stubs/{SystemUI.apk, HomeStub.apk}
├── overlays/{gpu-overlay, codec-overlay}  # Device-specific read-only overlayfs on /vendor
├── data/                             # Writable Android /data
└── root/                             # Empty pivot_root mountpoint
```

## 3. Hard Rules (Never Break Android Boot)
1. **Do NOT binary-patch `waydroid` strings inside `system.img` or `vendor.img`.**
   - `"waydroid"` is 8 bytes; `"dockdroid"` is 9 bytes.
   - It is compiled into 34+ ELF `.so`/HIDL binaries, `vintf/manifest.xml`, and 4 Java/DEX frameworks (`framework.jar`, `services.jar`, `org.lineageos.platform.jar`, `org.lineageos.platform-res.apk`) with `.odex`/`.vdex`.
   - Keep these exact runtime ABI contracts until rebuilding Android from source: `waydroidplatform`, `waydroid.active_apps`, `persist.waydroid.*`, `waydroid.*`, `ro.product.waydroid.*`, `/vendor/waydroid.prop`, `hwcomposer.waydroid.so`.
2. **Do NOT delete `/system/lib` or `/vendor/lib` (32-bit) blindly.**
   - App runtime is 64-bit-only (`init.zygote64_only.rc` disables `zygote_secondary`, `ro.system.product.cpu.abilist=arm64-v8a`, `abilist32=`).
   - Safe 32-bit app caches already removed: `/system/framework/arm`, `/system/framework/oat/arm`, `/system/product/app/webview/oat/arm`, `/system/system_ext/framework/oat/arm`.
   - Keep `/system/lib` (63.5 MB) and `/vendor/lib` (179.1 MB) because 6 prebuilt ROM daemons are ELF32: `android.hardware.audio.service`, `android.hardware.media.omx@1.0-service`, `mediaserver`, `android.hardware.camera.provider@2.7-external-service`, `drmserver`, `android.hardware.cas@1.2-service` (plus 32-bit `linker` & `boringssl_self_test32`).
3. **Never touch `archive/*.zip`** — always keep untouched originals for recovery.
4. **Never guess `device.toml` or `boot-meta.json` values** — mark unknown fields `TODO` until read from the target device.
5. **Never commit secrets or large binaries** — no IMEI, serials, PINs, `*.img`, `*.simg`, `*.zip`, `android-runtime/`, `vendor-blobs/`.

## 4. Exact Verified Build & Check Commands (Windows + WSL2)
Use `+stable-x86_64-pc-windows-gnu` on Windows (default MSVC lacks `link.exe`). Run `02-dockdroid` commands **from inside `02-dockdroid/`** so `.cargo/config.toml` (`linker = "rust-lld"`) loads.

```powershell
# 1. DockDroid unit tests (host)
cargo +stable-x86_64-pc-windows-gnu test --manifest-path "e:\1. Project\031 Xiaomi 3S\02-dockdroid\Cargo.toml" -p dockdroid-core

# 2. DockDroid ARM64 static release binary (must run inside 02-dockdroid/)
Push-Location "e:\1. Project\031 Xiaomi 3S\02-dockdroid"
cargo +stable-x86_64-pc-windows-gnu build --release --target aarch64-unknown-linux-musl -p dockdroid-cli
cargo +stable-x86_64-pc-windows-gnu check --target x86_64-unknown-linux-musl
Pop-Location

# 3. Mini OS check (skip os-ui edits unless requested)
Push-Location "e:\1. Project\031 Xiaomi 3S\04-mini-os"
cargo +stable-x86_64-pc-windows-gnu check --target aarch64-unknown-linux-musl -p os-init
Pop-Location

# 4. Script, HAL boundary, deploy & health-check tools
powershell -ExecutionPolicy Bypass -File "e:\1. Project\031 Xiaomi 3S\01-ports-target\tools\check_hal_boundaries.ps1"
python -m py_compile "e:\1. Project\031 Xiaomi 3S\01-ports-target\tools\deploy_os_init.py" "e:\1. Project\031 Xiaomi 3S\01-ports-target\tools\device_health_check.py"
python -m py_compile "e:\1. Project\031 Xiaomi 3S\01-ports-target\devices\mi8937\scripts\push-gpu-overlay.py"
# Deploy atomik os-init & verifikasi live HP (1 perintah):
python "e:\1. Project\031 Xiaomi 3S\01-ports-target\tools\deploy_os_init.py" --bin "04-mini-os\target\aarch64-unknown-linux-musl\ukur\os-init"
python "e:\1. Project\031 Xiaomi 3S\01-ports-target\tools\device_health_check.py" --host 192.168.7.2
wsl -d os-project -- bash -n "/mnt/e/1. Project/031 Xiaomi 3S/01-ports-target/tools/install_dockdroid_images.sh"
wsl -d os-project -- bash -n "/mnt/e/1. Project/031 Xiaomi 3S/01-ports-target/tools/strip_dockdroid_system_wsl.sh"
```

Note on WSL2 `bash -s`: always strip `\r` (`-replace "`r",""`) or base64-encode scripts to avoid CRLF errors. Never run `find /` in WSL2 (it scans `/mnt/c` and `/mnt/e`).

## 5. End-to-End Flow: Porting a New Device
1. **Verify target requirements:** unlocked bootloader, ARM64, Treble (Android 9+) preferred, kernel supports `NAMESPACES`, `SYSVIPC`, `CGROUPS`, `CGROUP_FREEZER` (or v2 `cgroup.freeze`), `OVERLAY_FS`, `ANDROID_BINDERFS`, `ZRAM`, `USB_CONFIGFS_RNDIS`.
2. **Platform (`01-ports-target/platforms/<vendor>-<soc>/kernel/`):** reuse if SoC exists; else add `SUMBER.txt`, `config`, `build.sh`, `patches/`.
3. **Device (`01-ports-target/devices/<brand>-<codename>/`):** add `device.toml` (all keys per `00-Docs-media/docs/porting.md`), `boot-meta.json`, `README.md`, and `CHECKLIST.md` (copy from `devices/_template/CHECKLIST.md` and keep `[x]`/`[ ]` updated after each stage).
4. **Hardware overlays for DockDroid:** place device blobs in `vendor-blobs/gpu-overlay/` (and optional `codec-overlay/`). Keep `02-dockdroid/android-runtime/arm64/` generic.
5. **Install runtime into rootfs:** use `01-ports-target/tools/install_dockdroid_images.sh` as reference (populates `/var/lib/dockdroid/{dockdroid, dockdroid.prop, init.zygote64_only.rc, images/, stubs/, overlays/gpu-overlay/, data/, root/}`).
6. **Safe test gate (mandatory before flashing):**
   - Check battery (`capacity` & `voltage_now`).
   - Back up stock `boot.img`.
   - Test in RAM first: `fastboot boot <image>.img`.
   - Verify checklist in `01-ports-target/README.md` (boot, display, touch, RNDIS, GPU, Wi-Fi, audio, DockDroid `READY`, app launch/close).
   - Flash (`fastboot flash boot`) only after RAM boot passes and user explicitly approves.

## 6. Known Gaps (Honest Status — Do Not Assume Done)
- `01-ports-target/` holds the active reference device (`devices/mi8937/`), the second physical target (**now booting Mini OS + Mali-G76 GPU live with permanent auto-start!** `devices/xiaomi-begonia/` + `platforms/mtk-mt6785/kernel/`), and the step-by-step guide (`01-ports-target/Porting Docs Readme.md`).
- Mini OS hardware access is consolidated behind **1 door: `os_hal::Board::global()` (34 standard doors)** with `Device::get()` (`OnceLock`), `os_hal::ports::{WifiPort, ModemPort, CameraPort}`, and `os_hal::radio::drivers::wcnss` (moved out of `os-init/src/sys.rs`).
- **SoC vendor backends are isolated in `04-mini-os/crates/os-hal/src/soc/`:**
  - `soc/qcom/` — Qualcomm Snapdragon (active: `sensor_qrtr.rs`, re-exported via `os_hal::sensor_qrtr` for compatibility).
  - `soc/mtk/` — MediaTek (active: `sensor.rs` for `m_*_misc` / `SCP_nanoHub`).
  - `soc/exynos/`, `soc/unisoc/`, `soc/kirin/`, `soc/tensor/` — clean placeholder stubs ready for future ports.
  - **1-door rule for `os-ui`:** never call `sensor_qrtr` or `soc::mtk::*` directly from `os-ui`; always call `os_hal::sensor::read_sensors()` / `os_hal::sensor::stream_accel_gyro()`.
- Display backend is Qualcomm **MDP5** (`04-mini-os/compositor/display_mdp.c`) on `mi8937` and generic **`fbdev` (`04-mini-os/compositor/display_hwc.c`, `DISPLAY_BACKEND=hwc`)** on `begonia` (Mali-G76 MC4 active at `2.35 ms/frame`, `172.7–174.4 GFLOPS FP32`); true zero-copy HWC2 atomic commit is not yet wired up.
- `ModemPort` (GSM/2G/3G/4G/5G via QMI/CCCI/MBIM) and `CameraPort` (stream/capture/ISP/HAL3) currently provide contracts + node probes only.
- `dockdroid-power`: `pin_cores()` and `set_memory_limits()` need cgroup v1 support for kernel 4.19 (`V1Freezer` backend).
- `system.img` is still ext4 (~1.6 GB after removing `Gallery2`, `Eleven`, `Aperture`, `LiveWallpapersPicker`, `TrebuchetQuickStep`/`Launcher3*`); EROFS/SquashFS + LZ4 conversion not yet checked against kernel 4.19 `.config`.

## 7. MediaTek MT6785 (`begonia`) Lessons & Auto-Start Pattern
- **Always use modern Platform-Tools** (`.Anything else/platform-tools/fastboot.exe`, v37+); MiFlash Unlock's bundled `fastboot.exe` rejects `--disable-verity --disable-verification`.
- **`fastboot boot` caveat:** MTK `lk` bootloader returns a dummy `OKAY` and ignores the RAM payload (even for stock kernel with `vbmeta` disabled). Back up `nvram`, `nvdata`, `persist`, `boot`, `dtbo`, `vbmeta` via OrangeFox first, then use `fastboot flash boot` / `dd` and keep `unique/boot.img` ready to restore.
- **Keep `boot.img` slim (~11.5 MB):** never replace a BusyBox `/init` script with the 27 MB `os-init` binary. Put `{os-init, compositor, envd, device.toml, start-minios.sh}` on unencrypted **`/cache` (`/dev/sdc41`, ~402 MB)** and invoke `/mnt/cache/minios/start-minios.sh` in the background from `/init` while keeping USB RNDIS (`192.168.7.2:23`) unconditionally active.
- **Partition map (`begonia` UFS):** `sdc1=recovery` (OrangeFox R11 A10), `sdc34=boot`, `sdc39=vendor`, `sdc40=system`, `sdc41=cache`, `sdc46=userdata` (encrypted).
- **Android 10 Mali-G76 GPU chroot requirements (`/gpuroot-real`):** mount `system` & `vendor` read-only, bind `system/apex/com.android.runtime.release` → `/apex/com.android.runtime`, ensure `/dev/null` is `c 1 3`, run `envd`, start `hwservicemanager` + `servicemanager` + **`android.hardware.configstore@1.1-service`** + `android.hardware.graphics.allocator@2.0-service`. Compile `compositor` with API 29 (`--target=aarch64-linux-android29`) to avoid missing `__android_log_stderr_logger`.
- **Battery fallback:** MediaTek reports `capacity=-1` without `fuelgauged`; `os-hal/src/power.rs` falls back to `voltage_now` (`3400–4350 mV` → `0–100%`).
- **Fast dev builds (`04-mini-os`):** use `--profile ukur` (`lto = false`, `incremental = true`, `os-ui opt-level = 1`, `strip = true`) instead of `--release` — cuts builds from ~9.5 min to **~2.5 min** (or **~22s** incremental). Always wait for socket EOF when uploading over BusyBox `nc` and verify `sha1sum` before swapping/flashing.
- **BusyBox reboot:** plain `reboot` may return without rebooting when `os-init` isn't PID 1; use `/bin/busybox reboot -f` (or `SYS_reboot` `LINUX_REBOOT_CMD_RESTART2` for recovery).
- **`mdev -s` permission trap:** calling `mdev -s` (e.g., after loading Wi-Fi modules) resets `/dev/null` and `/dev/*binder` to `0660 root:root` — always call `fix_dev_perms()` right after every `mdev -s`.
- **MediaTek `4.14` sensor rules (`os-hal/src/soc/mtk/sensor.rs`):**
  - `acc_store_batch` / `gyro_store_batch` require **4 comma-separated params**: `handle,flags,period_ns,max_latency_ns` (e.g. `0,0,20000000,0`). Sending 3 params fails with `param error: err = 3`.
  - `sizeof(struct sensor_event)` is **36 bytes** (`bs=16/24/32` returns `EINVAL`).
  - `SCP_nanoHub.c` drops every event where `data_t->time_stamp <= raw_enable_time` — only write `batch`/`active = 1` **once per boot** (`ensure_mtk_sensor_enabled()`), never rewrite on every screen open.
  - **Do NOT enable `mag`/`als`/`ps`/`baro` without a continuous reader** — `m_mag_misc` (`handle:1`) fills up (`input buffull`) and starves `SCP_nanoHub`'s shared `wp_queue` (`dropped currWp due to ringbuffer is full`).
- **MediaTek hardware probe nodes (`os-hal`):** `/dev/mali0` (`gpu`), `mtk-kpd` (`keys`, must match `"kpd"`), `/dev/stpbt` (`bluetooth`), `/dev/ttyC*` (`modem`), `/dev/stpgps` (`gnss`), `/dev/fm` (`ir_fm`).
- **OrangeFox quirks:** screen dims to `brightness=0` on idle (wake via `adb shell echo 1400 > /sys/class/leds/lcd-backlight/brightness`, set timeout to `300s`). Always choose **Keep Read Only** for `system`. From Mini OS, use `SYS_reboot` `LINUX_REBOOT_CMD_RESTART2` (`scripts/reboot_arg.c`) to reboot into `recovery` (BusyBox `reboot` drops arguments).
