# Porting Docs Readme — Mini OS + DockDroid

Panduan *step-by-step* end-to-end untuk melakukan porting **Mini OS (`04-mini-os/`) + DockDroid (`02-dockdroid/`)** ke HP Android baru.

- **Perangkat #1 (Referensi)**: Xiaomi Redmi 3S (`land` / `mi8937` / Snapdragon 430 / Adreno 505 / MDP5)
- **Perangkat #2 (Target Baru)**: Xiaomi Redmi Note 8 Pro (`begonia` / `mt6785` / MediaTek Helio G90T / Mali-G76)

---

## Alur Porting End-to-End (Vertikal)

```mermaid
flowchart TD
    A["Tahap 1: Cek Hardware & Bootloader (ADB)"] --> B["Tahap 2: Backup Anti-Brick (Fastboot ROM Stock)"]
    B --> C["Tahap 3: Ekstrak boot.img & Isi boot-meta.json + device.toml"]
    C --> D["Tahap 4: Riset & Siapkan Kernel Platform (SUMBER.txt + minios.fragment)"]
    D --> E["Tahap 5: Build Kernel di WSL2 (Image.gz-dtb)"]
    E --> F["Tahap 6: Display Backend & HAL (MDP5 / HWC)"]
    F --> G["Tahap 7: Siapkan GPU/Codec Overlay (vendor-blobs)"]
    G --> H["Tahap 8: Pasang Mini OS + DockDroid ARM64 Generik"]
    H --> I["Tahap 9: Uji Aman di RAM (fastboot boot)"]
    I --> J["Tahap 10: Flash Permanen (Setelah Lolos Uji RAM)"]
```

---

## Tabel Status Perangkat #2 (`begonia`)

| Tahap | Fokus | Status `begonia` |
|---|---|---|
| 1 | Cek Hardware & `/proc/config.gz` | Selesai |
| 2 | Backup Fastboot ROM `V12.0.4.0.QGGIDXM` | Selesai |
| 3 | Ekstrak `boot.img` & isi `boot-meta.json` + `device.toml` | Selesai |
| 4 | Riset repo kernel `4.14.x`, buat `SUMBER.txt`, `minios.fragment`, `build.sh` | Selesai |
| 5 | Clone & build kernel `mt6785` di WSL2 (`os-project`) | Belum |
| 6 | Implementasi/uji `display_hwc.c` (`DISPLAY_BACKEND=hwc`) | Belum |
| 7 | Siapkan `vendor-blobs/gpu-overlay/` (Mali-G76) | Belum |
| 8 | Integrasi runtime generik `02-dockdroid/android-runtime/arm64/` | Siap dipakai |
| 9 | Uji RAM (`fastboot boot`) — layar, touch, USB RNDIS, GPU log | Belum |
| 10 | Flash permanen (`fastboot flash boot`) | Belum |

---

## Tahap 1 — Cek Hardware & Bootloader
Pastikan **USB Debugging** aktif di HP, lalu cek lewat `adb`:
- Bootloader **unlocked** (`ro.boot.flash.locked=0`, `ro.boot.verifiedbootstate=orange`).
- Arsitektur **ARM64** (`ro.product.cpu.abi=arm64-v8a`), **Treble** (`ro.treble.enabled=true`).
- Versi Android, MIUI/incremental, SoC, GPU, resolusi layar, dan baterai (`level` & `voltage`).
- Cek fitur kernel bawaan lewat `/proc/config.gz` dan `/proc/filesystems`:
  - Wajib: `CONFIG_NAMESPACES` (`UTS_NS`, `IPC_NS`, `PID_NS`, `NET_NS`, `USER_NS`), `CONFIG_SYSVIPC`, `CONFIG_CGROUPS`, `CONFIG_CGROUP_FREEZER`, `CONFIG_OVERLAY_FS`, `CONFIG_ANDROID_BINDER_IPC`, `CONFIG_ANDROID_BINDERFS`, `CONFIG_ZRAM`, `CONFIG_USB_CONFIGFS_RNDIS`.

---

## Tahap 2 — Backup Anti-Brick (Wajib)
Sebelum mengubah apa pun pada HP:
- Simpan **Fastboot ROM resmi** yang cocok persis dengan versi firmware HP (contoh `begonia`: `V12.0.4.0.QGGIDXM`) di **luar repo git** (mis. `E:\backups\begonia\`).
- Pastikan di dalam arsip terdapat `boot.img`, `dtbo.img`, `vbmeta.img`, `recovery.img`, dan `flash_all.bat`.
- Jangan pernah commit `*.img`, `*.simg`, `*.tgz`, `*.zip`, IMEI, serial number, atau `vendor-blobs/`.

---

## Tahap 3 — Ekstrak `boot.img` & Isi Profil Perangkat
1. Ekstrak hanya `boot.img`, `dtbo.img`, dan `vbmeta.img` dari arsip backup.
2. Baca header `boot.img` (magic `ANDROID!`) untuk mendapatkan nilai asli tanpa menebak:
   - `header_version`, `pagesize`, `base`, `kernel_offset`, `ramdisk_offset`, `tags_offset`, `os_version`, `os_patch_level`, `cmdline`.
3. Isi folder `01-ports-target/devices/<brand>-<codename>/`:
   - `device.toml` — resolusi layar, `egl`, `display_backend`, ABI, SoC. Tandai field yang belum diketahui sebagai `TODO`.
   - `boot-meta.json` — hasil baca header `boot.img`.
   - `README.md` — ringkasan fakta hardware & checklist.

---

## Tahap 4 — Riset & Siapkan Platform Kernel
1. Buat/isi `01-ports-target/platforms/<vendor>-<soc>/kernel/`:
   - `SUMBER.txt` — repo kernel vendor yang sesuai versi kernel HP (contoh `begonia`: `4.14.x`).
   - `minios.fragment` — hanya opsi `CONFIG_*` yang belum aktif di stock kernel.
   - `build.sh` — skrip merge fragment + compile `Image.gz-dtb` di WSL2 (`os-project`).
2. Untuk perangkat MediaTek (`mt6785`), gunakan **vendor kernel 4.14** (bukan mainline) karena display, modem, dan power management belum matang di mainline.

---

## Tahap 5 — Build Kernel di WSL2
1. Clone source kernel di WSL2 (`os-project`) sesuai `SUMBER.txt`.
2. Jalankan `build.sh` untuk menghasilkan `Image.gz-dtb`.
3. Pin commit SHA kernel yang stabil ke `SUMBER.txt`.
4. Verifikasi `.config` hasil build memuat seluruh opsi container wajib.

---

## Tahap 6 — Display Backend & HAL
- **Perangkat #1 (`mi8937`)**: menggunakan Qualcomm **MDP5** (`04-mini-os/compositor/display_mdp.c`).
- **Perangkat #2 (`begonia`)**: menggunakan jalur non-MDP5 **`04-mini-os/compositor/display_hwc.c`** (`DISPLAY_BACKEND=hwc`).
- Aturan performa wajib: seluruh UI Mini OS dirender lewat jalur GPU (`DrawList` / `scene.c`), tanpa I/O (`/sys`, `/proc`, disk) di dalam `render()`.

---

## Tahap 7 — GPU & Codec Overlay
- Simpan blob khusus GPU HP di `01-ports-target/devices/<brand>-<codename>/vendor-blobs/gpu-overlay/` (git-ignored).
- Jangan mencampur overlay Adreno (`mi8937`) ke Mali (`begonia`).

---

## Tahap 8 — Pasang Mini OS + DockDroid ARM64 Generik
- Gunakan `02-dockdroid/android-runtime/arm64/` apa adanya (generik ARM64).
- **Aturan keras**:
  1. Jangan binary-patch string `waydroid` di `system.img`/`vendor.img`.
  2. Jangan hapus `/system/lib` & `/vendor/lib` 32-bit secara buta (6 daemon bawaan ROM masih ELF32).
  3. Jangan timpa `archive/*.zip`.

---

## Tahap 9 — Uji Aman di RAM (`fastboot boot`)
1. Cek baterai (`capacity` > 30% dan `voltage_now` normal).
2. Boot `boot-minios.img` di RAM via `fastboot boot <image>.img` (tidak menimpa partisi).
3. Verifikasi berurutan:
   - Layar menyala & tampilan depan Mini OS muncul.
   - Sentuhan layar responsif.
   - USB RNDIS & SSH terhubung.
   - `/run/os-gpu.log` bersih (`0` baris `LAMBAT`).
   - DockDroid mencapai status `READY` dan bisa membuka/menutup aplikasi.

---

## Tahap 10 — Flash Permanen
- Jalankan `fastboot flash boot` **hanya setelah** Tahap 9 lolos penuh dan ada persetujuan eksplisit dari pemilik perangkat.
- Simpan selalu backup stock dari Tahap 2 agar HP bisa dikembalikan kapan saja.
