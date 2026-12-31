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
- [x] Profil dasar `device.toml`, `boot-meta.json`, & kernel `begonia-q-oss` (`4.14.141-g77f1f89+`, commit `4e3bb1fabfa83cea8940c06b3daa0f6998104676`)
- [x] **Kernel `begonia-q-oss` #7 boot & auto-start live** (`boot-minios-begonia-q-auto.img`, `11.82 MB`, SHA1 `641bdae0a680358976bbd716a1db8333cd12a06e`) — `NAMESPACES`, `SYSVIPC`, `overlay`, `CONFIG_VETH=y`, `CONFIG_BRIDGE=y`, 6 isolated binder nodes (`*binder` + `h*binder`), dan `check_version()` bypass untuk modul `wmt`/`wlan` aktif
- [x] **OrangeFox R11 A10** permanen di `recovery` (`Keep Read Only` untuk `system`)
- [x] GPU **Mali-G76 MC4** aktif via `display_hwc.c` (`fbdev` + `sx_lut`, **`2.25–2.35 ms/frame`**, **`172.7–174.4 GFLOPS FP32`**)
- [x] Fallback baterai `voltage_now` di `os-hal/src/power.rs` (`~97%` @ `4.326 V`)
- [x] Sensor **Accelerometer & Gyroscope** MediaTek (`soc/mtk/sensor.rs`: `m_acc_misc`/`m_gyro_misc`) **LIVE di Gyro Live!** — format batch 4-param `0,0,period_ns,0`, enable sekali per boot (`ensure_mtk_sensor_enabled`, fix `SCP_nanoHub.c` `raw_enable_time`), tanpa menyalakan `mag`/`als`/`ps`/`baro` (0 `buffull` / 0 `dropped currWp`), sumbu dot portrait standar `(-tx, ty)`
- [x] **Probe Hardware MTK (`os-hal`):** `gpu` (`/dev/mali0`), `keys` (`mtk-kpd`), `bluetooth` (`/dev/stpbt`), `modem` (`/dev/ttyC*`), `gnss` (`/dev/stpgps`), `ir_fm` (`/dev/fm`) → **`30–31 PASS / 3–4 SKIP`** (tersisa hanya `watchdog`, `codec`, `ext_display`, `pointer_kbd`)
- [x] **`os-init` aktif (`--profile ukur`):** `30,681,608 B`, SHA1 `696079948beed73a32d4d171411f26376b85c1a7` (`0` baris `LAMBAT`, `0` error `store_batch`)
- [x] **`system.img` slim (`1.6G`, hemat `134 MB`):** `Gallery2`, `Eleven`, `Aperture`, `LiveWallpapersPicker`, `TrebuchetQuickStep`/`Launcher3*` dihapus (SHA1 `80e6066187c38e7fe6cb049eee94c351a6215b3e`)
- [x] **DockDroid auto-start `ready=true` (`6.2s`) + jaringan `dock0` (`192.168.250.1/24` ↔ `eth0` `192.168.250.2/24`)** — `hw_gpu_ready` fix di `lifecycle.rs` + `fix_dev_perms()` di `start-minios.sh`, `503 MB` RAM used / `4858 MB` free
- [x] **Wi-Fi `CONSYS` auto-start LIVE & INTERNET 100%** — `wlan0`/`wlan1` via `prop_stub.c` + `wmt_launcher` asli Xiaomi; terhubung `WPA2-PSK` (`-51 dBm`, `86.7 MBit/s`, DHCP OK, `ping 8.8.8.8` `0%` loss / `45.7 ms`, DNS `google.com` OK)
- [x] **NAT Wi-Fi → DockDroid + DHCP/DNS LIVE** — `scripts/dhcpd_mini.c` di `dock0` → **`ping google.com` dari dalam Android DockDroid `0%` loss (`36.5–43.7 ms`)!**
- [x] **BT/GPS/FM node LIVE (`/dev/stpbt`, `/dev/stpgps`, `/dev/fm`)** + **Vibrator (`os-hal::led::vibrate`), Flashlight (`torch-light0`), LED `white`** + **sensor `acc`/`gyro`/`mag`/`als`/`ps`/`baro` wired di `os-hal/src/sensor.rs`**
- [x] **Audio ALSA `mt6785-mt6359` + `tfa98xx` smart amp LIVE!** — `TFA98XX Firmware=1` + `Ext_Speaker_Amp Switch=1` → `tfa_dev_start success (1)`, bunyi keras & jelas (`48 kHz S32_LE`)
- [x] Laporan lengkap: [MALI-G76-PORTING-REPORT.md](MALI-G76-PORTING-REPORT.md)
- [ ] Integrasi BT/GNSS HAL, modem (`CCCI`), kamera, & fingerprint
- [ ] HWC2 zero-copy (`hwcomposer.mt6785.so`) & rootfs mandiri murni (0% MIUI)
