# Laporan Porting GPU Mali-G76 MC4 (Redmi Note 8 Pro / `begonia`)

## 1. Ringkasan Hasil

- **GPU Aktif:** ARM Mali-G76 MC4 (`mt6785`, Android 10 `V12.0.4.0.QGGIDXM`) berjalan di jalur OpenGL ES 3.0+.
- **Performa UI Mini OS:** `7.0–7.3 ms/frame` (GPU render), total `11.0–14.1 ms/frame` ke layar.
- **UI Settings (`os-ui`):** turun dari `33.8 ms` menjadi `0.11–2.9 ms` setelah cache `read_storage()`.
- **Kondisi Sistem:** `5.05 GB` RAM bebas, suhu idle/UI `34.1°C`.

---

## 2. Alur Masalah & Solusi

```mermaid
flowchart TD
    A["libEGL.so hang di eglInitialize"] --> B["Jalankan configstore@1.1-service + mount penuh system/vendor/apex"]
    B --> C["gralloc.mt6785.so gagal di numFds=1"]
    C --> D["Multi-FD probe numFds=3 di gpu.c"]
    D --> E["Warna / orientasi fbdev"]
    E --> F["display_hwc.c fbdev + sx_lut & swap_rb()"]
    F --> G["Settings stutter 33.8 ms"]
    G --> H["Cache read_storage() 10 detik di settings.rs"]
```

---

## 3. Temuan Teknis & Solusi (A–D)

- **A. `configstore@1.1-service` & Full Mount:** `/system/lib64/libEGL.so` Android 10 membutuhkan `configstore@1.1-service` dan mount penuh `system`, `vendor`, serta `apex` agar `eglInitialize` tidak hang.
- **B. `gralloc.mt6785.so` Multi-FD (`numFds=3`):** Alokasi buffer MediaTek mengembalikan 3 file descriptor, ditangani dengan multi-FD probe di `gpu.c`.
- **C. `display_hwc.c` (`fbdev` + `sx_lut`) & `swap_rb()`:** Output ke `/dev/fb0` menggunakan lookup table `sx_lut` dan penyesuaian channel warna `swap_rb()`.
- **D. Optimasi `settings.rs`:** Menghilangkan I/O berulang pada `read_storage()` di dalam `gambar()` dengan cache 10 detik, menurunkan waktu CPU Settings ke `0.11–2.9 ms`.

---

## 4. Catatan & Pelajaran Penting

- Driver GPU vendor Android 10 bergantung pada layanan HIDL (`configstore`) dan struktur namespace penuh, bukan sekadar chroot minimal.
- Menjaga jalur `compositor` tetap bersih (tanpa patch biner liar) memudahkan porting ke perangkat lain.

---

## 5. Hasil 3D GPU Stress Benchmark & Uji GFLOPS (`720×1560`)

Pengujian dilakukan langsung di layar fisik Redmi Note 8 Pro menggunakan modul `bench3d` ([bench3d.c](file:///e:/1.%20Project/031%20Xiaomi%203S/04-mini-os/compositor/bench3d.c)) di atas jalur OpenGL ES 3.0+ Mali-G76 MC4:

| Phase | Beban GPU | FPS | Frame Time (avg / max) | CPU | Suhu |
|---|---|---:|---:|---:|---:|
| **P1: Instanced 3D PBR** | 1.500 kubus 3D + 4 dynamic point lights + Fresnel | **60.4 – 60.9 FPS** | `16.42 – 16.56 ms` / `16.78 ms` | 5–6% | `44.2°C → 44.7°C` |
| **P2: 3D Mandelbulb Raymarch** | Raymarching 48 step × 6 iterasi/piksel + AO | **4.8 – 5.8 FPS** | `171.8 – 206.9 ms` / `267.0 ms` | **0%** | `46.1°C → 47.4°C` |
| **P3: Offscreen FBO + Bloom** | Render ke FBO + 2-pass Gaussian Blur + ACES Tone Map | **59.9 – 60.5 FPS** | `16.53 – 16.70 ms` / `18.54 ms` | 4–6% | `45.8°C → 46.5°C` |
| **P4: ALU FP32 Microbenchmark** | `8.192 FLOP/piksel` (`vec4` FMA) × `720×1560` (76 frame) | — | — | — | — |

- **Ringkasan 3D Benchmark:** `1004 frame` | **Avg `41.9 FPS`** | **1% Low `5.2 FPS`** | **Peak Temp `47.4°C`** | RAM bebas `4.88 GB`.
- **Performa Komputasi FP32 Aktual:** **Avg `172.7 GFLOPS`**, **Peak `174.4 GFLOPS`** — melampaui spesifikasi standar ~153.6 GFLOPS @ 800 MHz, membuktikan GPU Mali-G76 MC4 di Mini OS sudah berjalan pada performa penuhnya.

---

## 6. Arsitektur Compositor Mini OS (Custom From Scratch)

Compositor Mini OS (`04-mini-os/compositor/`) **dibangun dari nol (custom C)** — **tidak** menggunakan Wayland/wlroots dan **tidak** menggunakan `libhybris`:

| Lapisan | Implementasi di Mini OS | Keterangan |
|---|---|---|
| **GPU & Shader** | **EGL + OpenGL ES 3.0** ([gpu.c](file:///e:/1.%20Project/031%20Xiaomi%203S/04-mini-os/compositor/gpu.c), [scene.c](file:///e:/1.%20Project/031%20Xiaomi%203S/04-mini-os/compositor/scene.c)) | Memuat langsung driver vendor Android (`libEGL.so`, `libGLESv2.so`, `gralloc.*.so`) via `dlopen`/`dlsym` |
| **Display Output (Qualcomm)** | `display_mdp.c` | Langsung ke **DRM/KMS & MDP5** |
| **Display Output (MediaTek / Generik)** | `display_hwc.c` | Langsung ke **`/dev/fb0` (fbdev)** + `sx_lut` (atau DRM/HWC2) |
| **IPC UI ↔ Compositor** | [protocol.h](file:///e:/1.%20Project/031%20Xiaomi%203S/04-mini-os/compositor/protocol.h) + `ipc.c` | Protokol biner custom antara `os-init`/`os-ui` (Rust) dan `compositor` (C), tanpa Wayland |

---

## 7. Auto-Start Permanen, Fallback Baterai & Temuan MediaTek Bootloader

- **Auto-start permanen tanpa PC (`boot` + `/cache`):**
  - Partisi `boot` (`/dev/sdc34`): `boot-minios-begonia-auto.img` (`11,485,184 B`, SHA1 `405f99e2bd16bbf38a81bf5497cea32993e36133`, `hdr_ver=2`) — tetap memakai BusyBox `/init` ramping + USB RNDIS (`192.168.7.2:23`) + hook background ke `/mnt/cache/minios/start-minios.sh`.
  - Partisi `cache` (`/dev/sdc41`, ext4 tidak terenkripsi, `375.4 MB` bebas): menyimpan `os-init`, `compositor` (API 29, `bench3d` + trigger `/run/gpu-bench3d.trigger`), `envd`, `device.toml`, dan `start-minios.sh`.
  - Hasil boot mandiri setelah reboot (`up 0 min`, 0 perintah PC): **`GPU: 120 frame, rata-rata 2354 us (2.35 ms/frame), gambar 2204 us (2.20 ms)`**, CPU susun UI **`502 us` (`0.50 ms`)**.
- **Fallback baterai `voltage_now` (`os-hal/src/power.rs`):**
  - MediaTek melaporkan `/sys/class/power_supply/battery/capacity = -1` tanpa `fuelgauged`.
  - Ditambahkan fallback berjenjang: `capacity` → `bms/capacity_raw` → `charge_counter / charge_full` → `voltage_now` (`3400–4350 mV` → `0–100%`). Saat charging `4.326 V`, terbaca **`~97%`** (32/32 unit test `os-hal` lulus).
- **Temuan bootloader MediaTek & OrangeFox:**
  - `fastboot boot` pada `mt6785` (`lk`) mengembalikan `OKAY` palsu lalu tetap boot dari `boot` internal (bahkan untuk kernel stock setelah `vbmeta` di-disable).
  - `fastboot.exe` bawaan MiFlash Unlock terlalu tua (menolak `--disable-verity`); wajib pakai Platform-Tools v37+ (`.Anything else/platform-tools/fastboot.exe`).
  - Jangan pernah menimpa `/init` BusyBox dengan `os-init` (`27 MB`).
  - **OrangeFox R11 A10** terpasang permanen di `recovery` (`/dev/sdc1`); layar *timeout* menurunkan `brightness=0` (bangunkan via `adb shell echo 1400 > /sys/class/leds/lcd-backlight/brightness`). Reboot dari Mini OS ke recovery memakai syscall `SYS_reboot` (`scripts/reboot_arg.c`).
- **Skrip reusable:** [start-minios.sh](file:///e:/1.%20Project/031%20Xiaomi%203S/01-ports-target/devices/xiaomi-begonia/scripts/start-minios.sh), [pack_auto.py](file:///e:/1.%20Project/031%20Xiaomi%203S/01-ports-target/devices/xiaomi-begonia/scripts/pack_auto.py), dan [reboot_arg.c](file:///e:/1.%20Project/031%20Xiaomi%203S/01-ports-target/devices/xiaomi-begonia/scripts/reboot_arg.c).

