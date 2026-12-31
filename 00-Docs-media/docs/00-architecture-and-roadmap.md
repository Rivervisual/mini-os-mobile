# Rencana Pengembangan OS Berbasis Rust untuk Xiaomi Redmi 3S (`land` / `Mi8937`)

Dokumen ini mencatat arsitektur, solusi teknis, dan roadmap bertahap untuk membangun sistem operasi berbasis **Rust** di **Xiaomi Redmi 3S** (Snapdragon 430 / MSM8937, `aarch64`), dengan target seluruh fungsi utama berjalan: **Telepon/Seluler**, **Kamera**, **Install & Jalankan `.apk` Android**, serta **Menjalankan `.exe` Windows**.

---

## 1. Prinsip Arsitektur (Hybrid Rust-First OS)

Alih-alih menulis driver hardware Qualcomm (Modem Hexagon DSP, ISP Kamera, PMIC) dari nol dengan `#![no_std]`, sistem ini menggunakan pendekatan **4 lapisan**:

1. **Lapisan Kernel (HAL)**: Linux Kernel `Mi8937` (basis 4.19 dari ekosistem LineageOS/Halium) sebagai penggerak hardware.
2. **Lapisan Core OS (`PID 1` Rust)**: Program `init` dan service manager yang ditulis 100% dalam **Rust** (`aarch64-unknown-linux-musl`).
3. **Lapisan UI & System Services (Rust)**: Wayland Compositor + Shell/Launcher + aplikasi sistem (Telepon, Kamera, Pengaturan) dalam **Rust**.
4. **Lapisan Subsistem Aplikasi**:
   - **Android (`.apk`)**: Container **DockDroid / Micro-AOSP** yang berbagi kernel yang sama.
   - **Windows (`.exe`)**: **Box64** (translasi x86_64 → ARM64) + **Wine** (translasi Windows API → Linux/Wayland).

```mermaid
flowchart TD
    HW["Hardware Redmi 3S (MSM8937 ARM64, Adreno 505, Modem, Camera)"] --> K["1. Linux Kernel Mi8937 (Binder, Ashmem, V4L2, QMI/SMD, DRM)"]
    K --> INIT["2. PID 1: Rust Init & Service Manager (ZRAM, Mount, Power)"]
    INIT --> CORE["3. Rust System Services & UI"]
    CORE --> TEL["Telepon & Data (QMI / ModemManager + PipeWire)"]
    CORE --> CAM["Kamera (libcamera / V4L2 / Halium Camera Bridge)"]
    CORE --> UI["Rust Wayland Compositor & Shell (Smithay / Slint)"]
    UI --> APP_RUST["Aplikasi Native Rust"]
    UI --> APP_APK["4a. Subsistem Android (.apk) -> DockDroid / Micro-AOSP"]
    UI --> APP_EXE["4b. Subsistem Windows (.exe) -> Box64 + Wine"]
```

---

## 2. Alur Booting & Testing Aman (`Zero-Brick`)

Setiap eksperimen diuji terlebih dahulu di RAM menggunakan `fastboot boot` (melalui `platform-tools`) tanpa menimpa partisi permanen, sehingga jika terjadi crash/hang cukup tahan tombol Power 10 detik untuk kembali normal.

```mermaid
flowchart TD
    PWR["Power On -> Qualcomm Bootloader (aboot unlocked)"] --> FB["fastboot boot test-os.img (Jalan di RAM)"]
    FB --> KRN["Load Linux Kernel Mi8937 + DTB"]
    KRN --> PID1["Jalankan /init (Binary Rust Static Musl)"]
    PID1 --> ZRAM["Aktifkan ZRAM (zstd) & Mount Partisi"]
    ZRAM --> SHELL["Jalankan Rust Wayland Compositor / Shell"]
```

---

## 3. Solusi Teknis Per Fitur

### A. Kernel & Hardware Enablement
Fitur kernel yang wajib aktif pada konfigurasi `Mi8937`:
- `CONFIG_ANDROID_BINDER_IPC` & `CONFIG_ASHMEM` → wajib untuk subsistem `.apk` Android.
- `CONFIG_NAMESPACES`, `CONFIG_CGROUPS`, `CONFIG_OVERLAY_FS` → wajib untuk container DockDroid.
- `CONFIG_ZRAM` (kompresi `zstd`) → wajib untuk memperluas kapasitas efektif RAM 2GB/3GB Redmi 3S.
- **GPU Adreno 505**: Menggunakan **Mesa Freedreno** (jika DRM/KMS aktif) atau **libhybris** (wrapper EGL/Vulkan vendor Android).

### B. Sistem Inti & UI (100% Rust)
- **Target Kompilasi**: `aarch64-unknown-linux-musl` (menghasilkan static binary tanpa ketergantungan glibc/bionic).
- **`PID 1` (`/init`)**: Bertanggung jawab atas mount `/proc`, `/sys`, `/dev`, aktivasi ZRAM, manajemen daya, serta *lifecycle* subsistem Android dan Windows.
- **Compositor & Launcher**: Berbasis **Wayland** (seperti `Smithay` atau UI framework `Slint`/`Iced` di atas DRM/KMS + `libinput` untuk touchscreen).

### C. Telepon & Seluler
- Modem Snapdragon 430 berkomunikasi via protokol **QMI** (`/dev/smd*` / QRTR).
- Layanan latar belakang menggunakan **ModemManager / oFono** (atau bridge QMI di Rust) yang terhubung ke **UI Dialer Rust** dan **PipeWire/ALSA** untuk routing audio panggilan (earpiece, speaker, mikrofon).

### D. Kamera
- Akses sensor kamera melalui **V4L2 / libcamera**, atau **Halium Camera Bridge (`libhybris`)** ke vendor `mm-camera` HAL Qualcomm agar autofokus, ISP, dan flash tetap berjalan optimal.

### E. Install & Jalankan `.apk` Android
- Menggunakan **`dockdroid`** (`DockDroid`): runner container Rust ringan (tanpa LXC/Python). Menjalankan `system.img` + `vendor.img` (read-only) lewat `clone` namespaces + `pivot_root`.
  - **Freezer**: kernel 4.19 tidak punya `cgroup.freeze` (v2, baru 5.2+), jadi dipakai cgroup v1 `freezer.state`; backend dipilih otomatis (`cgroup.rs`).
  - **Grafis**: HWC Android menjadi klien Wayland langsung ke compositor shell (dmabuf/ION, zero-copy). Runner hanya mengatur fokus (`wayland_bridge.rs`).
  - **Notifikasi**: FCM (microG) -> agent `NotificationListenerService` -> `notif.sock` -> D-Bus host (`notify.rs`).
  - Status: kerangka compile (`cargo check -p os-droid --target aarch64-unknown-linux-musl`); belum diuji dengan image Android nyata.
- Aplikasi `.apk` di-install lewat `pm install` via `dockdroid exec` dan jendelanya tampil langsung di Wayland Compositor Rust.

### F. Menjalankan `.exe` Windows
- Karena Redmi 3S berarsitektur **ARM64** sedangkan mayoritas `.exe` adalah **x86/x86_64**, digunakan dua penerjemah user-space:
  1. **Box64 / FEX-Emu**: Menerjemahkan instruksi CPU x86_64 ke ARM64.
  2. **Wine (ARM64 / WoW64) + WineD3D/DXVK**: Menerjemahkan Windows API & DirectX ke OpenGL ES / Vulkan.
- Handler file `.exe` di launcher Rust akan mengeksekusi `box64 wine <aplikasi>.exe` dalam prefix terisolasi.

---

## 4. Strategi Manajemen Memori (Khusus Redmi 3S 2GB/3GB RAM)

1. **On-Demand Subsystem**: Subsistem Android dan Wine tidak dijalankan bersamaan di background. *Subsystem Manager* di Rust akan otomatis melakukan `freeze` atau menghentikan container Android saat pengguna membuka `.exe`, dan sebaliknya.
2. **ZRAM Agresif**: Mengaktifkan ZRAM minimal 1.5GB–2GB dengan algoritma `zstd` saat `PID 1` Rust pertama kali berjalan.
3. **Penempatan Storage**: Image rootfs Android dan prefix Wine ditempatkan pada partisi `/data` (`userdata`), bukan `/system`.

---

## 5. Strategi Dual Boot (LineageOS Utama + Rust OS)

Agar **LineageOS tetap utuh sebagai OS harian** dan **Rust OS berjalan sebagai sistem kedua** di perangkat A-only (`land`):

```mermaid
flowchart TD
    PWR["HP Dinyalakan"] --> MODE{"Pilih Mode Boot"}
    MODE -->|"Power Biasa"| LOS["Partisi 'boot' -> LineageOS (OS Utama)"]
    MODE -->|"Vol Up + Power (Tanpa PC)"| REC["Partisi 'recovery' -> Rust OS"]
    MODE -->|"Dari PC (Tahap Dev)"| FB["fastboot boot rust-os.img (Jalan di RAM)"]
    REC --> MOUNT["Mount Rootfs Rust OS (MicroSD ext4 / file .img di /data)"]
    FB --> MOUNT
```

### Pemisahan Penyimpanan (Agar Data Tidak Bentrok)
1. **Partisi ke-2 MicroSD (`ext4`) (Direkomendasikan)**: Partisi 1 (`FAT32/exFAT`) untuk data umum, Partisi 2 (`ext4`) khusus rootfs OS Rust, DockDroid, dan Wine.
2. **Loop Image di `/data/rust-os/rootfs.img`**: Satu file `.img` (`ext4`) di storage internal yang di-mount oleh `PID 1` Rust via `switch_root`.

### Metode Booting
- **Tahap Dev (Pakai PC)**: Gunakan `fastboot boot rust-os.img` — berjalan di RAM tanpa mengubah partisi `boot` maupun `recovery`. Reboot biasa langsung kembali ke LineageOS.
- **Tahap Harian Tanpa PC (Slot `recovery`)**: Partisi `boot` tetap milik LineageOS, partisi `recovery` diisi `rust-os.img` (`Vol Up + Power` untuk masuk Rust OS; TWRP tetap bisa diakses kapan saja lewat `fastboot boot twrp-3.6.2_9-0-land.img`).
- **Alternatif Switcher Script**: Simpan `boot-lineage.img` dan `boot-rust.img`, lalu tukar isi partisi `boot` via script sebelum reboot.

---

## 6. Keamanan & Pemulihan (Anti-Brick)

```mermaid
flowchart TD
    M["Gagal Boot / Crash"] --> L1{"Fastboot (Vol Down + Power) Masih Hidup?"}
    L1 -->|"Ya (Soft-Brick)"| S1["Flash ulang boot-lineage.img / boot TWRP via Fastboot"]
    L1 -->|"Tidak (Hard-Brick)"| S2["Qualcomm EDL Mode (QDLoader 9008)"]
    S2 --> S3["Flash ulang firmware via MiFlash / QFIL / edl"]
```

- **Tahap Dev (`fastboot boot`)**: Risiko brick **0%** (hanya di RAM; tahan Power 10–15 detik untuk kembali ke LineageOS).
- **Aturan Wajib Sebelum Eksperimen**:
  1. Backup partisi `Boot`, `Recovery`, dan `EFS/Modem` via TWRP ke PC/SD Card.
  2. Simpan `boot.img` asli LineageOS di PC sebagai cadangan instan.
  3. **Dilarang menyentuh** partisi kritis Qualcomm (`aboot`, `sbl1`, `tz`, `rpm`, `persist`).

---

## 7. VM Playground (QEMU ARM64 Sebelum Masuk ke HP)

Sebelum diuji ke perangkat fisik, 90% pengembangan (`PID 1` Rust, ZRAM, UI Wayland, DockDroid `.apk`, dan Box64+Wine `.exe`) dijalankan di **QEMU ARM64** dengan spesifikasi yang meniru Redmi 3S:

```mermaid
flowchart TD
    CODE["1 Kode Sumber Rust OS (HAL Abstraction)"] --> TARGET{"Target Eksekusi"}
    TARGET -->|"Playground (Windows)"| VM["QEMU (-M virt -cpu cortex-a53 -smp 8 -m 2G/3G, 720x1280)"]
    TARGET -->|"HP Fisik (fastboot boot)"| HP["Redmi 3S (Kernel Mi8937)"]
    VM --> MOCK["Mock Telepon & Kamera"]
    HP --> REAL["Hardware Asli (QMI Modem & V4L2/Halium Kamera)"]
```

- **Parameter Emulasi**: `-M virt`, `-cpu cortex-a53 -smp 8`, `-m 2G` (atau `3G`), `-device virtio-gpu-pci,xres=720,yres=1280`, `-device virtio-tablet-pci` (simulasi layar sentuh).
- **HAL Trait di Rust**: Memisahkan antarmuka hardware sehingga binary yang sama memakai *simulator* di QEMU dan memakai *driver asli* di `Mi8937`.

---

## 8. Roadmap Bertahap

| Fase | Fokus | Target Hasil |
| :--- | :--- | :--- |
| **Fase 1** | **Base Boot** | Ekstrak/siapkan kernel `Mi8937`, buat `initramfs` minimal dengan `PID 1` Rust, dan berhasil boot via `fastboot boot` (output log/layar menyala). |
| **Fase 2** | **Core Hardware & UI** | Aktifkan touchscreen, Wayland Compositor/UI Rust sederhana, Modem/Telepon, dan Kamera. |
| **Fase 3** | **Android Subsystem** | Integrasikan DockDroid Micro-AOSP untuk install dan menjalankan `.apk`. |
| **Fase 4** | **Windows Subsystem** | Integrasikan Box64 + Wine untuk menjalankan aplikasi `.exe`. |
