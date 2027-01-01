# Checklist Porting — `xiaomi-begonia` (Redmi Note 8 Pro)

Acuan lengkap: [Porting Docs Readme.md](../../Porting%20Docs%20Readme.md)

## Tahap 1 — Hardware & Bootloader
- [x] Bootloader unlocked (`flash.locked=0`, `verifiedbootstate=orange`)
- [x] Arsitektur `arm64-v8a`, Treble `true`, A-only
- [x] Catat SoC (`mt6785`), GPU (`mali`), layar (`1080x2340` @ `440dpi`)
- [x] Cek `/proc/config.gz` & `/proc/filesystems`
- [x] Cek baterai (`54%`, `4138 mV`)

## Tahap 2 — Backup Anti-Brick
- [x] Unduh Fastboot ROM stock `V12.0.4.0.QGGIDXM` di luar git (`E:\backups\begonia\`)
- [x] Verifikasi isi arsip (`boot.img`, `dtbo.img`, `vbmeta.img`, `recovery.img`, `flash_all.bat`)
- [x] Pasang **OrangeFox R11 A10** di `recovery`
- [x] Backup langsung partisi unik HP (`nvram`, `nvdata`, `persist`, `boot`, `dtbo`, `vbmeta`) ke `E:\backups\begonia\unique\`

## Tahap 3 — Profil Perangkat
- [x] Ekstrak `boot.img`, `dtbo.img`, `vbmeta.img`
- [x] Isi `boot-meta.json` dari header asli `boot.img`
- [x] Isi `device.toml` (tanpa tebak; `compatible` masih `TODO`)
- [x] Verifikasi node hardware live via root shell (`192.168.7.2:23`):
  - `/dev/fb0` (`29,0`, `32 bpp`, `stride=4352`, `virtual_size=1088,7104`)
  - `/dev/mali0` (`10,119`), `/dev/ion` (`10,124`)
  - `/dev/binder` (`10,104`), `/dev/hwbinder` (`10,103`), `/dev/vndbinder` (`10,102`)
  - `/sys/class/leds/lcd-backlight` (`max_brightness=2047`)
  - Input: `NVTCapacitiveTouchScreen`, `mtk-kpd`, `fpc_irq@fingerprint`, `ACCDET`
  - Power supply: `ac`, `battery`, `bms`, `charger`, `main`, `parallel`, `usb`, `wireless`

## Tahap 4 & 5 — Kernel (`mtk-mt6785` / `begonia-q-oss` Linux 4.14.141)
- [x] Isi `platforms/mtk-mt6785/kernel/SUMBER.txt` (`MiCode/Xiaomi_Kernel_OpenSource`, branch `begonia-q-oss`, commit `4e3bb1fabfa83cea8940c06b3daa0f6998104676`)
- [x] Buat `minios.fragment` & `build.sh`
- [x] Clone & build kernel **`begonia-q-oss` (`4.14.141-g77f1f89+`)** di WSL2 (`os-project`) dengan Clang 12 + LLD (`Image.gz` `10.5 MB`)
- [x] Pin commit SHA stabil ke `SUMBER.txt`
- [x] **Boot & verifikasi live di `begonia` (`boot-minios-begonia-q-auto.img` #7, `11,821,056 B`, SHA1 `641bdae0a680358976bbd716a1db8333cd12a06e`):**
  - `NAMESPACES` aktif: `cgroup`, `ipc`, `mnt`, `net`, `pid`, `pid_for_children`, `user`, `uts`
  - `SYSVIPC` aktif: `msg`, `sem`, `shm`
  - `overlay` FS aktif (`nodev overlay`)
  - **`CONFIG_VETH=y`**, `CONFIG_BRIDGE=y`, `CONFIG_IP_NF_NAT=y`, `CONFIG_TUN=y` — jaringan container `dock0` (`192.168.250.1/24`) ↔ `eth0` (`192.168.250.2/24`) `LOWER_UP`!
  - **6 isolated binder devices:** `binder,hwbinder,vndbinder` (DockDroid) + `hbinder,hhwbinder,hvndbinder` (host GPU `/gpuroot-real/dev/*binder`)
  - **`check_version()` returning `1`** di `kernel/module.c` sehingga stock `wmt_drv.ko`, `wmt_chrdev_wifi.ko`, `wlan_drv_gen4m.ko` ter-load tanpa `module_layout` mismatch
  - **GPU Mali-G76 MC4:** `2251–2348 us` (**`2.25–2.35 ms/frame`**), gambar `2199–2220 us`, CPU susun `490–545 us` (`0.49–0.55 ms`)
  - *(Catatan: `CONFIG_ANDROID_BINDERFS` tidak ada di 4.14.141; gunakan 6 node binder terisolasi via `CONFIG_ANDROID_BINDER_DEVICES`)*

## Tahap 6 & 7 — Display, HAL & GPU Overlay
- [x] Uji tulis langsung `/dev/fb0` (`1088×2340`, `32 bpp`, `stride=4352`) — **layar putih penuh, logo Redmi hilang (terbukti hidup tanpa `pan_display`)**
- [x] Implementasi awal `04-mini-os/compositor/display_hwc.c` (`fbdev` mmap generik + `FBIOPAN_DISPLAY`, tanpa hardcode resolusi/stride)
- [x] **Uji UI Mini OS live di layar `begonia`** (`os-init` PID aktif via RAM, tanpa flash ulang!)
  - [x] Fix warna terbalik (`biru → orange`): `FbDevice::swap_rb()` otomatis di `fb_device.rs`
  - [x] Fix scaling penuh `720×1560` → `1080×2340` (`stride=4352`): `blit_scaled()` di `cpu.rs` (**sudah oke di layar HP!**)
  - [x] Sentuhan 10 jari (`NVTCapacitiveTouchScreen` Protocol B), Pure-Rust Wayland Compositor, & DockDroid IPC (`ctl`/`notif`/`ime`) hidup!
  - [x] Siapkan `vendor-blobs/gpu-overlay/` untuk Mali-G76 (git-ignored: `libGLES_mali.so`, `gralloc.mt6785.so`, `hwcomposer.mt6785.so`)
- [x] Ekstrak `vendor-blobs/bionic-runtime/` (git-ignored: `linker64` + 15 lib Bionic 64-bit inti dari `system.img`)
- [x] **Mali-G76 MC4 GPU HIDUP & MENGGAMBAR UI LIVE di `begonia`!** (Jalur proper: mount `system`+`vendor` asli + `configstore@1.1` + `allocator@2.0` + `compositor-hwc` `AHardwareBuffer` → `display_hwc.c` `/dev/fb0`)
  - `GPU: compositor siap, UI digambar GPU` (**0 error, 0 restart!**)
  - `GPU: 120 frame, rata-rata 2354 us (2.35 ms), gambar 2204 us (2.20 ms)` — **auto-start permanen tanpa PC!**
  - `WAKTU cpu: susun 502 us (0.50 ms), 3 KB/frame`
  - [x] **3D GPU Stress Benchmark & Uji GFLOPS (`bench3d.c`, API 29 + `/run/gpu-bench3d.trigger`):** Avg **`172.7 GFLOPS`**, Peak **`174.4 GFLOPS`** FP32 (`1004 frame`, `Peak Temp 47.4°C`, P1/P3 terkunci `60 FPS`)
  - [x] **Fallback baterai `voltage_now` (`os-hal/src/power.rs`):** `capacity=-1` → estimasi `3.40–4.35 V` (`~97%` @ `4.326 V`, 32/32 unit test lulus)
  - [x] **Sensor Accelerometer & Gyroscope (`os-hal/src/soc/mtk/sensor.rs`):** `m_acc_misc`/`m_gyro_misc` **LIVE di Gyro Live** — batch 4-param `0,0,period_ns,0`, `ensure_mtk_sensor_enabled()` sekali per boot (fix `SCP_nanoHub.c` `raw_enable_time`), tanpa menyalakan `mag`/`als`/`ps`/`baro` (`0` `input buffull` / `0` `dropped currWp` / `0` `store_batch param error`), sumbu dot portrait `(-tx, ty)` (33/33 unit test lulus)
  - [x] **Probe 34 Pintu Hardware MTK (`os-hal`):** `gpu` (`/dev/mali0`), `keys` (`mtk-kpd`), `bluetooth` (`/dev/stpbt`), `modem` (`/dev/ttyC*`), `gnss` (`/dev/stpgps`), `ir_fm` (`/dev/fm`) → **`30–31 PASS / 3–4 SKIP`** (tersisa: `watchdog`, `codec`, `ext_display`, `pointer_kbd`)
  - [x] **`os-init` aktif (`--profile ukur`):** `30,681,608 B`, SHA1 `696079948beed73a32d4d171411f26376b85c1a7` (`0` baris `LAMBAT`)
  - [x] **Wi-Fi (`CONSYS` `mt6785`) LIVE & INTERNET 100%!** `wlan0`/`wlan1` auto-start via `prop_stub.c` + `wmt_launcher` asli Xiaomi; terhubung `WPA2-PSK` (`wpa_supplicant` + `tmpfs /data` + `wpa_cli` + `udhcpc`, `-51 dBm`, `86.7 MBit/s`, IP `10.210.64.122/24`, `ping 8.8.8.8` **`0%` loss / `45.7 ms`**, DNS `google.com` OK)
  - [x] **NAT Wi-Fi → DockDroid + DHCP/DNS LIVE!** `ip_forward=1` + `iptables MASQUERADE` + `scripts/dhcpd_mini.c` (`dock0` `192.168.250.1/24` → `eth0` `192.168.250.2/24`, DNS `8.8.8.8/1.1.1.1`) → **`ping google.com` dari dalam Android DockDroid `0%` loss (`36.5–43.7 ms`)!**
  - [x] **BT/GPS/FM char devices LIVE:** `bt_drv.ko` (`/dev/stpbt`), `gps_drv.ko` (`/dev/stpgps`), `fmradio_drv.ko` (`/dev/fm`, config `0x6631` OK)
  - [x] **Vibrator, Flashlight (`torch-light0`, max `2047`), LED Notifikasi (`white`, max `13`)** terverifikasi via sysfs `/sys/class/leds/` + `vibrate()` ditambahkan di `os-hal/src/led.rs`
  - [x] **Audio ALSA `mt6785-mt6359` + `tfa98xx` smart amp LIVE!** `scripts/spk_test.c` mode `spk`: `TFA98XX Firmware=1` + `Ext_Speaker_Amp Switch=1` → **`tfa_dev_start success (1)`**, memutar `spk.wav` (`263,660 B`) & `spk_cal_sweep.wav` (`529,104 B`) di `48 kHz S32_LE` (**terkonfirmasi bunyi keras & jelas**).
  - [x] **Sensor misc:** dipindahkan ke `os-hal/src/soc/mtk/sensor.rs`; hanya `acc` & `gyro` yang diaktifkan (`mag`/`als`/`ps`/`baro` dimatikan agar tidak memicu `input buffull` pada `SCP_nanoHub`)
  - [x] **HWC2 zero-copy (`hwcomposer.mt6785.so`)** — terverifikasi live di `/tmp/compositor.log`: `DISPLAY(hwc2): AKTIF /vendor/lib64/hw/hwcomposer.mt6785.so (ver=0x2000001 disp=0 ui=2 app=3(1) panel=1080x2340 hotplug=1) — ZERO-COPY!` (tersisa 1 spike `LAMBAT: gambar 26592 us`, `msk=216` untuk investigasi lanjut bila berulang)
  - [ ] Integrasi BT/GNSS HAL, modem `CCCI`, kamera, fingerprint

## Tahap 8, 9 & 10 — Runtime, Auto-Start Permanen & Flash
- [x] Pakai ulang `02-dockdroid/android-runtime/arm64/` generik (di `/mnt/userdata/dockdroid/`, bind otomatis ke `/var/lib/dockdroid/`)
- [x] Fix `pivot_root` → `MS_MOVE + chroot` fallback di `02-dockdroid/crates/dockdroid-container/src/lib.rs`
- [x] **OrangeFox R11 A10 permanen di `recovery` (`/dev/sdc1`)** — terverifikasi boot & `Keep Read Only` (quirk: `brightness=0` saat timeout, set `300s`)
- [x] **Disable `vbmeta` AVB** dengan Platform-Tools `fastboot` v37.0.3 (`--disable-verity --disable-verification`)
- [x] **Auto-start permanen Mini OS + GPU Mali-G76 + DockDroid tanpa PC:**
  - `boot-minios-begonia-q-auto.img` (`11,821,056 B`, SHA1 `641bdae0a680358976bbd716a1db8333cd12a06e`, `hdr_ver=2`) di `/dev/sdc34` (`boot`)
  - `/mnt/cache/minios/{os-init, compositor, envd, device.toml, wmt_helper, start-minios.sh}` di `/dev/sdc41` (`cache`, ext4 tidak terenkripsi)
  - Skrip reusable di `scripts/{start-minios.sh, pack_auto.py, reboot_arg.c, wmt_helper.c}`
- [x] Terverifikasi boot mandiri (`up 0 min`, 0 perintah PC), layar hidup, sentuhan 10 jari, USB RNDIS `192.168.7.2:23` aktif
- [x] **DockDroid auto-start `ready=true` dalam `6.2s`!** (`hw_gpu_ready` fix di `lifecycle.rs` + `fix_dev_perms()` setelah `mdev -s` di `start-minios.sh`; `zygote64`, `system_server`, `surfaceflinger`, `com.android.launcher3`, `503 MB` RAM used / `4858 MB` free, jaringan `dock0` `192.168.250.1/24` ↔ `eth0` `192.168.250.2/24` aktif)
- [x] **Wi-Fi `CONSYS` auto-start (`wlan0` & `wlan1`)** lewat `prop_stub.c` + `/vendor/bin/wmt_launcher -p /vendor/firmware/` asli Xiaomi (`WMT turn on WIFI success!`)
- [ ] `/run/os-gpu.log` dicek rutin (`0` baris `LAMBAT`)
- [ ] Rootfs Mini OS mandiri murni (tahap akhir jika ingin 0% MIUI di `system`/`userdata`)
