# Compass — Daily-Driver Feature & UX Flow Spec (KADAR UI)

> Target: Mini OS native Rust (`os-ui`, `os-hal`), resolusi acuan 720×1280 (skala `lebar / 720`), 60 FPS GPU (`DrawList`). Bahasa prosa: Indonesia; label UI: Inggris sesuai keputusan KADAR 2026-12-24.

## 1. Tujuan & Filosofi KADAR

**Komponen utama KADAR:** pita arah mendatar (`heading tape`) penuh lebar dengan **penanda tengah tegas**, `numeral` derajat raksasa (`248°`), arah mata angin (`WSW`), serta **waterpas gelembung 2-sumbu (`bubble level`)**.

**Aturan KADAR yang dijaga:**
- Data jujur: jika perangkat **tidak memiliki magnetometer** atau driver sensor belum siap, tampilkan `stateView` degraded secara jujur (jangan menampilkan angka `0°` palsu).
- Sesuai aturan 12 `AGENTS.md`: `os-ui` wajib membaca sensor melalui trait `os_hal::sensor::*` (dilarang memanggil `soc::qcom::*` atau `soc::mtk::*` langsung).
- Sentuhan langsung: ketuk layar untuk **mengunci target bearing** dan melihat simpangan (deviation kadar).

**Perbandingan MVP vs Daily-Driver v1:**
- **MVP (`kadar.html`):** pita arah dan waterpas dasar.
- **Daily-Driver v1:** **continuous heading tape + large degree numeral + cardinal direction**, **2-axis bubble level (flat & upright modes)**, **Tap to Lock Target Bearing (deviation kadar)**, **True North vs Magnetic North toggle** (deklinasi GPS jika tersedia), **GPS coordinates & Altitude readout strip**, **Figure-8 calibration guidance sheet** saat akurasi sensor rendah, dan **No-magnetometer `stateView` degraded state**.

---

## 2. Daftar Fitur Lengkap (Daily-Driver v1)

| Fitur | Status | Komponen & Gestur KADAR | Kebutuhan OS / HAL |
|---|---|---|---|
| Heading tape + degree numeral + cardinal | Core KADAR | Pita arah penuh lebar + `numeral` 208 px (`248° WSW`) | `os_hal::sensor` (magnetometer + accel) |
| 2-axis bubble level (flat & upright) | Core KADAR | Mode datar (X/Y) & tegak (pitch/roll) di area tengah | `os_hal::sensor::stream_accel_gyro()` |
| Tap to Lock Target Bearing | Upgrade Daily-Driver | Ketuk pita/angka -> simpan target & tampilkan bar simpangan (`+14° right`) | Kalkulasi sudut terpendek (-180..+180) |
| True North vs Magnetic North toggle | Upgrade Daily-Driver | Saklar di sheet/dek; memakai deklinasi GPS bila tersedia | GPS / model deklinasi geomagnetik |
| GPS coordinates & Altitude readout strip | Upgrade Daily-Driver | Baris keterangan redup (`-6.2088, 106.8456 · 12 m`) | GPS `os-hal` (opsional; tampil `—` jika off) |
| Figure-8 calibration guidance sheet | AOSP Parity | Muncul otomatis saat diminta atau lewat ikon akurasi rendah | Flag akurasi dari sensor HAL |
| No-magnetometer `stateView` | Core KADAR | Keadaan jujur bila hardware tidak ada / belum siap | Deteksi kemampuan sensor di `os-hal` |
| Live Tile 1×1, 2×1, 2×2, 4×2 | Core KADAR | Tile menampilkan derajat + arah mata angin (hanya saat sensor aktif) | Update hemat daya |

---

## 3. Peta Halaman, Sub-Halaman, Sheet & Dek

| Layar / Sheet | Tipe | Chevron `<` | Isi Utama | Dek (y 1108–1220) |
|---|---|---|---|---|
| **Compass Home** | Halaman utama | Tidak (hanya jika dari app lain) | Pita arah kontinu, `numeral` derajat + mata angin, strip deviasi target (bila terkunci), area `2-axis bubble level` (switch `Flat`/`Upright`), strip koordinat GPS & altitude | Kiri: `Level` (Flat/Upright) · Tengah: `Lock bearing` / `Unlock` · Kanan: `Options` (True/Mag, Calibrate) |
| **Options Sheet** | Sheet bawah (radius 40) | Tidak | Saklar `True North` (`On`/`Off`, catatan butuh GPS), status akurasi sensor, tombol `Calibrate compass` | `Close` |
| **Calibration Sheet** | Sheet bawah | Tidak | Panduan visual angka 8 (`Figure-8`), status akurasi (`Low` -> `Medium` -> `High`) | `Done` |

---

## 4. Flow Antar-Halaman & Menu

### 4.1 Alur Utama Kompas, Lock Target & Waterpas

```mermaid
flowchart TD
    A["Compass Home"] --> B{"Magnetometer available?"}
    B -- "No" --> C["Degraded stateView (No compass sensor)"]
    B -- "Yes" --> D["Read sensor stream via os_hal::sensor"]
    D --> E["Update heading tape, degree numeral & cardinal"]

    E --> F["Tap heading or Lock bearing"]
    F --> F1["Save target bearing & show deviation kadar"]
    F1 --> E

    E --> G["Tap Level mode (Flat / Upright)"]
    G --> G1["Switch 2-axis bubble level orientation"]
    G1 --> E
```

### 4.2 Flow True North, GPS & Kalibrasi Figure-8

```mermaid
flowchart TD
    A["Compass Home"] --> B["Tap Options in deck"]
    B --> C["Options Sheet"]
    C --> C1["Toggle True North / Magnetic North"]
    C1 --> D{"GPS fix available?"}
    D -- "Yes" --> E["Apply magnetic declination + show coords/alt"]
    D -- "No" --> F["Fallback to Magnetic North + honest note"]
    E --> A
    F --> A

    A --> G{"Sensor accuracy low?"}
    G -- "Yes" --> H["Show Calibration badge -> Figure-8 Sheet"]
    H --> I["User moves phone in figure-8"]
    I --> J{"Accuracy improved?"}
    J -- "Yes" --> A
    J -- "No" --> H
```

---

## 5. Matriks Keadaan Layar (State Matrix)

| Keadaan | Visual KADAR | Teks UI (English) | Aksi di Dek |
|---|---|---|---|
| **Normal** | Pita arah + `numeral` `248° WSW` + waterpas 2-sumbu + strip GPS | `248°` / `WSW · Magnetic North` | `Level` · `Lock bearing` · `Options` |
| **Empty / Waiting GPS** | Strip koordinat menampilkan tanda `—` tanpa angka palsu | `Location unavailable · —` | Normal |
| **Loading** | Menunggu pembacaan sensor pertama | `Starting compass...` | Terkunci sementara |
| **Error** | `stateView` ikon peringatan 192 px | `Compass sensor error` / `Restart the app or calibrate.` | `Try again` |
| **Degraded (Tanpa Magnetometer)** | `stateView` ikon kompas 192 px jujur | `No compass sensor` / `This device does not support magnetic heading.` | `Level only` (jika accel ada) |
| **Offline** | Kompas tetap jalan penuh tanpa internet; GPS butuh sinyal langit | `Magnetic North` | Normal |

---

## 6. Keterkaitan Lintas-App (Cross-App Flows)

**Titik masuk:**
- **Live Tile Start:** `1×1` (derajat), `2×1` (`248° WSW`), `2×2`/`4×2` (mini pita arah + arah mata angin).
- **Cari semua:** `Compass` atau `Level`.

**Tautan keluar:**
- Ke **Settings -> Location** jika pengguna ingin menyalakan GPS untuk True North / koordinat.

---

## 7. Model Data & Kebutuhan Backend Rust

- **Penyimpanan:** preferensi sederhana JSON (`true_north: bool`, `locked_bearing: Option<f32>`).
- **Trait OS / HAL (`AGENTS.md` aturan 12):**
  - Wajib lewat `os_hal::sensor::read_sensors()` / `os_hal::sensor::stream_accel_gyro()`.
  - `os-ui` dilarang memanggil `sensor_qrtr` atau `soc::mtk::*` langsung.
- **Catatan RAM 2 GB & 60 FPS GPU:**
  - Pembacaan sensor dijalankan di background thread dengan smoothing low-pass filter ringan; `gambar()` hanya membaca snapshot terakhir (tanpa I/O `/sys` atau `/proc` di dalam render).
  - Sensor polling otomatis dihentikan saat layar mati atau app ditutup agar baterai hemat.
