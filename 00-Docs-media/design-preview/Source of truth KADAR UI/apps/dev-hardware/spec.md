# Developer & Hardware — Daily-Driver Feature & UX Flow Spec (KADAR UI)

Spesifikasi lengkap **Settings -> Developer & Hardware Hub** untuk Mini OS Daily-Driver v1 berbasis bahasa desain KADAR. Narasi berbahasa Indonesia, label UI berbahasa Inggris.

---

## 1. Tujuan & Filosofi KADAR

**Developer & Hardware** mengelompokkan seluruh alat uji perangkat keras, GPU, sensor, jaringan, dan debug USB RNDIS di dalam **Settings** agar tidak mengotori daftar All Apps pengguna harian, namun tetap dapat diakses dalam dua ketukan saat pengembangan atau verifikasi perangkat.

- **Komponen KADAR utama:** **3D Benchmark** (`.big` FPS + sisir frametime `comb` + `track` progres + peringatan suhu), **Hardware Diagnostics** (badge status `Ready` / `Degraded` / `Absent` dengan kata + ikon), **Gyro Live** (3 `track` sumbu X/Y/Z + reticle + Hz), **Speed Test** (4 `track` `Ping`/`Jitter`/`Download`/`Upload`), dan **Debug & USB RNDIS** (`192.168.7.2`, cek `/run/os-gpu.log` `LAMBAT`, dump log ke `Files`).
- **Aturan keras:** **semua alat uji grafis wajib render lewat jalur GPU (`DrawList` / `compositor/scene.c`)**, bukan CPU, dan semua sensor wajib lewat 1 pintu `os_hal::sensor::*`.

---

## 2. Daftar Fitur Lengkap (Daily-Driver v1)

| Fitur | Status | Komponen & Gestur KADAR | Kebutuhan OS / HAL |
|---|---|---|---|
| **1. 3D Benchmark** | Upgrade Daily-Driver | Idle (spek GPU) -> Live (`.big` FPS, `comb` frametime, `track`, suhu) -> Result (Avg/1% Low/P95/Peak Temp) | `compositor` GPU path + thermal zone |
| **2. Hardware Diagnostics** | Upgrade Daily-Driver | Grid/daftar status `Ready` / `Degraded` / `Absent` (Display, Touch, GPU, Audio, Wi-Fi, BT, Sensors, Modem) + `Test all` | Probe `os-hal::*` per subsistem |
| **3. Gyro Live** | Upgrade Daily-Driver | 3 `track` X/Y/Z + reticle + sampling `Hz` + dek `Zero / Reset` | `os_hal::sensor::stream_accel_gyro()` |
| **4. Speed Test** | Upgrade Daily-Driver | `track` hidup Cloudflare edge: `Ping`, `Jitter`, `Download`, `Upload` + IP publik | Jaringan aktif (HTTP/TLS client Rust) |
| **5. Debug & USB RNDIS** | Upgrade Daily-Driver | Status Telnet/SSH RNDIS (`192.168.7.2`), jumlah baris `LAMBAT` di `/run/os-gpu.log`, tombol `Dump diagnostics to Files` | `/run/os-gpu.log`, status USB gadget RNDIS |

---

## 3. Peta Halaman, Sub-Halaman, Sheet & Dek

| Halaman | Chevron `<` | Isi Utama | Aksi Dek (Bawah) |
|---|---|---|---|
| **Developer & Hardware Hub** | Ya | Daftar 5 alat dengan status singkat | — |
| **3D Benchmark** | Ya | Spek GPU / Live FPS + comb + progress / Result summary | `Start benchmark` / `Abort` / `Run again` |
| **Hardware Diagnostics** | Ya | Grid/baris status tiap subsistem (kata + ikon) | `Test all` |
| **Gyro Live** | Ya | 3 `track` X/Y/Z + reticle + bacaan `Hz` | `Zero / Reset` |
| **Speed Test** | Ya | 4 `track` (`Ping`/`Jitter`/`Download`/`Upload`) + IP publik | `Start test` / `Retry` |
| **Debug & USB RNDIS** | Ya | Status RNDIS `192.168.7.2`, cek `LAMBAT` `/run/os-gpu.log` | `Dump diagnostics to Files` / `Refresh` |

---

## 4. Flow Antar-Halaman & Menu

### 4.1 3D Benchmark & Peringatan Thermal

```mermaid
flowchart TD
    B0["Settings -> Developer & Hardware -> 3D Benchmark"] --> B1["Idle: GPU Specs & Target 60 FPS"]
    B1 --> B2["Deck: Start benchmark"]
    B2 --> B3["Running: Live .big FPS + Frametime Comb + Progress Track"]
    B3 --> B4{"Thermal Warning / Abort / Done?"}
    B4 -- "Thermal High" --> B5["Warning Banner: Device warm (Continue / Abort)"]
    B5 -- "Abort" --> B1
    B5 -- "Continue" --> B3
    B4 -- "Done" --> B6["Result: Avg / 1% Low / P95 / Peak Temp"]
    B6 --> B7["Deck: Run again"]
    B7 --> B3
```

### 4.2 Hardware Diagnostics, Gyro Live & Speed Test

```mermaid
flowchart TD
    D0["Developer & Hardware Hub"] --> HD["Hardware Diagnostics"]
    HD --> HD1["Display / Touch / GPU / Audio / Wi-Fi / BT / Sensors / Modem"]
    HD1 --> HD2["Tap Subsystem -> Detail Sheet"]
    HD --> HD3["Deck: Test all -> Re-probe All & Update Badges"]

    D0 --> GY["Gyro Live"]
    GY --> GY1{"IMU Sensor Available?"}
    GY1 -- "No" --> GY2["stateView: Sensor not detected"]
    GY1 -- "Yes" --> GY3["Live 6-Axis Tracks + Reticle + Sampling Hz"]
    GY3 --> GY4["Deck: Zero / Reset Offset"]

    D0 --> SP["Speed Test"]
    SP --> SP1{"Online?"}
    SP1 -- "No" --> SP2["stateView: Connect to a network"]
    SP1 -- "Yes" --> SP3["Cloudflare Edge: Ping / Jitter / Download / Upload + Public IP"]
    SP3 --> SP4["Result Summary -> Retry"]
```

### 4.3 Debug & USB RNDIS

```mermaid
flowchart TD
    R0["Developer & Hardware Hub -> Debug & USB RNDIS"] --> R1["Read RNDIS Status (192.168.7.2) + Telnet/SSH"]
    R0 --> R2["Scan /run/os-gpu.log for 'LAMBAT' Lines"]
    R1 & R2 --> R3{"Any LAMBAT Found?"}
    R3 -- "0 lines" --> R4["Badge: GPU Frame Budget OK"]
    R3 -- "> 0 lines" --> R5["Show Count + Latest Timestamp"]
    R0 --> R6["Deck: Dump diagnostics to Files"]
    R6 --> R7["Save Report to /data/Downloads + inline header status: Saved"]
```

---

## 5. Matriks Keadaan Layar (State Matrix)

| Keadaan | Tampilan `stateView` / UI (Bahasa Inggris) | Aksi di Dek |
|---|---|---|
| **Normal** | Hasil uji/sensor nyata sesuai pembacaan hardware | `Start benchmark` / `Test all` / `Start test` |
| **Empty (log bersih)** | `0 slow frames` di `/run/os-gpu.log` | `Refresh` |
| **Loading** | Progress `track` berjalan (Benchmark / Speed Test / `Test all`) | `Abort` / `Cancel` |
| **Error** | `Test failed` dengan penjelasan singkat tanpa kode rumit | `Retry` |
| **Degraded / Hardware-Gap** | `Sensor not detected` (Gyro), `Absent` (Modem/BT), `USB cable disconnected` (RNDIS) | `Test all` |
| **Offline** | Speed Test menampilkan `Connect to a network` | `Open Wi-Fi` / `Retry` |

---

## 6. Keterkaitan Lintas-App (Cross-App Flows)

- **Entry Points:** `Settings -> Developer & Hardware` atau pencarian `SETS` di Settings (`benchmark`, `gyro`, `speed`, `rndis`, `diagnostics`).
- **Outgoing Links:** `Dump diagnostics to Files` membuka atau menyimpan berkas di `Files`.

---

## 7. Model Data & Kebutuhan Backend Rust

- **Batas 1 Pintu SoC:** `os-ui` wajib memanggil `os_hal::sensor::read_sensors()` / `os_hal::sensor::stream_accel_gyro()`, dilarang memanggil `sensor_qrtr` atau `soc::mtk::*` langsung.
- **2 GB RAM & 60 FPS GPU:** semua pembacaan `/run/os-gpu.log` dan probe diagnostik dijalankan di background thread; hasil disimpan di struct cache sebelum dikirim ke `DrawList`.
