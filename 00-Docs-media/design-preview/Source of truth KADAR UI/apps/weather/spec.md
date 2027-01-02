# Weather — Daily-Driver Feature & UX Flow Spec (KADAR UI)

> Target: Mini OS native Rust (`os-ui`, `os-hal`), resolusi acuan 720×1280 (skala `lebar / 720`), 60 FPS GPU (`DrawList`). Bahasa prosa: Indonesia; label UI: Inggris sesuai keputusan KADAR 2026-12-24.

## 1. Tujuan & Filosofi KADAR

**Komponen utama KADAR:** `curve` (lengkung suhu halus 24 jam) dipadukan dengan `comb` (batang peluang hujan per jam) dan `numeral` raksasa untuk suhu saat ini.

**Aturan KADAR yang dijaga:**
- Data jujur: saat jaringan mati atau belum ada cache, tampilkan `stateView` jujur. Jika ada cache lama, **wajib sebut umurnya** (`from 3 hours ago`).
- Tarik nilainya langsung: geser jari sepanjang lengkung suhu 24 jam untuk melihat jam, suhu, dan peluang hujan per jam secara presisi.
- Tidak ada angka contoh di OS; jika lokasi GPS belum tersedia, izinkan memilih kota manual.

**Perbandingan MVP vs Daily-Driver v1:**
- **MVP (`kadar.html`):** geser sepanjang hari, pilih/tambah kota, muat ulang.
- **Daily-Driver v1:** **24-hour temperature curve drag + rain probability bars**, **Daily details section** (Feels like, Humidity, Wind speed/dir, UV index, Pressure, Sunrise/Sunset), **7-to-10 day forecast bars**, **City manager sheet** (Auto GPS location + saved cities + Add/Reorder/Remove), **Unit toggle (`°C` / `°F`)**, **Severe weather alert banner**, **Pull/tap Refresh loading `stateView`**, dan **Offline stale cache banner** dengan umur data.

---

## 2. Daftar Fitur Lengkap (Daily-Driver v1)

| Fitur | Status | Komponen & Gestur KADAR | Kebutuhan OS / HAL |
|---|---|---|---|
| Suhu saat ini & kondisi | Core KADAR | `numeral` raksasa + ikon cuaca 144 px + nama kota | Cache / API cuaca |
| 24-hour temperature curve drag + rain bars | Core KADAR | `curve` + `comb` penuh lebar layar; geser horizontal | Data per jam 24 titik |
| Daily details section | Upgrade Daily-Driver | Baris/petak ringkas: Feels like, Humidity, Wind speed/dir, UV index, Pressure, Sunrise/Sunset | Payload cuaca harian |
| 7-to-10 day forecast bars | Upgrade Daily-Driver | `track` rentang suhu min–maks relatif + ikon & peluang hujan | Payload forecast 7–10 hari |
| City manager sheet | Core KADAR | Sheet bawah: Auto GPS + kota tersimpan + `Add`, `Reorder`, `Remove` | Pencarian kota + GPS opsional |
| Unit toggle (`°C` / `°F`) | Upgrade Daily-Driver | Saklar di City manager / header | Preferensi lokal |
| Severe weather alert banner | AOSP Parity | Pita peringatan di atas layar saat ada peringatan ekstrem | Field alert dari layanan cuaca |
| Pull/tap Refresh loading `stateView` | Core KADAR | Tarik turun di atas / tombol `Refresh` di dek | HTTP client non-blocking |
| Offline stale cache banner | Core KADAR | Pita jujur: `Offline · Showing data from 3 hours ago` + `Try again` | Timestamp cache lokal |
| Live Tile 1×1, 2×1, 2×2, 4×2 | Core KADAR | Tile dengan tirai hujan jatuh 1,4 s hanya saat hujan | Animasi mati saat Kurangi animasi |

---

## 3. Peta Halaman, Sub-Halaman, Sheet & Dek

| Layar / Sheet | Tipe | Chevron `<` | Isi Utama | Dek (y 1108–1220) |
|---|---|---|---|---|
| **Weather Home** | Halaman utama | Tidak (hanya jika dari app lain) | Banner alert ekstrem (jika ada), banner offline stale cache (jika offline), nama kota + suhu `numeral` + kondisi, `curve` 24 jam + `comb` hujan (draggable), seksi Daily Details, daftar `track` 7–10 hari | Kiri: `Cities` · Kanan: `Refresh` |
| **City Manager** | Sheet bawah (radius 40) | Tidak | Toggle unit `°C` / `°F`, baris `Current location (GPS)`, daftar kota tersimpan (drag reorder, tap pilih, `Remove`), baris `Add city` | `Cancel` / `Done` |
| **Add City Sheet** | Sheet bawah | Tidak | Kolom pencarian kota (keyboard KADAR) + hasil pencarian | `Cancel` |
| **Alert Detail Sheet** | Sheet bawah | Tidak | Judul peringatan cuaca ekstrem, wilayah, masa berlaku, dan deskripsi singkat | `Close` |

---

## 4. Flow Antar-Halaman & Menu

### 4.1 Alur Utama, Lengkung 24 Jam & Forecast

```mermaid
flowchart TD
    A["Weather Home"] --> B["Drag 24h temperature curve"]
    B --> B1["Update hour, temp & rain % readout live"]
    B1 --> A

    A --> C["Scroll down to Daily Details & 7-10 day bars"]
    C --> A

    A --> D["Tap Cities in deck"]
    D --> E["City Manager Sheet"]
    E --> E1["Toggle °C / °F"]
    E --> E2["Select Auto GPS or saved city"]
    E --> E3["Reorder or Remove city"]
    E --> E4["Tap Add city"]
    E4 --> F["Add City Search Sheet"]
    F --> F1["Pick city from results"]
    F1 --> E
    E1 --> A
    E2 --> A
    E3 --> E
```

### 4.2 Flow Refresh, Offline Cache & Alert Cuaca

```mermaid
flowchart TD
    A["Weather Home"] --> B["Pull down or tap Refresh"]
    B --> C["Loading stateView (pulsing blocks)"]
    C --> D{"Network & API response?"}
    D -- "Success" --> E["Save fresh cache + timestamp"]
    E --> F["Render fresh curve, details & forecast"]
    F --> G{"Severe alert present?"}
    G -- "Yes" --> H["Show alert banner at top"]
    G -- "No" --> A
    H --> I["Tap banner -> Alert Detail Sheet"]
    I --> A

    D -- "Offline / Error" --> J{"Cached data available?"}
    J -- "Yes" --> K["Show stale banner (from X hours ago) + Try again"]
    J -- "No" --> L["Show honest offline stateView + Try again"]
    K --> A
    L --> B
```

---

## 5. Matriks Keadaan Layar (State Matrix)

| Keadaan | Visual KADAR | Teks UI (English) | Aksi di Dek |
|---|---|---|---|
| **Normal** | `numeral` suhu + ikon 144 px + `curve` 24 jam + detail + 7–10 hari | `29°` / `Partly cloudy · Jakarta` | `Cities` · `Refresh` |
| **Empty (Belum ada kota)** | `stateView` ikon cuaca 192 px | `No location selected` / `Add a city to check the forecast.` | `Add city` |
| **Loading** | Petak/lengkung berkedip (`1100 ms`) | `Updating weather...` | Terkunci sementara |
| **Error** | `stateView` ikon peringatan 192 px | `Could not update weather` / `Check your connection and try again.` | `Cities` · `Try again` |
| **Degraded (GPS mati/ditolak)** | Pita keterangan kecil; kota manual tetap jalan | `Location is off. Showing saved city.` | `Cities` · `Refresh` |
| **Offline (ada cache)** | Pita keterangan umur cache di atas layar | `Offline · Weather from 3 hours ago` | `Cities` · `Try again` |

---

## 6. Keterkaitan Lintas-App (Cross-App Flows)

**Titik masuk:**
- **Live Tile Start:** `1×1` (suhu), `2×1` (suhu + kondisi/kota), `2×2` (suhu + ikon + tirai hujan saat hujan), `4×2` (suhu + mini lengkung 24 jam + hi/lo).
- **Cari semua:** mencari `Weather` atau nama kota tersimpan.

**Tautan keluar:**
- Ke **Settings -> Location / Wi-Fi** bila offline atau izin GPS ditolak.

---

## 7. Model Data & Kebutuhan Backend Rust

- **Penyimpanan:** cache JSON lokal per kota di storage app + preferensi unit (`C`/`F`) dan daftar kota.
- **Struktur data inti:**
  - `WeatherCity`: `{ id: String, name: String, lat: f64, lon: f64, is_gps: bool, order: u32 }`
  - `HourlyPoint`: `{ epoch: i64, temp_c: f32, rain_prob: u8, condition: Condition }`
  - `DailyPoint`: `{ epoch: i64, min_c: f32, max_c: f32, rain_prob: u8, condition: Condition }`
  - `WeatherSnapshot`: `{ city: WeatherCity, fetched_at: i64, current_c: f32, feels_like_c: f32, humidity: u8, wind_kph: f32, wind_dir: String, uv: f32, pressure_hpa: u16, sunrise: i64, sunset: i64, hourly: Vec<HourlyPoint>, daily: Vec<DailyPoint>, alert: Option<WeatherAlert> }`
- **Catatan RAM 2 GB & 60 FPS GPU:**
  - Lengkung `curve` digambar dengan `draw_columns` selebar 2–4 px tanpa rasterisasi bitmap CPU per frame.
  - Fetch jaringan selalu dijalankan di thread terpisah; tidak ada I/O di `render()`.
