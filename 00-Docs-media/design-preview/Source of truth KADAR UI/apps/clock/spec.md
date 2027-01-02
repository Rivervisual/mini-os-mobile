# Clock — Daily-Driver Feature & UX Flow Spec (KADAR UI)

## 1. Tujuan & Filosofi KADAR

Clock adalah app pertama yang menjadi tolok ukur KADAR UI: **Timer** memakai **Kadar (`level`)** layar penuh (tarik naik/turun langsung, teks terbalik warna di garis isi), **Stopwatch** memakai **Sisir (`comb`)** untuk visualisasi ritme putaran (`lap`), dan **Alarms** memakai **Lintasan (`track`)** yang bisa digeser horizontal untuk mengubah jam.

- **Minimal di MVP:** Timer & Stopwatch dasar, batas keras maksimal 4 alarm, tanpa World Clock, tanpa snooze/label/repeat lengkap.
- **Upgrade ke Daily-Driver v1:** 4 tab penuh di dek (`Timer`, `Stopwatch`, `Alarms`, `World Clock`), preset Timer + label + `+1m`, tabel lap Stopwatch yang bisa digulir + Copy ke Clipboard, **penghapusan batas 4 alarm** menjadi daftar scrollable dengan form Add/Edit lengkap (`HH:MM`, label, repeat days, snooze `5/10/15m`, vibrate, sound/volume, Hold Delete + Undo), serta **World Clock** (tambah/hapus kota, selisih waktu langsung & indikator siang/malam).

---

## 2. Daftar Fitur Lengkap (Daily-Driver v1)

| Fitur | Status | Komponen & Gestur KADAR | Kebutuhan OS / HAL |
|---|---|---|---|
| **Timer: Vertical Kadar Drag** | Core KADAR | `level` layar penuh (tarik atas/bawah), angka raksasa `numeral` | Timer monotonic lokal |
| **Timer: Presets & Custom Label** | Upgrade Daily-Driver | Tombol preset `1m`, `5m`, `10m`, `25m` + kolom `editor` label opsional | State timer tersimpan di disk |
| **Timer: +1m & Time's Up Screen** | Core KADAR | Tombol `+1m` saat berjalan; saat habis layar penuh **Time's Up** (geser naik >= 95% untuk stop; tidak bisa ditutup via tepi/pill) | Suara & getar sistem saat layar mati |
| **Stopwatch: Lap Comb & Table** | Core KADAR | `comb` putaran + daftar lap scrollable (`80 px` tinggi per baris) + tombol `Copy laps` ke Clipboard | `Instant` monotonic presisi ms + clipboard OS |
| **Stopwatch: Start / Pause / Reset** | Core KADAR | Dek besar dekat jempol; `Reset` hanya aktif saat paused | - |
| **Alarms: Scrollable List (No 4-Cap)** | Upgrade Daily-Driver | Daftar scrollable tanpa batas 4 alarm; tap toggle `On/Off`, geser horizontal ubah jam cepat | Scheduler alarm latar belakang (wake/RTC) |
| **Alarms: Full Add / Edit Form** | Upgrade Daily-Driver | Layar isian: jam/menit tepat `HH:MM`, Label, Repeat days (`Mon–Sun`), Snooze (`5/10/15m`), Vibrate (`On/Off`), Sound/Volume | Persistence `alarms.json` + preview nada |
| **Alarms: Hold Delete + Undo** | Core KADAR | Hapus dari menu tahan/edit dengan `holdBtn` 800 ms dan status inline di header/baris | - |
| **Alarm Ringing Full-Screen** | Core KADAR | Layar penuh naik dari bawah; geser naik >= 95% untuk matikan, tombol `Snooze`; kebal geser tepi/pill | Wake screen + suara + motor getar |
| **World Clock** | Upgrade Daily-Driver | Daftar kota dengan jam live, selisih waktu (mis. `"+7 h"`), dan indikator siang/malam (`Day`/`Night` + ikon) | Database zona waktu IANA ringan (`tz`) |

---

## 3. Peta Halaman, Sub-Halaman, Sheet & Dek

4 tab utama selalu berada di dek bawah (tinggi 112 px perangkat / 56 px CSS): `Timer`, `Stopwatch`, `Alarms`, `World`.

1. **Tab Timer**
   - Header: label timer (bisa diketuk untuk ubah).
   - Isi: bidang **kadar (`level`)** layar penuh dengan angka raksasa `MM:SS` dan teks terbalik warna di garis isi; baris preset `1m / 5m / 10m / 25m` di atas dek saat berhenti.
   - Dek aksi: `Start` / `Pause`, `+1m` (saat berjalan), `Reset`.
2. **Tab Stopwatch**
   - Header: `Stopwatch`.
   - Isi: angka raksasa `MM:SS.cc`, **sisir (`comb`)** putaran, tabel lap scrollable + tombol `Copy laps`.
   - Dek aksi: `Start` / `Pause`, `Lap` (saat jalan) atau `Reset` (saat jeda).
3. **Tab Alarms**
   - Header: `Alarms` + keterangan alarm berikutnya (mis. `"Next in 6 h 14 m"`).
   - Isi: daftar scrollable (tanpa batas 4 alarm). Tiap baris mendukung ketuk saklar `On/Off`, geser horizontal ubah jam, dan tahan untuk menu (`Edit`, `Delete`).
   - Dek aksi: `+ Add alarm`.
4. **Alarm Add / Edit Form** (`Cancel` & `Save`, tanpa chevron `<`)
   - Kolom: input waktu `HH:MM`, Label, Repeat days (`Mon–Sun`), Snooze (`5/10/15m`), Vibrate (`On/Off`), Sound & Volume slider.
   - Tombol `Delete alarm` (`holdBtn` 800 ms) saat mode edit.
5. **Tab World Clock**
   - Header: `World Clock`.
   - Isi: daftar kota scrollable menampilkan jam lokal, nama kota, selisih waktu (`+2 h`, `-5 h`), dan label `Day` / `Night`.
   - Dek aksi: `+ Add city` (sheet pencarian kota/zona waktu).
6. **Full-Screen Overlays (Alarm Ringing / Time's Up)**
   - Naik dari bawah (360 ms). Kebal gestur tepi dan pill.
   - Geser naik >= 95% untuk berhenti (`Dismiss`), atau ketuk `Snooze` (khusus alarm).

---

## 4. Flow Antar-Halaman & Menu

### 4.1 Flow Timer & Stopwatch

```mermaid
flowchart TD
    A["Clock (4 Tab di Dek)"] --> B["Tab Timer"]
    B --> C{"Atur Durasi"}
    C -->|"Tarik vertikal kadar"| B
    C -->|"Preset 1 / 5 / 10 / 25m"| B
    C -->|"Ubah label"| D["Editor Label"]
    B -->|"Start"| E["Timer Running"]
    E -->|"+1m"| E
    E -->|"Waktu habis"| F["Time's Up Full-Screen"]
    F -->|"Geser naik >= 95%"| B
    A --> G["Tab Stopwatch"]
    G -->|"Start / Pause"| H["Stopwatch Running"]
    H -->|"Lap"| I["Tambah ke Comb & Tabel Lap"]
    I --> J["Copy Laps to Clipboard"]
    H -->|"Reset (saat Pause)"| G
```

### 4.2 Flow Alarms (Add/Edit, Delete & Ringing)

```mermaid
flowchart TD
    A["Tab Alarms (Scrollable List)"] --> B{"Aksi"}
    B -->|"Tap toggle"| C["On / Off Langsung"]
    B -->|"Geser horizontal baris"| D["Ubah Jam Cepat"]
    B -->|"+ Add alarm"| E["Add / Edit Alarm Form"]
    B -->|"Tahan baris"| F["Hold Sheet: Edit / Delete"]
    F -->|"Edit"| E
    E --> G["HH:MM, Label, Repeat, Snooze, Vibrate, Sound"]
    G -->|"Save"| A
    E -->|"Delete"| H["Hold Delete (800 ms)"]
    F -->|"Delete"| I["Hapus alarm (status inline)"]
    A -->|"Waktu alarm tiba"| J["Alarm Ringing Full-Screen"]
    J -->|"Snooze (5/10/15m)"| A
    J -->|"Geser naik >= 95%"| A
```

### 4.3 Flow World Clock

```mermaid
flowchart TD
    A["Tab World Clock"] --> B["Daftar Kota (jam, selisih, Day / Night)"]
    B -->|"+ Add city"| C["Search City / Timezone Sheet"]
    C -->|"Pilih kota"| A
    B -->|"Tahan kota"| D["Hold Sheet: Remove"]
    D --> E["Pindah ke Trash (status inline)"]
```

---

## 5. Matriks Keadaan Layar (State Matrix)

| Keadaan | Visual & Ikon (`stateView`) | Judul & Copy (UI English) | Aksi di Dek |
|---|---|---|---|
| **Normal** | Sesuai tab (`level` / `comb` / `track`) | Data waktu asli perangkat | Tab + aksi tab |
| **Empty (Alarms)** | Ikon alarm 192 px | `"No alarms set"` / `"Add an alarm to wake up on time."` | `Add alarm` |
| **Empty (World Clock)** | Ikon bola dunia 192 px | `"No cities added"` / `"Add a city to compare its time with yours."` | `Add city` |
| **Loading** | Tidak perlu (semua data lokal & instan) | — | — |
| **Error (Sound missing)** | `degradedBanner` peringatan | `"Alarm sound not found"` / `"Using the default tone instead."` | `Open Sound` |
| **Degraded (No vibrator/speaker)** | Keterangan di form Alarm | `"Vibration unavailable on this device"` | Normal (tetap berjalan visual) |
| **Offline** | Sama seperti Normal (100% offline) | Tanpa peringatan jaringan | Normal |

---

## 6. Keterkaitan Lintas-App (Cross-App Flows)

- **Live Tile (Start):**
  - `1×1`: Ikon Clock / sisa menit Timer aktif.
  - `2×1`: Alarm berikutnya (`"06:30 Tomorrow"`) atau Timer berjalan.
  - `2×2`: Mini **kadar Timer** atau jam besar + status alarm berikutnya.
  - `4×2`: Jam utama + alarm berikutnya + tombol cepat mulai Timer.
- **Notification Banner / Heads-Up:** notifikasi Timer berjalan & Alarm mendatang (ketuk untuk kembali ke Clock).
- **Settings (Date & Time / Sound):** mengikuti format 12/24 jam dan volume/nada alarm default dari Settings.

---

## 7. Model Data & Kebutuhan Backend Rust

- **Model Data:**
  - `Alarm`: `{ id: u64, hour: u8, minute: u8, label: String, repeat_mask: u8, snooze_min: u8, vibrate: bool, sound: String, volume: u8, enabled: bool }`
  - `WorldCity`: `{ id: String, label: String, tz_offset_min: i32, iana_tz: String }`
  - `TimerState`: `{ duration_ms: u64, remaining_ms: u64, label: String, running: bool }`
- **OS / HAL Traits:**
  - `os_hal::audio` untuk nada alarm/timer, `os_hal::haptics` untuk getar (jika tersedia), dan scheduler wake/RTC agar alarm berbunyi saat layar mati.
- **Catatan 2 GB RAM / 60 FPS GPU:**
  - `Timer` memakai GPU `DrawList::layer` + `quad` dengan potong vertikal agar teks terbalik warna di garis isi tetap 60 FPS tanpa rasterisasi CPU.
  - Refresh angka jam & World Clock hanya dijadwalkan per detik (atau per 16 ms khusus Stopwatch saat aktif).
