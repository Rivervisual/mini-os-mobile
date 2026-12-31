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

## Tahap 4 & 5 — Kernel (`mtk-mt6785` / Linux 4.14.x)
- [x] Isi `platforms/mtk-mt6785/kernel/SUMBER.txt`
- [x] Buat `minios.fragment` & `build.sh`
- [x] Clone & build kernel di WSL2 (`os-project`)
- [x] Pin commit SHA stabil ke `SUMBER.txt`
- [x] Verifikasi `.config` hasil build memuat semua `CONFIG_*` container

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
  - [ ] Gyro/sensor MediaTek `mt6785`, Wi-Fi `CONSYS`, modem `CCCI`, kamera (~12 hardware `skip`)
  - [ ] HWC2 zero-copy (`hwcomposer.mt6785.so`) untuk menghilangkan salin CPU `sx_lut`

## Tahap 8, 9 & 10 — Runtime, Auto-Start Permanen & Flash
- [ ] Pakai ulang `02-dockdroid/android-runtime/arm64/` generik
- [x] **OrangeFox R11 A10 permanen di `recovery` (`/dev/sdc1`)** — terverifikasi boot & `Keep Read Only` (quirk: `brightness=0` saat timeout, set `300s`)
- [x] **Disable `vbmeta` AVB** dengan Platform-Tools `fastboot` v37.0.3 (`--disable-verity --disable-verification`)
- [x] **Auto-start permanen Mini OS + GPU Mali-G76 tanpa PC:**
  - `boot-minios-begonia-auto.img` (`11,485,184 B`, SHA1 `405f99e2bd16bbf38a81bf5497cea32993e36133`, `hdr_ver=2`) di `/dev/sdc34` (`boot`)
  - `/mnt/cache/minios/{os-init, compositor, envd, device.toml, start-minios.sh}` di `/dev/sdc41` (`cache`, ext4 tidak terenkripsi, `375.4 MB` bebas)
  - Skrip reusable di `scripts/{start-minios.sh, pack_auto.py, reboot_arg.c}`
- [x] Terverifikasi boot mandiri (`up 0 min`, 0 perintah PC), layar hidup, sentuhan 10 jari, USB RNDIS `192.168.7.2:23` aktif
- [ ] `/run/os-gpu.log` dicek rutin (`0` baris `LAMBAT`)
- [ ] DockDroid status `READY` & bisa buka/tutup app
- [ ] Rootfs Mini OS mandiri murni (tahap akhir jika ingin 0% MIUI di `system`/`userdata`)
