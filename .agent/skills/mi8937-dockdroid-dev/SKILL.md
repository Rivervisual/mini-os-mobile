---
name: mi8937-dockdroid-dev
description: Project goal, architecture, hardware constraints, and fast zero-button workflow for Mi8937 Rust OS + DockDroid on Xiaomi Redmi 3S (land) and WSL2.
---

# Mi8937 Rust OS + DockDroid — Project Guide

## Core Goal
Build a fast, responsive, zero-stutter native Rust OS (`04-mini-os`) with integrated Android container runtime (`02-dockdroid` — 0% Python Waydroid, 0% LXC, 0% Weston) where:
1. **OS boot waits automatically until DockDroid is 100% `READY`** (`self.dockdroid_ready == true`, NO tap-to-skip, NO fake timeout).
2. **Zero UI lag / ANR / black-line tearing** on both WSL2 (`--wslg`) and physical **Xiaomi Redmi 3S (`land`, Snapdragon 430, 2 GB RAM)**.
3. **Hardware GPU acceleration (Adreno 505)** on Redmi 3S via `/dev/kgsl-3d0` (do NOT confuse with `/dev/dri/renderD128` — kernel 4.19 uses KGSL, not DRM_MSM).

## Key Facts (Always Remember)
- **Redmi 3S Power button is broken**:
  - Enter Fastboot without Power button: unplug USB → hold **`Vol -`** → plug USB into laptop.
  - Once Rust OS is running, use the **pure-Rust USB RNDIS Debug Bridge** (`Ethernet 3`, `172.16.42.1:2323`):
    - Commands: `status`, `log`, `mounts`, `mem`, `parts`, `probe`, `ls`, `cat`, `sh <cmd>`, **`reboot-bootloader`**, `reboot`, `poweroff`.
    - Always reload remotely via `reboot-bootloader` → `fastboot boot` / `fastboot flash boot` (never ask user to press Power button when USB RNDIS is up).
- **Always check battery first** before flashing (`cat /sys/class/power_supply/battery/capacity` & `voltage_now`). Test risky changes via `fastboot boot` (RAM-only) before `fastboot flash boot`.
- **Redmi 3S `userdata` (`mmcblk0p49`)** holds our unencrypted Alpine `ext4` rootfs (`rootfs.simg`, first 1 MB forced RAW). Do NOT assume LineageOS is still bootable on `userdata`.
- **Redmi 3S custom kernel (`4.19.325`)** built in WSL2 `os-project` at `/root/mi8937-kernel-build/kernel_msm-4.19` with:
  - `Mi-Thorium/kernel_msm-4.19` (commit `b22b61aa0`)
  - `techpack/xiaomi-msm8937` (`techpack/mi8937/4.19/master`) — required for `fts_ts-mi8937` touchscreen & `QPNP_FG` battery!
  - `CONFIG_PID_NS=y`, `CONFIG_IPC_NS=y`, `CONFIG_SYSVIPC=y`, `CONFIG_CGROUP_FREEZER=y`, `CONFIG_ANDROID_BINDERFS=y`, `CONFIG_USB_CONFIGFS_RNDIS=y`.
  - `# CONFIG_DEVTMPFS is not set` → `os-init/src/sys.rs` creates `/dev/loop-control` (`10:237`) and `/dev/loop0..7`.
- **Bootloader injects `androidboot.mode=charger`** when booting via `Vol -`/USB → `dockdroid-container` masks it to `androidboot.mode=normal` inside the container namespace.
- **DockDroid runtime layout (1 pintu `/var/lib/dockdroid/`)**: source bundle di `02-dockdroid/android-runtime/arm64/` (`images/{system.img, vendor.img}`, `stubs/`, `dockdroid.prop`, `init.zygote64_only.rc`). Lihat skill `dockdroid-device-porting` untuk alur porting & aturan ABI ROM/64-bit-only.
- **SystemUI & Home**: Do NOT empty-mask `/system_ext/priv-app/SystemUI` (causes `zygote64` restart in Android 13). Use lightweight stub APKs (`SystemUI.apk`, `HomeStub.apk` in `/var/lib/dockdroid/stubs/`).
- **Adreno 505 GPU blobs**: Complete 42-file 64-bit & 32-bit stack extracted from `lineage-18.1-20261205-UNOFFICIAL-Mi8937_4_19.zip` into `01-ports-target/devices/mi8937/vendor-blobs/gpu-full/` (installed to `/var/lib/dockdroid/overlays/gpu-overlay/`).

## Proactive Working Style
- **Selalu tampilkan uji coba langsung di layar fisik HP** (ketika terhubung via USB): jangan menjalankan test/benchmark/app hanya tersembunyi di background via `am start` atau `apk-launch` — buka app lewat UI Mini OS (`All apps` / tile) atau buka tampilan Android di depan agar user bisa memantau langsung di layar.
- Check existing project folders (like `vendor-blobs/`, `discontinue/OS PROJECT 2.0/`, `tools/`) before downloading or researching externally.
- Diagnose with live telemetry (`logcat`, `dmesg`, `top -bn1`, `cpufreq`, `readelf`) instead of guessing.
- Fix root causes cleanly (never leave half-done hacks or misleading timeouts).
- Keep user-facing summaries concise, honest, and in Indonesian with clickable `file:///` links and vertical Mermaid diagrams (`flowchart TD`).
