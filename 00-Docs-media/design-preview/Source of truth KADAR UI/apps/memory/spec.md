# Memory — Daily-Driver Feature & UX Flow Spec (KADAR UI)

Spesifikasi lengkap **Memory** (`system`) untuk Mini OS Daily-Driver v1 berbasis bahasa desain KADAR. Narasi berbahasa Indonesia, label UI berbahasa Inggris.

---

## 1. Tujuan & Filosofi KADAR

**Memory** memberi visibilitas jujur dan langsung atas seluruh **2 GB RAM** perangkat fisik sehingga pengguna dapat memahami siapa yang memakai memori dan membebaskannya dalam satu ketukan.

- **Komponen KADAR utama:** **Sel (`cells`)** — peta grid 2 GB di mana **1 sel = 16 MB** (total 128 sel untuk 2048 MB), dipadukan dengan chip filter pemilik (`Android`, `System`, `Mini OS`, `Cache`, `Free`), 8 batang beban inti CPU (`columns`), dan baris daftar proses hidup dengan aksi `Force Stop`.
- **Upgrade dari MVP ke Daily-Driver:** MVP hanya menampilkan peta sel pasif dan tombol chip filter. Daily-Driver v1 menambahkan **daftar proses/app hidup dengan `Force Stop` langsung + konfirmasi inline**, pintasan langsung ke **Keep Memory Free (`saver`)**, **indikator suhu thermal zone**, **ringkasan boros baterai per app**, dan **indikator ZRAM / Swap** agar pengguna dapat mendiagnosis perangkat lambat secara mandiri.

---

## 2. Daftar Fitur Lengkap (Daily-Driver v1)

| Fitur | Status | Komponen & Gestur KADAR | Kebutuhan OS / HAL |
|---|---|---|---|
| **2 GB RAM Cell Map (1 sel = 16 MB)** | Core KADAR | Grid `cells` 128 kotak; ketuk chip pemilik untuk menyorot sel terkait | `/proc/meminfo` & agregasi PSS proses |
| **Big Numeral Used / Free** | Core KADAR | Angka besar (`1.6 GB used` / `0.4 GB free`) di kepala halaman | Cache memori periodik (1–2 detik, bukan di `render()`) |
| **Live Per-App / Process RAM List** | Upgrade Daily-Driver | Baris `track` per proses (Android app = MB nyata; app bawaan = `Built in`) | `/proc/<pid>/smaps_rollup` + status `dockdroid` |
| **Direct Force Stop + Inline Status** | Upgrade Daily-Driver | Ketuk/aksi pada proses -> stop -> status inline di baris/header (`Stopped <App>`) | `dockdroid` stop/freeze API atau `SIGTERM` aman |
| **Shortcut Keep Memory Free (`saver`)** | Upgrade Daily-Driver | Tombol dek atau baris tautan -> buka `saver` | Berbagi data antrean `Would close` |
| **8-Core CPU Load Bars** | Core KADAR | 8 batang `columns` paralel menampilkan % beban tiap inti | `/proc/stat` delta per core |
| **Thermal Zone Temperatures** | Upgrade Daily-Driver | Baris keterangan suhu SoC/baterai (`°C`) + penanda `Warm` bila mendekati batas | `/sys/class/thermal/thermal_zone*/temp` |
| **Battery Drain per App Summary** | Upgrade Daily-Driver | Ringkasan `track` 3 app teratas pemakan daya -> tautan ke `Battery` | Akumulator daya di `os-init` / `os-hal::power` |
| **ZRAM / Swap Indicator** | Upgrade Daily-Driver | `track` kecil di bawah peta sel menampilkan ZRAM terpakai / total | `/proc/swaps` & `/sys/block/zram0/mm_stat` |

---

## 3. Peta Halaman, Sub-Halaman, Sheet & Dek

| Halaman / Sheet | Chevron `<` | Isi Utama | Aksi Dek (Bawah) | Catatan Ukuran & Sentuh |
|---|---|---|---|---|
| **Memory Main** | Tidak (dari Start/All Apps); Ya (dari Settings) | Angka besar RAM, grid 128 sel (`16 MB`), chip filter pemilik, ZRAM track, 8 batang CPU, suhu thermal, ringkasan baterai, daftar proses hidup | `Keep memory free` (`saver`) | Sasaran sentuh minimal 44 px CSS (88 px perangkat) |
| **Process Action Sheet** | — | Muncul saat ketuk/tahan baris proses: nama, PID, MB, status | Tombol `Force Stop` & `App Info` (bila Android) | Paling banyak 2 tombol sejajar di lembar |
| **Keep Memory Free (`saver`)** | Ya | `level` vertikal target RAM kosong + pratinjau `Would close` | `Free it now` | Tarik langsung bidang kadar |

---

## 4. Flow Antar-Halaman & Menu

### 4.1 Eksplorasi Peta RAM & Filter Pemilik

```mermaid
flowchart TD
    M0["Entry: Start Tile / All Apps / Settings -> Memory"] --> M1["Memory Main Screen"]
    M1 --> M2["Read Cached Snapshot (1-2s Interval)"]
    M2 --> M3["Render Big Numeral + 128-Cell Grid (1 cell = 16 MB)"]
    M3 --> M4["Tap Owner Chip (Android / System / Mini OS / Cache / Free)"]
    M4 --> M5["Highlight Matching Cells + Dim Others"]
    M5 --> M6["Update Subtitle: Owner MB & Percentage"]
    M6 --> M4
    M1 --> M7["View 8-Core CPU Bars + Thermal Zones + ZRAM Track"]
    M1 --> M8["Tap Battery Drain Summary -> Jump to Settings -> Battery"]
```

### 4.2 Daftar Proses, Force Stop & Undo

```mermaid
flowchart TD
    P0["Memory Main -> Live Process List"] --> P1{"Process Type?"}
    P1 -- "Mini OS Built-in" --> P2["Show Label: Built in (Protected)"]
    P1 -- "Android App / Background Task" --> P3["Tap / Long Press Row -> Process Action Sheet"]
    P3 --> P4["Option: App Info -> Open android-apps App Info"]
    P3 --> P5["Option: Force Stop"]
    P5 --> P6["Stop Process & Refresh Cell Map"]
    P6 --> P7["Inline header status: Stopped App"]
    P7 --> P9["Stay Stopped"]
```

### 4.3 Pintasan Keep Memory Free (`saver`) & Keadaan Error

```mermaid
flowchart TD
    S0["Memory Main -> Deck: Keep memory free"] --> S1["saver Screen"]
    S1 --> S2["Drag Vertical Level: Target Free RAM (MB)"]
    S2 --> S3["Live Preview: Would close, oldest first"]
    S3 --> S4["Deck: Free it now"]
    S4 --> S5{"Any Closeable Processes?"}
    S5 -- "Yes" --> S6["Stop Listed Apps -> Return + inline status Freed MB"]
    S5 -- "No" --> S7["Inline status: Nothing else safe to close"]
    S0 --> E1{"Procfs / Sensor Read Error?"}
    E1 -- "Yes" --> E2["Show '—' for Unknown Metric (Honest Data)"]
```

---

## 5. Matriks Keadaan Layar (State Matrix)

| Keadaan | Tampilan `stateView` / UI (Bahasa Inggris) | Aksi di Dek |
|---|---|---|
| **Normal** | 128 sel terisi jujur (`16 MB` per sel), 8 core CPU, suhu, ZRAM, daftar proses | `Keep memory free` |
| **Empty (no user apps)** | Grid hanya menunjukkan `System` / `Mini OS` / `Cache`; daftar proses menampilkan `No background apps running` | `Keep memory free` |
| **Loading** | Petak/angka memuat singkat (`1100 ms`) saat snapshot pertama diambil | — |
| **Error (procfs gagal)** | Angka yang gagal dibaca tampil `—` tanpa mengisi angka palsu | `Retry` |
| **Degraded (ZRAM/Thermal absen)** | Baris ZRAM atau Thermal Zone menampilkan `Unavailable` secara jujur | — |
| **Offline** | Tidak terpengaruh (semua data lokal perangkat) | `Keep memory free` |

---

## 6. Keterkaitan Lintas-App (Cross-App Flows)

- **Entry Points:**
  - **Live Tile Start:** `1×1` (persentase RAM terpakai), `2×1` (`1.6 GB used` + nama), `2×2` (peta sel mini 16 MB), `4×2` (peta sel mini + rincian CPU/suhu).
  - **Settings Root:** petak cepat `Memory (1.6 of 2 GB used)`.
  - **Task View:** pengguna dapat langsung melompat dari bilah RAM Task View ke Memory.
- **Outgoing Links:** `Keep memory free` (`saver`), `App Info` (Android Apps), `Battery` (`Settings -> Battery`).

---

## 7. Model Data & Kebutuhan Backend Rust

- **Model Snapshot:** struct `MemorySnapshot` (diperbarui di background thread tiap 1–2 detik, bukan di `render()`): `total_mb`, `system_mb`, `minios_mb`, `android_mb`, `cache_mb`, `free_mb`, `zram_used_mb`, `zram_total_mb`, `cpu_cores: [u8; 8]`, `thermal_c: Vec<(String, f32)>`, `processes: Vec<ProcEntry>`.
- **2 GB RAM & 60 FPS GPU:** 128 kotak sel digambar via batch GPU `DrawList` (1 draw call/layer). Tidak ada alokasi besar per frame dan `0` I/O `/proc` saat animasi/scroll berlangsung.
