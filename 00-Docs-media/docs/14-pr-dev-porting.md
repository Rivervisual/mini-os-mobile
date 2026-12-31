# 14 — Notes PR Dev: Optimasi & Porting Multi-Device

Catatan kerja bertahap untuk membuat `04-mini-os`, `02-dockdroid`, dan `01-ports-target` makin optimal dan mudah di-porting ke perangkat lain.

- **Tanggal dibuat:** 2026-12-27
- **Arsitektur aktif:** `00-Docs-media/` · `01-ports-target/` · `02-dockdroid/` · `04-mini-os/`
- **Cara pakai:** kerjakan satu per satu dari atas ke bawah (atau pilih sesuai kebutuhan); ubah `[ ]` menjadi `[x]` setelah terverifikasi.

---

## Ringkasan Posisi Saat Ini

- Kerapian struktur folder & pemisahan repo: **~85%**
- Kesiapan porting langsung ke HP ke-2 (cukup isi `01-ports-target/`): **~30–40%**
- Semua perubahan pasca-refactor **belum diuji boot di Redmi 3S fisik** (uji ini adalah Gate #1 sebelum perubahan besar berikutnya).

```mermaid
flowchart TD
    G0["Sudah Selesai:<br/>Refactor folder, --gpu-egl/--gpu-nodes,<br/>overlay generik, path NDK, validasi awal"]
    G0 --> G1["Tahap A: Uji Fisik Redmi 3S<br/>(smoke test EROFS, cgroup, GPU, Brave)"]
    G1 --> G2["Tahap B: Quick-Win PC<br/>(PR #3, #4, #7, #10, #14, #15, #16)"]
    G2 --> G3["Tahap C: HP Ke-2 & Layar Modern<br/>(PR #1, #2, #5, #6, #8, #9)"]
    G3 --> G4["Tahap D: Jangka Panjang DockDroid<br/>(PR #11, #12, #13)"]
```

---

## Sudah Selesai (Jangan Dikerjakan Ulang)

- [x] Rename folder utama: `DockDroid` → `02-dockdroid`, `OS Project` → `04-mini-os`, semua arsip/legacy dipindah ke `.Anything else/` (QEMU dihapus, ruang `E:` bebas ~116 GB).
- [x] Link `docs/` & `design-preview/` diarahkan ke `00-Docs-media/` (termasuk `04-mini-os/tools/uji_kadar.py`).
- [x] `02-dockdroid`: flag `--gpu-egl` dan `--gpu-nodes` di `dockdroid-core/src/config.rs` (unit test `9/9`).
- [x] `02-dockdroid`: overlay GPU & codec generik di `dockdroid-container/src/lib.rs` (tidak lagi hardcoded `libEGL_adreno.so` atau wajib `venus.mdt` untuk non-Qualcomm); node `--gpu-nodes` otomatis di-bind; 1 pintu `/var/lib/dockdroid/overlays/`.
- [x] `04-mini-os`: `os-init/src/dockdroid.rs` meneruskan `--gpu-egl` & `--gpu-nodes` dari `/etc/device.toml`.
- [x] `04-mini-os`: `os-hal/src/device.rs` mendukung `display_backend` (`mdp`/`hwc`) dengan default netral (`egl=""`, `gpu_nodes="fb0"`); `phone.rs` memakai label `"/sys/class/net/wlan0"`.
- [x] `04-mini-os`: default `ANDROID_NDK` di `compositor/build.sh` diarahkan ke `../../.Anything else/android-ndk-dl/android-ndk-r27c`.
- [x] `04-mini-os`: `tools/build-device.ps1` memvalidasi `display_backend` & kecocokan `libEGL_<egl>.so` di `vendor-blobs/gpu-overlay/`.
- [x] Build & test PC hijau: `dockdroid-core`/`net`/`power` (`15/15`), `dockdroid` release `aarch64` & `x86_64`, `os-hal` (`15/15`), `os-init` `aarch64` check.

---

## Daftar PR Terbuka (Kerjakan Satu per Satu)

### 1. Layar & Grafis (`04-mini-os/compositor/` & `os-init/`)

- [ ] **PR #1 — Backend DRM/KMS & HWC2 (`compositor/display_hwc.c`)** `[Butuh HP fisik non-MDP5]`
  - *Kendala:* `display_hwc.c` masih stub (`return 0;`) dan `display_mdp.c` khusus Qualcomm MDP5 (`MSMFB_ATOMIC_COMMIT`).
  - *Solusi:* Implementasi DRM/KMS atomic commit generik (`drmPrimeFDToHandle` → `drmModeAddFB2` → `drmModeAtomicCommit`), plus fallback HWC2 bila vendor mewajibkannya.
  - *File:* `04-mini-os/compositor/display_hwc.c`

- [ ] **PR #2 — Dukungan Gralloc4 / AIDL Allocator & `dma_heap`** `[Butuh HP fisik Android 10+]`
  - *Kendala:* `compositor/start.sh` hanya mencari `gralloc.(msm|mt|exynos).so` lama + `ion`; `gpu.c` masih `dlopen("/system/lib64/libEGL.so")`.
  - *Solusi:* Tambah jalur alokasi modern (`dma_heap` + Gralloc4/AIDL Allocator & Mapper) sambil tetap menjaga jalur legacy `ion`/gralloc untuk HP kernel 4.19.
  - *File:* `04-mini-os/compositor/start.sh`, `04-mini-os/compositor/gpu.c`

- [x] **PR #3 — Integrasi build `compositor` ke `build-device.ps1`** `[Bisa di PC]`
  - *Kendala:* `compositor/out/compositor` masih harus dibangun manual lewat Git Bash & env `DISPLAY_BACKEND`.
  - *Solusi:* Tambah opsi `-BuildCompositor` di `build-device.ps1` yang otomatis memakai `display_backend` dari `device.toml` dan path NDK di `.Anything else/android-ndk-dl/`. Sekalian rebuild `compositor/out/compositor` agar log timing `scene.c` aktif.
  - *File:* `04-mini-os/tools/build-device.ps1`, `04-mini-os/compositor/build.sh`

- [x] **PR #4 — Resolusi dinamis di WSL2 runner** `[Bisa di PC]`
  - *Status:* `--res WxH` / `OS_RES` / `device.toml` `ui_width`, plus `fit_aspect()` dinamis & `wslg_runner.rs` dipecah menjadi 5 modul di `wslg_runner/`.
  - *Kendala:* `wslg_runner.rs` masih hardcoded `720x1280`.
  - *Solusi:* Baca resolusi dari env var / argumen CLI / `device.toml` agar profil HP FHD+ atau rasio tinggi (mis. `1080x2400`) bisa diuji di WSL2.
  - *File:* `04-mini-os/crates/os-init/src/wslg_runner.rs`

---

### 2. Bootloader, Kernel & Partisi (`01-ports-target/` & `04-mini-os/tools/`)

- [ ] **PR #5 — Dukungan `boot.img` modern (header v2/v3/v4, `vendor_boot`, A/B, AVB)** `[Saat ada HP ke-2]`
  - *Kendala:* `bootimg_tool.py` masih mengasumsikan `boot.img` header v0 (seperti Redmi 3S).
  - *Solusi:* Dukung parser header v0–v4 (atau integrasi `magiskboot`) serta kunci `header_version`, `has_vendor_boot`, `ab_slot` di `boot-meta.json`.
  - *File:* `01-ports-target/tools/bootimg_tool.py`, `04-mini-os/tools/build-device.ps1`, `01-ports-target/devices/_template/`

- [ ] **PR #6 — Penanganan `userdata` terenkripsi (FBE)** `[Saat ada HP ke-2]`
  - *Kendala:* Rootfs Alpine di `userdata` diasumsikan ext4 unencrypted; HP Android modern umumnya memakai FBE.
  - *Solusi:* Dokumentasikan syarat unencrypted + opsi rootfs di partisi alternatif / image file pada `check-device.ps1` & `01-ports-target/README.md`.
  - *File:* `04-mini-os/tools/check-device.ps1`, `01-ports-target/README.md`

- [x] **PR #7 — Rapikan perilaku `devtmpfs` vs `mknod` manual** `[Bisa di PC + verifikasi HP]`
  - *Kendala:* Kernel 4.19 tidak punya `devtmpfs` (butuh `mknod` manual di `sys.rs`), sedangkan kernel 5.x/6.x sudah punya `devtmpfs`.
  - *Solusi:* Pastikan setiap `mknod` otomatis dilewati dengan log jelas ketika node sudah tersedia dari `devtmpfs`.
  - *File:* `04-mini-os/crates/os-init/src/sys.rs`

---

### 3. Driver Hardware Lintas Vendor (`04-mini-os/crates/os-hal/` & `os-init/`)

- [x] **PR #8 — Adapter Wi-Fi per vendor & pembatasan workaround WCNSS** `[Bisa di PC sebagian; uji penuh di HP]`
  - *Status:* workaround `key_mgmt=WPA-PSK` + `ieee80211w=0` dibatasi hanya saat `wifi_driver == "wcnss"` (`os-hal` unit test `16/16`). Adapter vendor baru (`qcacld`/`gen4m`/`brcmfmac`) ditambah saat ada HP ke-2.
  - *Kendala:* Wi-Fi baru mendukung Pronto `wcnss`; `os-hal/src/radio.rs` menerapkan workaround WPA2/PMF mati secara global.
  - *Solusi:* Pisahkan inisialisasi per `wifi_driver` (`wcnss`, `qcacld`, `gen4m`, `brcmfmac`) dan aktifkan workaround PMF hanya saat `wifi_driver == "wcnss"`.
  - *File:* `04-mini-os/crates/os-init/src/sys.rs`, `04-mini-os/crates/os-hal/src/radio.rs`

- [x] **PR #9 — Profil kemampuan (`features`) untuk audio, BT, kamera, sensor, RIL** `[Bisa dirancang di PC]`
  - *Kendala:* Belum ada standar lintas vendor untuk subsistem selain display/touch/Wi-Fi/baterai/RNDIS.
  - *Solusi:* Tambah daftar `features` di `device.toml` + kontrak trait jelas di `os-hal` agar porting bisa bertahap (boot → layar → sentuh → Wi-Fi → DockDroid → audio → sensor → modem).
  - *File:* `04-mini-os/crates/os-hal/src/device.rs`, `04-mini-os/crates/os-hal/src/lib.rs`, `01-ports-target/devices/_template/device.toml`

---

### 4. ROM & Container (`02-dockdroid/`)

- [x] **PR #10 — Node video codec dinamis (hapus hardcode `video32`/`video33`)** `[Bisa di PC]`
  - *Kendala:* `dockdroid-container/src/lib.rs` masih hardcoded `for n in ["video32", "video33"]` (khas `msm_vidc`).
  - *Solusi:* Deteksi otomatis dari `/sys/class/video4linux/*/name` atau terima argumen dari `device.toml`.
  - *File:* `02-dockdroid/crates/dockdroid-container/src/lib.rs`

- [ ] **PR #11 — Lepas ketergantungan ABI `waydroid` di ROM** `[Jangka panjang]`
  - *Kendala:* 34+ ELF & 4 JAR/DEX framework (`waydroidplatform`, `hwcomposer.waydroid.so`, `persist.waydroid.*`, dll.) membuat ganti ke GSI/AOSP murni tidak bisa instan.
  - *Solusi:* Jangka pendek tetap dianggap kontrak internal; jangka panjang buat skrip build GSI/Android custom dengan namespace `dockdroid`.
  - *File:* `02-dockdroid/android-runtime/` *(jangan binary-patch image!)*

- [ ] **PR #12 — Eliminasi 6 daemon ELF32 (32-bit) di ROM** `[Jangka panjang]`
  - *Kendala:* Audio, OMX, mediaserver, camera, DRM, dan CAS masih 32-bit — akan gagal di HP modern berkernel 64-bit-only tanpa `CONFIG_COMPAT`.
  - *Solusi:* Rebuild ke-6 daemon ke `arm64`, atau migrasi base ROM Android 14+ yang sudah 64-bit-only penuh.
  - *File:* `02-dockdroid/android-runtime/arm64/`

- [x] **PR #13 — Jembatan notifikasi `dockdroid-notify` & keputusan guest `agent/`** `[Bisa di PC]`
  - *Status:* `/run/dockdroid/notif.sock` sudah tersambung dari `os-init/src/dockdroid.rs` ke `os-ui` (`push_android_notification`, mengikuti saklar `notif_android`). Diperbaiki 2026-12-29 di [PR #25](15-plan-perbaikan-arsitektur.md): pengirim `NotifBridge` ada di stub SystemUI, dan socket dipasang ke container.
  - *Kendala awal (sudah selesai):* `dockdroid-notify/src/lib.rs` masih `TODO` dan folder `agent/` sisi guest belum ada.
  - *Solusi:* Hubungkan `notif.sock` ke panel notifikasi `os-ui` (Kadar), lalu putuskan apakah cukup pakai `service call` atau butuh guest agent ringan.
  - *File:* `02-dockdroid/crates/dockdroid-notify/src/lib.rs`, `04-mini-os/crates/os-init/src/dockdroid.rs`

---

### 5. Workflow Developer & Validasi (`01-ports-target/` & `04-mini-os/tools/`)

- [x] **PR #14 — Validator perangkat satu perintah (`validate-device.ps1`)** `[Bisa di PC]`
  - *Status:* terverifikasi `mi8937` (`PASS=24 | WARN=1 | FAIL=0`).
  - *Kendala:* Belum ada satu perintah yang memvalidasi `device.toml`, `boot-meta.json`, kernel `.config` (`NAMESPACES`, `SYSVIPC`, `CGROUP_FREEZER`/`cgroup2`, `OVERLAY_FS`, `ANDROID_BINDERFS`, `EROFS_FS`, `ZRAM`, `USB_CONFIGFS_RNDIS`), dan isi `vendor-blobs/`.
  - *Solusi:* Tambah `04-mini-os/tools/validate-device.ps1 -Device <hp>` dengan laporan Pass/Fail + petunjuk perbaikan.
  - *File:* `04-mini-os/tools/validate-device.ps1` *(baru)*

- [x] **PR #15 — Skrip smoke test otomatis lewat USB RNDIS** `[Bisa dibuat di PC, diuji di HP]`
  - *Status:* `04-mini-os/tools/e2e/smoke_test_rndis.py` terverifikasi live ke Redmi 3S (`PASS=10 | FAIL=0`).
  - *Kendala:* Belum ada verifikasi otomatis pasca-boot ke `172.16.42.1:2323`.
  - *Solusi:* Buat skrip yang otomatis mengecek: mount `/var/lib/dockdroid/`, EROFS aktif, backend cgroup v1/v2 & `cpuset.cpus`, tidak ada `zygote_secondary`/`app_process32`, `guest eth0 configured`, `[fw] Mounted`, GPU aktif, Wi-Fi, waktu `READY`, dan buka Brave.
  - *File:* `04-mini-os/tools/e2e/`

- [x] **PR #16 — Manifest blob perangkat (`blobs-manifest.json`)** `[Bisa di PC]`
  - *Kendala:* `vendor-blobs/` tidak mencatat asal ROM, daftar file wajib, dan SHA256.
  - *Solusi:* Tambah template opsional `blobs-manifest.json` di `01-ports-target/devices/_template/` agar developer lain bisa mereproduksi blob dengan pasti.
  - *File:* `01-ports-target/devices/_template/blobs-manifest.json` *(baru)*

---

## Gate Wajib: Uji Redmi 3S Fisik

- [x] Cek baterai (`capacity` & `voltage_now` — **97% / 4.33 V**).
- [x] Build `-Fast` (`--profile ukur`) + `fastboot boot` RAM (`26.56 MB`, `1.59s`, eMMC `boot` belum disentuh).
- [x] **EROFS+LZ4HC** aktif (`system.img` `974 MB` + `vendor.img` `183 MB`, hemat **−1.04 GB**).
- [x] **64-bit-only penuh** (`abi=arm64-v8a`, `abi32=` kosong, `init.zygote64_only.rc` + `ro.zygote=zygote64_32`, nol `zygote` 32-bit).
- [x] **`cgroup.freeze` v2** aktif (`freezer backend = V2, resource_v2 = true`, `before=0 → frozen=1 → thawed=0`).
- [x] **Auto-detect DPI `sw360dp`** (`320 dpi` di Redmi 3S, bukan tablet `640dp`) & **Multi-touch Protocol B dinamis** (`ABS_MT_SLOT` auto-detect).
- [x] **GPU & Warna OK:** `/mnt/compositor` aktif (`14.9 ms/frame`, 60 FPS), Brave memakai Adreno 505 HW (`/vendor/lib64/egl/libGLESv2_adreno.so`).
- [x] **Bersih-bersih HP:** backup `*.ext4.bak` (`~2.2 GB`) dihapus & 4 bloatware aman di-disable (`se`, `localtransport`, `providers.contacts`, `gallery3d`).
- [x] **Auto-AOT generik (`cmd package compile -m speed`)** di `dockdroid.rs` — berjalan non-blocking di background untuk **semua app user** (`pm list packages -3`: Brave, WhatsApp, Facebook, Threads, dll.) yang belum `status=speed`. *(Teruji di Brave: `status=speed` `arm64`, cold start `3.34s` di Cortex-A53 `1.4 GHz`, warm `< 0.5s`.)*
- [x] **Final release & flash permanen:** `rust-os-mi8937.img` (`25.37 MB`, ThinLTO) terverifikasi di RAM (`READY ~12s` / total `21.5s`, baterai `99%`), di-flash permanen ke `boot` eMMC (`FLASH_RC=0`), dan lulus cold boot eMMC (`EMMC_VERIFY_PASS=OK`: `READY ~13s` / total `24.5s`, RAM tersedia `1,310 MB`, disk `2.5 GB / 9.7 GB`).

### PR Baru dari Hasil Uji Fisik Redmi 3S

- [x] **PR #19 — `ImeStub.apk` (~13 KB) + sambung Keyboard Rust Mini OS ke Android** `[Terverifikasi live di Redmi 3S]`
  - *Kendala:* `com.android.inputmethod.latin` sebelumnya memakan `~99–123 MB` RSS (`65 MB` APK).
  - *Status (terverifikasi live di Redmi 3S RAM boot):*
    - Android SDK minimal (`cmdline-tools`, `build-tools;33.0.2`, `platforms;android-33`) terpasang di `C:\Users\farra\tools\android-sdk`.
    - `02-dockdroid/stubs/ime-stub/` membangun `ImeStub.apk` (`12,755 B`, `versionCode=33`, `minSdk=30`, `targetSdk=33`, `versionName=13-stub`, kelas layanan `.LatinIME`, signature v1/v2/v3 terverifikasi).
    - Bind-mount `/var/lib/dockdroid/stubs/ImeStub.apk` → `/system/product/app/LatinIME/LatinIME.apk` (+ mask `oat/`) dan `/run/dockdroid/ime.sock` → `/run/xdg/ime.sock` (`srw-rw-rw-`) aktif.
    - `dumpsys package` & `dumpsys input_method` mengenali `MiniOS Keyboard Bridge` (`com.android.inputmethod.latin/.LatinIME`), `LATIN_PID=` kosong saat idle & setelah Brave dibuka (`used` RAM turun ke `616 MB`).
    - `os-init` (`screen/mod.rs` + `wslg_runner/mod.rs`), `wl_compositor/input.rs` (`send_modifiers`, `char_to_evdev`, `send_ascii_char`), dan `os-ui` (`Field::AndroidIme`, `AndroidImeEvent`) sudah terpasang.
  - *Langkah uji akhir:* tap kolom URL/input di Brave pada layar HP fisik untuk memastikan keyboard Rust OS muncul, mengetik karakter/backspace/enter ke Brave, dan menutup rapi. *(Catatan: eMMC `boot` masih memakai build `--release` sebelumnya sampai di-build ulang `--release` & flash setelah uji visual OK.)*
- [x] **PR #20 — Perbaiki `mediaswcodec` crash-loop (`libdmabufheap.so` hilang)** `[Bisa di PC]`
  - *Status:* terverifikasi 0 proses `mediaswcodec` aktif di Redmi 3S.
  - *Kendala:* di `system.erofs.img`, `/apex/com.android.media.swcodec/bin/mediaswcodec` restart tiap 5s karena `libdmabufheap.so` tidak ditemukan oleh `libcodec2_vndk.so`.
  - *Solusi:* cek keberadaan `libdmabufheap.so` di `system.zip` / `vendor.img` atau mask service bila memang tidak dipakai.
- [x] **PR #21 — Sinkronisasi HW vsync Android (60 FPS penuh di Brave)** `[Terverifikasi live di Redmi 3S RAM boot]`
  - *Kendala:* `dumpsys SurfaceFlinger` sebelumnya menunjukkan `mPrimaryHWVsyncEnabled=0` dan `hwcomposer.waydroid.so` tidak mendapat `wp_presentation`.
  - *Solusi:* menambahkan global `wp_presentation` v1 (`CLOCK_MONOTONIC`) dan event `wp_presentation_feedback.presented` (`16,666,666 ns`, `VSYNC|HW_CLOCK`) di `wl_compositor/{wire.rs,client.rs,protocol.rs,mod.rs}` saat `finish_frame()`. `vendor.gralloc.disable_ubwc=1` sengaja dipertahankan karena `display_mdp.c` memakai plane linear `RGBA`/`BGRA`.
  - *Verifikasi Redmi 3S:* `hwcomposer: *** presentation_clock_id: clk_id 1 CLOCK_MONOTONIC 1`, `mPrimaryHWVsyncEnabled=1`, `period = 16.67ms, intercept = 0`, `Total missed frame count: 0`, `os-diag.log`: **`300 frame` / 5s (`jeda_max=16–17 ms` = 60 FPS terkunci)**.
- [x] **Fix `BOOT TIMEOUT` 30 detik di `SystemUI.apk` stub** `[Terverifikasi live di Redmi 3S]`
  - *Akar masalah (2 penyebab):* (1) `KeyguardService` lama menolak semua transaksi `IKeyguardService` (`UNKNOWN_TRANSACTION` → `Keyguard drawn timeout` `+5s`), dan (2) `com.android.systemui.wallpapers.ImageWallpaper` hilang sementara `config_enableWallpaperService=true` → `WindowManagerService` menunggu `haveWallpaper` sampai **`BOOT TIMEOUT` `+30.0s`** (`SurfaceFlinger: Boot is finished (41580 ms)`).
  - *Solusi:* rebuild `02-dockdroid/stubs/systemui-stub/` (`16,854 B`, backup lama di `SystemUI.apk.orig`) dengan `KeyguardService` (kode `IKeyguardService` `2` & `11` diekstrak langsung dari `framework.jar`) + `ImageWallpaper` stub minimal (surface hitam).
  - *Hasil nyata Redmi 3S:* `boot_progress_enable_screen` → `wm_boot_animation_done` turun dari **`30,037 ms` → `31 ms`**; `SurfaceFlinger: Boot is finished` turun dari **`41,580 ms` → `11,540 ms` (−30.0 detik!)**; `sys.boot_completed=1` di `~11.5s`; `SystemUI` stub PSS `17.4 MB`; `PASS=10 | FAIL=0`. *(Tinggal uji visual Brave + build final `--release` & flash eMMC.)*
- [x] **PR #22 — Percepat compile `os-ui` (layar.rs `867 KB`)** `[Bisa di PC]`
  - *Kendala:* `mini-view-build` menghasilkan `out/layar.rs` `867 KB` (387 baris panjang konstruktor `Simpul { Style { ... } }` bersarang); di `opt-level = 3`, LLVM butuh ~9–11 menit hanya untuk `os-ui`!
  - *Solusi:* set `opt-level = 1` untuk `os-ui` + `incremental = true` + `strip = true` di `[profile.ukur]` (`-Fast`), sementara `[profile.release]` tetap `opt-level = 3` + ThinLTO untuk final performance. *(Catatan jangka menengah: meringkas codegen `mini-view-build` bisa memangkas waktu `--release` juga.)*

---

## Catatan Bersih-Bersih Kecil (Opsional)

- [x] Rapikan 1 warning `clashing_extern_declarations` (`sendmsg`) di `04-mini-os/crates/os-init/`.
- [ ] Rapikan warning unused dependency `libc` di `02-dockdroid/crates/dockdroid-net/Cargo.toml`. *(Dicek: `libc` tetap dipakai di blok `#[cfg(target_os = "linux")]`, jangan dihapus.)*
- [ ] Rapikan 24 warning di `04-mini-os/crates/os-ui/` (saat tidak mengganggu WIP Kadar).
- [ ] Hapus cangkang kosong `OS Project/` dari Explorer setelah proses yang menguncinya (Brave/IDE) ditutup.

---

## Workflow Ideal Porting Device (7 Fase)

Target akhirnya: developer cukup menyentuh `01-ports-target/`, *fail-fast* di PC sebelum menyentuh HP, dan tidak pernah menebak angka hardware.

```mermaid
flowchart TD
    F0["Fase 0 — Probe & Backup (read-only)<br/>check-device.ps1 → fakta HP + backup stock-boot.img"]
    F0 --> F1["Fase 1 — Scaffold Folder<br/>salin _template/ → devices/&lt;merek-codename&gt;/"]
    F1 --> Q{"Chipset sudah ada<br/>di platforms/?"}
    Q -->|"Belum"| F2["Fase 2 — Build Kernel SoC<br/>(sekali per chipset: config, patches, Image)"]
    Q -->|"Sudah"| F3
    F2 --> F3["Fase 3 — Ekstrak Blob Hardware<br/>vendor-blobs/{gpu-overlay, codec, firmware}<br/>+ blobs-manifest.json (SHA256)"]
    F3 --> F4["Fase 4 — Validate di PC (fail-fast)<br/>validate-device.ps1 → cek TOML, kernel, blob"]
    F4 -->|"Ada gagal"| F3
    F4 -->|"Lulus"| F5["Fase 5 — Build 1 Perintah<br/>build-device.ps1 -Device &lt;hp&gt; -BuildCompositor"]
    F5 --> F6["Fase 6 — Uji RAM + Smoke Test RNDIS<br/>fastboot boot → cek EROFS, GPU, Wi-Fi, Brave"]
    F6 -->|"Gagal"| FIX["Baca log RNDIS → perbaiki config/overlay"]
    FIX --> F4
    F6 -->|"Lulus"| F7["Fase 7 — Flash Aman & Catat Status<br/>cek baterai → fastboot flash boot → README.md"]
```

### Aturan Emas Porting
1. Jangan sentuh `04-mini-os/` atau `02-dockdroid/` kecuali menambah backend umum baru.
2. Semua nilai `device.toml` & `boot-meta.json` wajib berasal dari HP asli (`TODO` bila belum terbaca).
3. Gagal cepat di PC (`validate-device.ps1`) sebelum `fastboot boot`.
4. Loop iterasi cepat lewat RAM (`reboot-bootloader` → `fastboot boot` → smoke test RNDIS) tanpa flash berulang.
5. Porting bertahap: `Kernel boot` → `Layar` → `Sentuh` → `USB RNDIS` → `Wi-Fi` → `GPU` → `DockDroid READY` → `Brave` → `Audio/Sensor/Modem`.

### Kondisi Sekarang vs Ideal

| Fase | Ideal | Kondisi Sekarang |
|---|---|---|
| 0. Probe | 1 perintah (fakta + cek baterai + backup) | `check-device.ps1` sudah ada (read-only), belum auto-backup |
| 1. Scaffold | Otomatis generate folder & file | Manual salin `devices/_template/` |
| 2. Kernel | Sekali per SoC di `platforms/` | **Sudah benar** (`qcom-msm8937/` aktif) |
| 3. Blob | Ada `blobs-manifest.json` (SHA256) | Manual *(PR #16)* |
| 4. Validate | `validate-device.ps1` (fail-fast) | Baru validasi dasar di `build-device.ps1` *(PR #14)* |
| 5. Build | 1 perintah + auto-build `compositor` | `os-init` & `compositor` masih terpisah *(PR #3, #5)* |
| 6. Smoke test | Otomatis lewat USB RNDIS | Manual *(PR #15)* |

---

## Strategi Otomasi Tanpa AI (2 Skrip Terpisah)

> **Catatan jujur:** 1-click penuh **tidak mungkin** untuk HP yang belum pernah dikenal (beda unlock bootloader, source kernel/patch, display/gralloc/Wi-Fi vendor, partisi A/B/AVB/FBE, dan quirk fisik tiap HP). Namun **100% bisa 1-click** untuk setiap HP yang *sudah* lulus porting dan terdaftar di `01-ports-target/devices/`.

```mermaid
flowchart TD
    U["User colok USB & klik .bat"] --> Q{"Model HP sudah ada di<br/>01-ports-target/devices/?"}
    Q -->|"SUDAH (supported)"| I["Install-OS.bat — 100% 1-CLICK (0 AI)<br/>cek baterai & unlock → backup → build/ambil image<br/>→ fastboot boot → smoke test → konfirmasi → flash"]
    Q -->|"BELUM (HP baru)"| P["Port-Wizard.bat — OTOMATIS ~70% (0 AI)<br/>probe fakta HP → buat folder device.toml/boot-meta<br/>→ cek kernel .config → validasi → uji RAM"]
    P --> M["Sisa ~30% (butuh dev / AI):<br/>cari & patch kernel, ekstrak blob langka,<br/>debug layar hitam / Wi-Fi / bootloop"]
```

- [x] **PR #17 — `Port-Wizard.bat` (semi-otomatis untuk HP baru, 0 AI)** `[Setelah PR #14 & #15]`
  - *File:* `01-ports-target/Port-Wizard.bat`, `01-ports-target/tools/port-wizard.ps1`.
- [x] **PR #18 — `Install-OS.bat` (1-click penuh untuk HP yang sudah didukung, 0 AI)** `[Setelah Gate Redmi 3S lulus]`
  - *File:* `01-ports-target/Install-OS.bat`, `01-ports-target/tools/install-os.ps1`.
