# AGENTS.md — Mi8937 Rust OS + DockDroid

Pintu masuk ringkas untuk agent AI yang bekerja di workspace `e:\1. Project\031 Xiaomi 3S\`.

## Peta 3 Folder Utama
| Folder | Fungsi | Catatan |
|---|---|---|
| `04-mini-os/` | Mini OS native Rust (`os-init`, `os-ui`, `os-hal`, `compositor`) | Backend per vendor SoC dipisah di `crates/os-hal/src/soc/` (`qcom/`, `mtk/`, `exynos/`, `unisoc/`, `kirin/`, `tensor/`) |
| `02-dockdroid/` | Engine container Android pure-Rust + ROM generik (`android-runtime/`) | 0% Python, 0% LXC; `android-runtime/` di-ignore git |
| `01-ports-target/` | Definisi chipset (`platforms/`), skrip umum (`tools/`), profil HP (`devices/mi8937/`, `devices/xiaomi-begonia/`, template `devices/_template/`) | Lihat `01-ports-target/README.md` |

Folder pendukung:
- `.agent/skills/` — **baca skill yang relevan sebelum mulai bekerja:**
  - `dockdroid-device-porting/SKILL.md` — layout DockDroid, 64-bit-only, perintah build/check, alur porting end-to-end
  - `mi8937-dockdroid-dev/SKILL.md` — fakta hardware Redmi 3S (`land`), tombol Power rusak, USB RNDIS, kernel 4.19
  - `kadar-ui-porting/SKILL.md` — aturan porting & uji UI Kadar
- `.Anything else/legacy-waydroid/` — arsip skrip lama (jangan diaktifkan lagi).

## Layout Runtime di HP (1 Pintu)
- `/etc/device.toml` — profil hardware HP
- `/run/dockdroid/` — tmpfs (`ctl`, `notif.sock`, `guest.pid`)
- `/var/lib/dockdroid/` — `dockdroid` (410 KB), `dockdroid.prop`, `init.zygote64_only.rc`, `images/{system.img, vendor.img}`, `stubs/{SystemUI.apk, HomeStub.apk}`, `overlays/{gpu-overlay, codec-overlay}`, `data/`, `root/`

## Aturan Keras (Wajib)
1. **Jangan binary-patch string `waydroid` di `system.img`/`vendor.img`** (beda panjang 8 vs 9 byte, tertanam di 34+ ELF & 4 JAR/DEX framework).
2. **Jangan hapus `/system/lib` & `/vendor/lib` 32-bit secara buta** — runtime aplikasi sudah 64-bit-only (`init.zygote64_only.rc` + `abilist=arm64-v8a`), tapi 6 daemon bawaan ROM (audio, OMX, media, kamera, DRM, CAS) masih ELF32.
3. **Jangan timpa/hapus `02-dockdroid/android-runtime/*/archive/*.zip`** (cadangan asli).
4. **Selalu cek baterai & uji RAM (`fastboot boot`) dulu** sebelum `fastboot flash boot`; jangan tebak `device.toml`/`boot-meta.json`.
5. **Jangan commit** IMEI, serial number, PIN, `*.img`, `*.simg`, `*.zip`, `android-runtime/`, atau `vendor-blobs/`.
6. **Selalu tampilkan test di layar fisik HP saat USB tersambung** — buka app/benchmark lewat tampilan depan Mini OS (bukan tersembunyi di background via `am start`/`apk-launch`), agar user bisa memantau langsung.
7. **Semua app bawaan & UI Mini OS wajib render lewat jalur GPU (`DrawList` / `compositor/scene.c`), bukan CPU** — hindari rasterisasi piksel/mask per-frame di CPU, loop ratusan strip 1 px (`fill_rect_alpha`/`draw_alpha_mask` per baris/kolom), atau upload tekstur besar berulang; deduplikasi `OP_CLIP` di `Susunan::gambar()`, selalu gunakan transaksi `staged_layers` → `commit_layers()`/`rollback_layers()`, dan **dilarang melakukan I/O (`/sys`, `/proc`, disk) di dalam `gambar()`/`render()`** (pakai cache/timer/background thread). Cek `/run/os-gpu.log` untuk memastikan `0` baris `LAMBAT`.
8. **Wajib inspeksi isi ramdisk sebelum repack `boot.img`** — cek `/init` dengan `cpio` terlebih dahulu; jangan pernah menimpa skrip BusyBox `/init` dengan binary `os-init` (~27 MB). Simpan `os-init`/`compositor` di storage (`/cache/minios` atau rootfs), jaga `boot.img` tetap ramping.
9. **Wajib gunakan `fastboot` Platform-Tools terbaru** (`.Anything else/platform-tools/fastboot.exe`), bukan `fastboot.exe` bawaan MiFlash Unlock (tidak mendukung `--disable-verity --disable-verification`).
10. **Waspada quirk MediaTek (`mt6785` / `begonia`):** `fastboot boot` dapat membalas `OKAY` palsu lalu tetap boot dari partisi `boot` internal. Sebelum menyimpulkan "bootloop", cek apakah USB RNDIS (`192.168.7.2:23`) & `uptime` hidup (bisa jadi hanya diam di splash logo bootloader karena `os-init` belum jalan). Saat layar hitam di recovery/OS, cek `/sys/class/leds/lcd-backlight/brightness` & `recovery.log` dulu.
11. **Verifikasi sebelum mengklaim & ringkas dalam eksekusi:** setelah user memberi lampu hijau (`ok`/`gas`), kerjakan tuntas sampai terverifikasi (ukuran byte, SHA1 sebelum `dd`, isi file aktual) lalu lapor hasil singkat — jangan mencicil update atau mengklaim file tertulis sebelum diperiksa.
12. **Aturan 1 pintu SoC di `os-hal/src/soc/`:** kode spesifik chipset taruh di `soc/qcom/`, `soc/mtk/`, dll. — `os-ui` dilarang memanggil `sensor_qrtr` atau `soc::mtk::*` langsung; wajib lewat `os_hal::sensor::read_sensors()` / `os_hal::sensor::stream_accel_gyro()`.

## Perintah Build & Verifikasi Cepat (Windows)
Selalu gunakan `+stable-x86_64-pc-windows-gnu` dan jalankan build `02-dockdroid` dari dalam foldernya agar `rust-lld` terbaca:

```powershell
cargo +stable-x86_64-pc-windows-gnu test --manifest-path "02-dockdroid\Cargo.toml" -p dockdroid-core
Push-Location "02-dockdroid"; cargo +stable-x86_64-pc-windows-gnu build --release --target aarch64-unknown-linux-musl -p dockdroid-cli; Pop-Location
Push-Location "04-mini-os"; cargo +stable-x86_64-pc-windows-gnu check --target aarch64-unknown-linux-musl -p os-init; Pop-Location
# Build cepat saat develop (bukan --release): ~2.5 menit bersih / ~22 detik inkremental
Push-Location "04-mini-os"; cargo +stable-x86_64-pc-windows-gnu build --profile ukur --target aarch64-unknown-linux-musl -p os-init; Pop-Location
# Deploy atomik + verifikasi 1 perintah + guardrail 1 pintu
python "01-ports-target\tools\deploy_os_init.py" --bin "04-mini-os\target\aarch64-unknown-linux-musl\ukur\os-init"
python "01-ports-target\tools\device_health_check.py" --host 192.168.7.2
powershell -ExecutionPolicy Bypass -File "01-ports-target\tools\check_hal_boundaries.ps1"
```

Detail lengkap, checklist porting, dan daftar gap yang belum selesai ada di `.agent/skills/dockdroid-device-porting/SKILL.md` dan `01-ports-target/README.md`.
