# Xiaomi Redmi Note 8 Pro (`begonia`)

Profil perangkat untuk porting **Mini OS (`04-mini-os/`) + DockDroid (`02-dockdroid/`)** ke Redmi Note 8 Pro (MediaTek Helio G90T / `mt6785`).

- Platform: `../../platforms/mtk-mt6785/`
- Backup stock ROM (di luar git): `E:\backups\begonia\begonia_id_global_images_V12.0.4.0.QGGIDXM_20210211.0000.00_10.0_global_b3de584dae.tgz`

## Fakta Hardware (Terverifikasi via ADB)
- **Bootloader**: Unlock (`flash.locked=0`, `verifiedbootstate=orange`)
- **Firmware Stock**: MIUI `V12.0.4.0.QGGIDXM` (`ID`, Android `10` / SDK `29`, Treble `true`, A-only)
- **SoC / ABI**: `mt6785` / `arm64-v8a` (`arm64-v8a,armeabi-v7a,armeabi`)
- **Kernel Stock**: `4.14.141-g77f1f89` `aarch64`
- **GPU**: `mali` (Mali-G76)
- **Layar**: `1080x2340` @ `440dpi`

## Fitur Kernel Stock (`/proc/config.gz`)
- Sudah aktif: `CONFIG_CGROUPS=y`, `CONFIG_CGROUP_FREEZER=y`, `CONFIG_OVERLAY_FS=y`, `CONFIG_ANDROID_BINDER_IPC=y`, `CONFIG_ZRAM=y`, `CONFIG_USB_CONFIGFS_RNDIS=y`
- Belum aktif (perlu custom kernel): `CONFIG_NAMESPACES` (`UTS_NS`, `IPC_NS`, `PID_NS`, `NET_NS`, `USER_NS`), `CONFIG_SYSVIPC`, `CONFIG_ANDROID_BINDERFS`, `CONFIG_DRM`

## Arsitektur Boot Auto-Start (`begonia`)
- **Bootloader quirk:** `fastboot boot` pada MediaTek `mt6785` (`lk`) membalas `OKAY` palsu lalu kembali ke partisi `boot` internal. Gunakan `fastboot` Platform-Tools terbaru (`.Anything else/platform-tools/fastboot.exe`, v37+) untuk `vbmeta --disable-verity --disable-verification`.
- **Peta partisi UFS:** `sdc1=recovery` (OrangeFox R11 A10 permanen), `sdc34=boot`, `sdc39=vendor`, `sdc40=system` (mount *read-only*), `sdc41=cache` (ext4 tidak terenkripsi), `sdc46=userdata` (terenkripsi).
- **Layout auto-start:** `boot-minios-begonia-auto.img` (`11.48 MB`, BusyBox `/init` + USB RNDIS `192.168.7.2:23`) memanggil `/mnt/cache/minios/start-minios.sh`, yang me-mount `system`/`vendor`/`apex` + layanan HIDL (`hwservicemanager`, `configstore@1.1-service`, `allocator@2.0-service`) lalu menjalankan `/os-init` & `compositor` (API 29).
- **Skrip reusable:** `scripts/start-minios.sh`, `scripts/pack_auto.py`, `scripts/reboot_arg.c` (direct `SYS_reboot` ke `recovery`).

## Status Porting
- [x] Backup stock Fastboot ROM `V12.0.4.0.QGGIDXM` & 6 partisi unik (`nvram`, `nvdata`, `persist`, `boot`, `dtbo`, `vbmeta`) di `E:\backups\begonia\`
- [x] Profil dasar `device.toml`, `boot-meta.json`, & referensi kernel `platforms/mtk-mt6785/kernel/SUMBER.txt`
- [x] Clone & build kernel `4.14` `mt6785` di WSL2 (`os-project`)
- [x] **OrangeFox R11 A10** permanen di `recovery` (`Keep Read Only` untuk `system`)
- [x] GPU **Mali-G76 MC4** aktif via `display_hwc.c` (`fbdev` + `sx_lut`, **`2.35 ms/frame`**, **`172.7–174.4 GFLOPS FP32`**)
- [x] Fallback baterai `voltage_now` di `os-hal/src/power.rs` (`~97%` @ `4.326 V`)
- [x] Auto-start permanen Mini OS tanpa PC via `/cache/minios` + `boot-minios-begonia-auto.img`
- [x] Laporan lengkap: [MALI-G76-PORTING-REPORT.md](MALI-G76-PORTING-REPORT.md)
- [ ] Wi-Fi (`CONSYS`), Gyro/sensor (`nanohub`), modem (`CCCI`), kamera, & DockDroid
- [ ] HWC2 zero-copy (`hwcomposer.mt6785.so`) & rootfs mandiri murni (0% MIUI)
