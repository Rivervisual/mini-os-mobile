# Calendar — Daily-Driver Feature & UX Flow Spec (KADAR UI)

## 1. Tujuan & Filosofi KADAR

Calendar di Mini OS memakai **Petak (`cells` / heatmap kepadatan)** untuk grid bulan: semakin banyak acara pada sebuah tanggal, semakin pekat aksen kotaknya. Pengguna bisa membaca pola kesibukan sebulan dalam sekali pandang tanpa kotak kecil yang penuh teks.

- **Minimal di MVP:** hanya grid bulan sederhana, ketuk tanggal, daftar acara tipis, dan tambah acara geser balok jam tanpa pengulangan atau pengingat.
- **Upgrade ke Daily-Driver v1:** tombol cepat **Today**, **Month/Year picker**, toggle **Agenda / Week view**, form **Add/Edit Event** lengkap (`HH:MM` start & end, `All-day` toggle, Title, Location, Notes, Repeat `Never/Daily/Weekly/Monthly/Yearly`, Reminder `None/At time/15m/1h/1d before`, opsional sumber kalender termasuk **Contacts Birthdays**), sheet tap/hold acara (`Edit`, `Duplicate`, `Share`, `Delete` + Undo), dan banner notifikasi pengingat dengan `Snooze` / `Open`.

---

## 2. Daftar Fitur Lengkap (Daily-Driver v1)

| Fitur | Status | Komponen & Gestur KADAR | Kebutuhan OS / HAL |
|---|---|---|---|
| **Month Busyness Heatmap** | Core KADAR | Grid 7 kolom (`cells`) dengan kepekatan aksen sesuai jumlah acara | Query event per rentang bulan |
| **Today Quick Jump** | Upgrade Daily-Driver | Tombol `Today` di dek saat pengguna berada di bulan/minggu lain | Jam sistem |
| **Month / Year Picker** | Upgrade Daily-Driver | Ketuk judul bulan/tahun untuk membuka lembar gulir cepat bulan & tahun | - |
| **Agenda / Week View Toggle** | Upgrade Daily-Driver | Toggle di dek: `Month`, `Week`, `Agenda` | Formatter rentang tanggal |
| **Day Event List** | Core KADAR | Daftar `track` acara pada tanggal terpilih di bawah heatmap | Sortir kronologis (`All-day` di atas) |
| **Add / Edit Event Form** | Upgrade Daily-Driver | `HH:MM` start & end, `All-day` toggle, Title (wajib), Location, Notes, Repeat (`Never/Daily/Weekly/Monthly/Yearly`), Reminder (`None/At time/15m/1h/1d`), Calendar source | Penyimpanan `events.json` / SQLite + ekspansi recurrence |
| **Contacts Birthdays Source** | AOSP Parity | Sumber opsional yang otomatis menampilkan ulang tahun dari app Contacts (baca-saja) | Bridge read-only ke store Contacts |
| **Tap / Hold Event Sheet** | Upgrade Daily-Driver | `Edit`, `Duplicate`, `Share`, `Delete` (pindah ke Trash, status inline) | Clipboard / Share sheet |
| **Notification Banner Trigger** | AOSP Parity | Heads-up banner saat pengingat tiba dengan tombol `Snooze` (10m) & `Open` | Scheduler notifikasi latar belakang |

---

## 3. Peta Halaman, Sub-Halaman, Sheet & Dek

1. **Calendar Main View (`Month` / `Week` / `Agenda`)**
   - Header: judul bulan & tahun (ketuk untuk **Month / Year Picker**), keterangan ringkas (mis. `"3 events today"`).
   - Isi:
     - `Month`: grid heatmap 7 kolom + daftar acara tanggal terpilih di bawahnya.
     - `Week`: strip 7 hari + daftar acara mingguan.
     - `Agenda`: daftar kronologis semua acara mendatang.
   - Dek: `Today` (saat tidak di hari ini), toggle `View` (`Month`/`Week`/`Agenda`), `+ Add event`.
2. **Add / Edit Event Form** (`Cancel` & `Save`, tanpa chevron `<`)
   - Title (wajib), saklar `All-day`, waktu mulai & selesai (`HH:MM`), Location, Notes.
   - Pilihan satu: `Repeat` (`Never`, `Daily`, `Weekly`, `Monthly`, `Yearly`), `Reminder` (`None`, `At time`, `15m before`, `1h before`, `1d before`), `Calendar` (`Personal`, `Contacts birthdays`).
3. **Sheets**
   - `Month / Year Picker Sheet`: pilih bulan & tahun lalu lompat langsung.
   - `Event Action Sheet` (ketuk/tahan acara): `Edit`, `Duplicate`, `Share`, `Delete` (pindah ke Trash, status inline).
   - `Reminder Heads-Up Banner`: tampil 5 detik dengan `Snooze` dan `Open`.

---

## 4. Flow Antar-Halaman & Menu

### 4.1 Flow Navigasi Bulan, Week & Agenda

```mermaid
flowchart TD
    A["Calendar (Month Heatmap)"] --> B{"Aksi Navigasi"}
    B -->|"Ketuk bulan / tahun"| C["Month / Year Picker Sheet"]
    C --> A
    B -->|"Ketuk Today"| A
    B -->|"Toggle View"| D["Week / Agenda View"]
    D --> A
    B -->|"Ketuk tanggal"| E["Day Event List Diperbarui"]
    B -->|"+ Add event"| F["Add / Edit Event Form"]
    F -->|"Save"| E
```

### 4.2 Flow Add/Edit Event, Action Sheet & Notifikasi

```mermaid
flowchart TD
    A["Day Event List"] --> B{"Tap / Hold Acara"}
    B -->|"Edit"| C["Add / Edit Event Form"]
    C --> D["Title, All-day, HH:MM, Location, Notes"]
    D --> E["Repeat, Reminder, Calendar Source"]
    E -->|"Save"| A
    B -->|"Duplicate"| F["Salin Acara + Buka Editor"]
    B -->|"Share"| G["System Share Sheet (teks ringkas / .ics)"]
    B -->|"Delete"| H["Pindah ke Trash + status inline"]
    A -->|"Waktu reminder tiba"| I["Notification Banner"]
    I -->|"Snooze"| J["Jadwal Ulang +10m"]
    I -->|"Open"| C
```

---

## 5. Matriks Keadaan Layar (State Matrix)

| Keadaan | Visual & Ikon (`stateView`) | Judul & Copy (UI English) | Aksi di Dek |
|---|---|---|---|
| **Normal** | Heatmap `cells` + daftar acara hari ini | `"December 2026"` / `"3 events today"` | `Today`, `View`, `Add event` |
| **Empty (Day)** | Ikon kalender kecil / baris tenang | `"No events on this day"` | `Add event` |
| **Empty (Agenda)** | Ikon kalender 192 px | `"Your agenda is clear"` / `"Add an event to start planning."` | `Add event` |
| **Loading** | Tidak perlu (penyimpanan lokal cepat) | — | — |
| **Error (Invalid time)** | Bingkai merah pada field waktu | `"End time must be after start time"` | `Save` nonaktif sampai diperbaiki |
| **Degraded (Birthdays empty)** | Sumber tetap bisa dipilih tanpa error | `"No birthdays found in Contacts"` | Normal |
| **Offline** | Sama seperti Normal (100% lokal) | Tanpa peringatan jaringan | Normal |

---

## 6. Keterkaitan Lintas-App (Cross-App Flows)

- **Live Tile (Start):**
  - `1×1`: Angka tanggal hari ini + nama hari singkat (`"THU 24"`).
  - `2×1`: Acara berikutnya (`"14:00 Dentist"`).
  - `2×2`: Mini **heatmap minggu ini** + acara berikutnya.
  - `4×2`: Mini kalender bulan + 2 acara mendatang.
- **Contacts → Calendar:** ulang tahun kontak otomatis muncul jika sumber `Contacts birthdays` aktif.
- **Cari Semua (Global Search):** mencari acara berdasarkan judul/lokasi; ketuk langsung membuka Calendar pada tanggal acara tersebut.
- **Notification Banner:** klik membuka detail/editor acara yang bersangkutan.

---

## 7. Model Data & Kebutuhan Backend Rust

- **Model Data:**
  - `CalendarEvent`: `{ id: u64, title: String, start_ts: i64, end_ts: i64, all_day: bool, location: String, notes: String, repeat: RepeatRule, reminder: ReminderRule, source: CalendarSource }`
- **OS / HAL Traits:**
  - Memakai scheduler lokal Mini OS (`os-init`) untuk memicu heads-up notification pada `start_ts - reminder_offset`.
- **Catatan 2 GB RAM / 60 FPS GPU:**
  - Ekspansi `RepeatRule` dihitung hanya untuk rentang yang sedang terlihat (1 bulan / 1 minggu), bukan menghasilkan ribuan objek di memori.
  - Grid heatmap hanya 35–42 `cells`, sangat ringan di `DrawList` GPU.
