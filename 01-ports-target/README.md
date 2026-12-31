# Panduan Porting HP Baru (`01-ports-target`)

Dokumen ini menjelaskan **apa yang harus diubah dan ditambah** saat mem-porting Mini OS + DockDroid ke HP baru.

---

## Jawaban singkat: cukup ubah `01-ports-target/` saja?

- **Target arsitekturnya: YA.**
  - Mini OS (`04-mini-os/crates/`) → **sama untuk semua HP**
  - DockDroid engine + ROM Android generik (`02-dockdroid/`) → **sama per arsitektur CPU** (1 set `arm64` dipakai semua HP ARM64)
  - Khusus HP baru → cukup tambah/ubah folder di **`01-ports-target/`**
- **Kondisi jujur saat ini (belum 100% plug-and-play):**
  1. `01-ports-target/` **belum tersambung otomatis** ke skrip build.
  2. Tampilan layar mendukung **Qualcomm MDP5** (`04-mini-os/compositor/display_mdp.c`) dan **`fbdev` generik** (`04-mini-os/compositor/display_hwc.c`, `DISPLAY_BACKEND=hwc`, aktif di `begonia` Mali-G76 MC4 `2.25–2.35 ms/frame`). Zero-copy HWC2 atomic commit belum tersambung.
  3. Akses hardware Mini OS disatukan melalui **1 pintu `os-hal::Board::global()` (34 pintu standar)**, kontrak `WifiPort`/`ModemPort`/`CameraPort` (`04-mini-os/crates/os-hal/src/ports.rs`), dan pemisahan backend per vendor SoC di **`04-mini-os/crates/os-hal/src/soc/`** (`qcom/`, `mtk/`, `exynos/`, `unisoc/`, `kirin/`, `tensor/`).
  4. Backend protokol nyata `ModemPort` (GSM/2G/3G/4G/5G via QMI/CCCI/MBIM) dan stream/capture `CameraPort` (ISP/HAL3) belum diimplementasikan — saat ini masih sebatas kontrak + deteksi node.
  5. Porting ke HP kedua (`devices/xiaomi-begonia/`, MediaTek `mt6785`) **sudah hidup di hardware fisik** (Mini OS + Mali-G76 GPU + Wi-Fi + NAT + Audio TFA98XX + Sensor Gyro Live + DockDroid `ready=true`).
  6. Guardrail anti-bocor batas 1 pintu: jalankan `powershell -ExecutionPolicy Bypass -File "01-ports-target\tools\check_hal_boundaries.ps1"`.

```mermaid
flowchart TD
    DEV["Developer ingin port HP baru"] --> Q1{"Chipset (SoC) sudah ada di platforms/?"}
    Q1 -->|"Belum"| P["Tambah platforms/<soc>/kernel/ (SUMBER.txt, config, build.sh, patches/)"]
    Q1 -->|"Sudah"| D
    P --> D["Tambah devices/<merek-codename>/ (device.toml, boot-meta.json, README.md)"]
    D --> O{"Perlu blob GPU / codec khusus?"}
    O -->|"Ya"| OV["Taruh di devices/<hp>/vendor-blobs/gpu-overlay/ (+ codec-overlay/)"]
    O -->|"Tidak (Treble vendor asli HP)"| B
    OV --> B["Build boot image + pasang DockDroid ke rootfs"]
    B --> T["Coba di RAM dulu: fastboot boot <image>"]
    T --> OK{"Layar, sentuh, GPU, Wi-Fi, DockDroid OK?"}
    OK -->|"Belum"| FIX["Perbaiki config / overlay / kernel di 01-ports-target/"]
    FIX --> B
    OK -->|"Lulus"| FL["Flash hanya setelah cek baterai & backup boot asli"]
```

---

## Pembagian tanggung jawab 3 folder utama

| Folder | Isinya | Diubah saat port HP baru? |
|---|---|---|
| `04-mini-os/` | Mini OS (`os-init`, `os-ui`, `os-hal`, `compositor`) | **Tidak** *(kecuali menambah backend umum seperti `display_hwc.c`)* |
| `02-dockdroid/` | Engine Rust + ROM Android generik (`android-runtime/arm64/` & `x86_64/`) | **Tidak** *(cukup 1 set `arm64` untuk semua HP ARM64)* |
| `01-ports-target/` | Definisi chipset (`platforms/`) & profil HP (`devices/`) | **Ya — semua hal khas HP ditaruh di sini** |

---

## Beda `platforms/` vs `devices/`

```text
01-ports-target/
├── README.md                  ← panduan ini
├── platforms/                 ← 1 folder per CHIPSET / SoC (bisa dipakai banyak HP)
│   ├── qcom-msm8937/          ← contoh aktif (Redmi 3S, Redmi 4X, dll. se-chipset)
│   │   └── kernel/
│   │       ├── SUMBER.txt     ← repo, commit SHA, dan folder patch
│   │       ├── config         ← kernel .config (binder, namespaces, freezer, dll.)
│   │       ├── build.sh       ← skrip build kernel
│   │       ├── patches/       ← patch kernel & techpack
│   │       └── dtb.bin        ← device tree hasil build
│   └── mtk-mt6785/            ← platform aktif MediaTek Helio G90T (begonia-q-oss 4.14.141)
└── devices/                   ← 1 folder per MODEL HP
    └── xiaomi-begonia/        ← perangkat aktif Redmi Note 8 Pro (Mini OS + Mali-G76 + DockDroid)
        ├── device.toml        ← konfigurasi hardware HP
        ├── boot-meta.json     ← metadata boot image HP
        └── README.md          ← catatan status & info HP
```

- **Kalau 2 HP memakai chipset sama** (mis. Redmi 3S `land` & Redmi 4X `santoni` sama-sama `qcom-msm8937`): **jangan duplikasi `platforms/`**, cukup tambah 1 folder baru di `devices/`.
- **Kalau chipset berbeda** (mis. MediaTek `mtk-mt6785`): tambah folder di `platforms/` **dan** di `devices/`.

---

## Langkah demi langkah menambah HP baru

### 1. Syarat minimum HP target
- Bootloader bisa dibuka (`unlocked`).
- Arsitektur **64-bit (`arm64`)**.
- Disarankan Android 9+ (Treble) bila ingin meminjam driver `vendor` bawaan HP.
- Kernel memiliki fitur wajib container DockDroid:
  - `CONFIG_NAMESPACES`, `CONFIG_PID_NS`, `CONFIG_IPC_NS`, `CONFIG_UTS_NS`, `CONFIG_NET_NS`, `CONFIG_SYSVIPC`
  - `CONFIG_CGROUPS`, `CONFIG_CGROUP_FREEZER` *(atau `cgroup.freeze` di kernel 5.2+)*
  - `CONFIG_OVERLAY_FS`, `CONFIG_ANDROID_BINDERFS` (atau binder), `CONFIG_ZRAM`
  - `CONFIG_USB_CONFIGFS_RNDIS` (sangat disarankan untuk debug tanpa tombol Power)

### 2. Siapkan folder platform (`platforms/<vendor>-<soc>/`)
*Lewati langkah ini jika chipset sudah ada.*
1. **Salin template resmi** `platforms/_template/` menjadi `platforms/<vendor>-<soc>/` (lihat `platforms/_template/README.md`).
2. Isi `kernel/SUMBER.txt` (1 baris per repo: `folder | url-repo | commit-sha | folder-patch` — lihat contoh aktif di `platforms/qcom-msm8937/kernel/SUMBER.txt`).
3. Simpan `kernel/config`, `kernel/build.sh`, dan `kernel/patches/`.
4. Pastikan hasil build kernel (`Image`/`Image.gz-dtb` & `dtb.bin`) boot di HP tersebut.

### 3. Siapkan folder perangkat (`devices/<merek>-<codename>/`)
1. **Salin template resmi** `devices/_template/` menjadi `devices/<merek>-<codename>/` (lihat `devices/_template/README.md` untuk aturan subfolder `vendor-blobs/`, `scripts/`, `images/`, `archive/`).
   - Skrip umum untuk semua HP ada di `tools/` (`bootimg_tool.py`, `convert_erofs_wsl.sh`, `install_dockdroid_images.sh`, dll.) — **jangan diduplikasi** ke folder HP.
2. Isi **`device.toml`** sesuai hardware asli HP (jangan ditebak — baca dari `/proc/device-tree/`, `/sys/`, atau `adb`):
   - **Pengenal:** `name`, `compatible` *(wajib cocok dengan `/proc/device-tree/compatible`; bila kosong, OS menganggap QEMU)*, `usb_serial`.
   - **Layar & GPU:** `ui_width`, `egl` (mis. `adreno`, `mali`), `gpu_nodes` *(node pertama = node GPU utama)*, `gpu_props`, `ui_pipe`, `app_pipe`, `gpu_sysfs`, `gpu_governors`.
   - **Memori & CPU:** `android_ram_mb` (`"<lunak> <keras>"`), `zram_mb`, `app_cores` *(mis. `"4-7"` untuk core kencang)*.
   - **Penyimpanan & node:** `userdata`, `sdcard`, `storage`, `firmware`, `sys_nodes`.
3. Isi **`boot-meta.json`** dari boot image asli HP (ukuran halaman, offset, cmdline, header version).
4. **Catat di `README.md`** milik HP itu: status port, chipset, link platform, tombol kombinasi fastboot, dan kendala yang diketahui.

### 4. Sambungkan hardware HP ke DockDroid
DockDroid **tidak mengubah** `system.img` / `vendor.img` generik. Agar HP baru bisa memakai akselerasi GPU & codec di dalam Android container:
- Taruh blob hardware (hanya yang dibutuhkan, jangan campur blob HP lain) di:
  - `devices/<hp>/vendor-blobs/gpu-overlay/` *(64-bit `lib64/egl/...`, `lib64/hw/gralloc.*.so`, firmware bila perlu)*
  - `devices/<hp>/vendor-blobs/codec-overlay/` *(opsional — decoder video HW + firmware-nya)*
- Saat pemasangan ke HP (`rootfs`), overlay tersebut disalin ke `/var/lib/dockdroid/overlays/`.
- `dockdroid` otomatis menempelkan overlay itu **read-only** di atas `/vendor` memakai `overlayfs` dan meneruskan `gpu_nodes` & `gpu_props` dari `/etc/device.toml`.

### 5. Build, uji di RAM dulu, baru flash
1. Pastikan binary DockDroid terbaru sudah dibangun:
   - `02-dockdroid/target/aarch64-unknown-linux-musl/release/dockdroid`
2. Pastikan image Android generik tersedia di:
   - `02-dockdroid/android-runtime/arm64/` (`images/system.img`, `images/vendor.img`, `stubs/`, `dockdroid.prop`, `init.zygote64_only.rc`)
3. Rakit boot image & rootfs perangkat *(lihat juga `00-Docs-media/docs/porting.md` dan `06-banyak-hp.md`)*.
4. **Selalu uji di RAM dulu:**
   - Cek baterai HP & **cadangkan `boot.img` asli**.
   - Jalankan `fastboot boot <image-uji>.img`.
   - **Jangan `fastboot flash boot`** sebelum semua item checklist di bawah lulus.

---

## Checklist lulus porting HP baru
- [ ] Kernel boot dan `/proc/device-tree/compatible` cocok dengan `device.toml`
- [ ] Layar menyala tanpa tearing/flicker & ukuran pas (`ui_width`)
- [ ] Touchscreen akurat & responsif
- [ ] USB RNDIS debug bridge tersambung (bila dipakai)
- [ ] GPU hardware aktif (cek `ro.hardware.egl` & node GPU di `/dev/`)
- [ ] Wi-Fi & audio berfungsi
- [ ] DockDroid mencapai `READY` (`sys.boot_completed=1`, `zygote64` saja jika mode 64-bit only)
- [ ] Aplikasi uji (mis. Brave) bisa dibuka, dipakai, dan ditutup mulus
- [ ] Sudah dicek di RAM (`fastboot boot`) sebelum `fastboot flash boot`

---

## Aturan penting & keamanan
- **Jangan simpan** nomor seri HP pribadi, IMEI, PIN, atau kredensial di repo.
- **Jangan commit** file besar (`*.img`, `*.simg`, `*.zip`, `vendor-blobs/`).
- **Jangan menebak** nilai `device.toml` atau `boot-meta.json` — kalau belum terbaca dari HP, tulis `TODO` / "tidak diketahui".
- Selalu baca juga referensi arsitektur di:
  - `00-Docs-media/docs/porting.md`
  - `00-Docs-media/docs/06-banyak-hp.md`
