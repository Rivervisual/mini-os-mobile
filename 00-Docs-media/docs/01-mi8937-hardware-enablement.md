# Analisis Hardware & Kernel Xiaomi Redmi 3S (`land` / `Mi8937_4_19`)

Hasil ekstraksi dari `lineage-18.1-20261205-UNOFFICIAL-Mi8937_4_19.zip` (`boot.img` & `IKCONFIG` kernel 4.19):

## 1. Parameter Boot Image (`boot-meta.json`)
- **Format**: Android Boot Image `v0` (`page_size = 2048`)
- **Kernel Address**: `0x80008000` (`kernel-Image.gz-dtb`, 19.67 MB termasuk appended DTB 2.15 MB)
- **Ramdisk Address**: `0x81000000`
- **Tags Address**: `0x80000100`
- **Serial Console**: `ttyMSM0,115200,n8` (`earlycon=msm_hsl_uart,0x78b0000`)

## 2. Driver Built-In (`=y`) di Kernel 4.19
Sudah aktif langsung di dalam `kernel-Image.gz-dtb` tanpa modul eksternal:
- **Display**: `CONFIG_FB_MSM_MDSS=y` (`/dev/fb0`)
- **Touchscreen**: `GT9XX`, `FTS`, `ATMEL308U`, `IST30XX` (`_MI8937=y`)
- **Kamera**: `CONFIG_MSM_CAMERA=y`, `CONFIG_MSM_CAMERA_SENSOR=y`
- **Modem / QMI**: `CONFIG_QCOM_QMI_HELPERS=y`
- **Wi-Fi / BT Core**: `CONFIG_WCNSS_CORE=y`, `CONFIG_WCNSS_CORE_PRONTO=y`, `CONFIG_CFG80211=y`
- **ZRAM**: `CONFIG_ZRAM=y` (default algoritma `lz4`)
- **Container & Android `.apk`**: `CONFIG_ANDROID_BINDER_IPC=y`, `CONFIG_ASHMEM=y`, `CONFIG_CGROUPS=y`, `CONFIG_NAMESPACES=y`, `CONFIG_OVERLAY_FS=y`

> **Catatan Wi-Fi (`wlan.ko`):** `CONFIG_PRIMA_WLAN` tidak built-in (`is not set`), artinya driver `wlan.ko` berada di partisi `vendor` (`vendor.new.dat.br`) dan perlu dimuat via `finit_module` oleh `os-init`.

## 3. Partisi Firmware Hardware (`fstab.qcom`)
Saat `os-init` mendeteksi `Mi8937`, partisi berikut di-mount `read-only` untuk menyalakan Modem, Speaker/Audio, Camera ISP, dan Wi-Fi:
- `/dev/block/platform/soc/7824900.sdhci/by-name/modem` (`vfat`, `ro`) → `/vendor/firmware_mnt`
- `/dev/block/platform/soc/7824900.sdhci/by-name/dsp` (`ext4`, `ro`) → `/vendor/dsp`
- `/dev/block/platform/soc/7824900.sdhci/by-name/persist` (`ext4`, `ro`) → `/mnt/vendor/persist`

## 3b. Firmware & Blobs dari `vendor.new.dat.br` (`device/mi8937/vendor-blobs/`)
Diekstrak otomatis via [extract_vendor_blobs.py](file:///e:/1.%20Project/031%20Xiaomi%203S/OS%20Project/device/mi8937/extract_vendor_blobs.py) dan ikut dibundel ke `/lib/firmware` di `rust-os-mi8937.img`:
- **Kamera CPP ISP**: `cpp_firmware_v1_*.fw`
- **GPU Adreno ZAP**: `a506_zap.mdt`, `a506_zap.elf`, `a506_zap.b00..b02`
- **Wi-Fi WCNSS**: `wlan/prima/WCNSS_cfg.dat` & `WCNSS_qcom_cfg.ini`
- **Audio Policy**: `audio_policy_configuration.xml`
- **Kernel Modules**: `rmnet_perf.ko`, `rmnet_shs.ko`, `lcd.ko`, `rdbg.ko`

## 4. Rootfs Hardware & Tools (`device/mi8937/rootfs.img`)
Dibuat via [build-rootfs.ps1](file:///e:/1.%20Project/031%20Xiaomi%203S/OS%20Project/device/mi8937/build-rootfs.ps1) (256 MB `ext4`, Alpine `aarch64` minirootfs + 60 paket):
- **Wi-Fi**: `wpa_supplicant`, `iw`, `iproute2`, `/etc/mi8937/wifi/WCNSS_qcom_cfg.ini`
- **Speaker / Audio**: `alsa-utils` (`aplay`, `amixer`), `/etc/mi8937/audio/land_mixer_paths_qrd_sku1.xml` & `land_audio_platform_info_intcodec.xml`
- **Kamera**: `v4l-utils` (`v4l2-ctl`)
- **Modem / Telepon**: `libqmi`, `libqrtr-glib`, `libmbim`
- **Container Subsistem**: `lxc`

## 5. Build & Uji Aman di HP (`fastboot boot`)
```powershell
# 1. Build rust-os-mi8937.img
.\device\mi8937\build-mi8937-boot.ps1

# 2. Boot di RAM HP (HP dalam mode Fastboot: Vol Down + Power)
.\device\mi8937\test-fastboot-boot.ps1
```
