# Tasks — Daily-Driver Feature & UX Flow Spec (KADAR UI)

> Target: Mini OS native Rust (`os-ui`, `os-hal`), resolusi acuan 720×1280 (skala `lebar / 720`), 60 FPS GPU (`DrawList`). Bahasa prosa: Indonesia; label UI: Inggris sesuai keputusan KADAR 2026-12-24.

## 1. Tujuan & Filosofi KADAR

**Komponen utama KADAR:** `track` (lintasan mendatar tanpa alas `card`, di mana panjang isian adalah persentase kemajuan tiap tugas) dipadukan dengan `numeral` raksasa di kepala layar (jumlah tugas tersisa + % selesai).

**Aturan KADAR yang dijaga:**
- Aksen hanya untuk nilai kemajuan (`track` kepekatan 100 aktif, 34 keterangan) dan satu aksi utama (`Add task` di dek).
- **Tarik nilainya langsung:** pengguna menggeser lintasan secara horizontal untuk mengubah persentase kemajuan (0%–100%), dan mengetuk cepat untuk toggle selesai/belum.
- Tidak ada tombol Back/Start di dek; kembali lewat geser tepi kiri/kanan (> 54 px). Chevron `<` hanya muncul di sub-halaman Detail/Editor atau jika dibuka dari app lain.

**Perbandingan MVP vs Daily-Driver v1:**
- **MVP (`kadar.html`):** maksimal 6 tugas, satu daftar datar, tanpa jatuh tempo/pengingat, tanpa prioritas, tanpa sub-tugas, hanya ganti nama & hapus.
- **Daily-Driver v1:** batas 6 tugas dihapus menjadi **daftar tak terbatas yang dapat digulir**, **List/Category switcher sheet** (`All`, `Personal`, `Work`, `Shopping` + buat daftar baru), **Task Detail/Editor** lengkap (Title, Due date & time + Reminder, Priority Normal/High, Notes & Sub-tasks checklist), **filter/arsip tugas selesai**, **Clear done via Archive/Trash sheet (`holdBtn` 800 ms untuk hapus permanen)**, dan **menu tekan lama** (Edit, Move list, Archive, Delete).

---

## 2. Daftar Fitur Lengkap (Daily-Driver v1)

| Fitur | Status | Komponen & Gestur KADAR | Kebutuhan OS / HAL |
|---|---|---|---|
| Daftar tugas tak terbatas (scrollable) | Upgrade Daily-Driver | `track` tinggi 112 px, celah 8 px, gulir inersia + melar 35% | Penyimpanan lokal + virtualisasi list di `os-ui` |
| Hero jumlah tersisa & % selesai | Core KADAR | `numeral` 208 px (geser -0,05em ke kiri) + 2 baris keterangan | Kalkulasi lokal dari state daftar aktif |
| Tarik horizontal % kemajuan | Core KADAR | `track` gestur drag horizontal (di luar zona tepi 34 px) | Input touch + animasi `240 ms` |
| Ketuk toggle selesai | Core KADAR | Ketuk `track`: 0% ↔ 100%, warna redup saat selesai | Pembaruan atomik ke storage |
| List / Category switcher sheet | Upgrade Daily-Driver | Sheet bawah radius 40 px: `All`, `Personal`, `Work`, `Shopping` + `Create list` | Persistensi daftar kategori |
| Task Detail / Editor | Upgrade Daily-Driver | Sub-halaman dengan chevron `<`: input Title, Due date & time, Reminder, Priority (`Normal`/`High`), Notes, Sub-tasks | Keyboard KADAR, alarm/scheduler OS |
| Filter / Archive tugas selesai | Upgrade Daily-Driver | Toggle/tab filter (`Active`, `Completed`, `Archived`) di sheet | Flag `status` per tugas |
| Clear done (Archive / Trash sheet) | Core KADAR | Tombol di dek / menu; sheet konfirmasi pindah ke Archive/Trash atau `holdBtn` 800 ms untuk hapus permanen | Status `archived`/`trashed` |
| Hold task sheet | Core KADAR | Tekan lama 550 ms -> menu tekan lama lebar 416 px (`Edit`, `Move list`, `Delete`) | Timer long-press + haptik opsional |
| Pengingat jatuh tempo | AOSP Parity | Notifikasi sistem + kartu melayang 5 detik | `os-hal` alarm/wake timer |
| Live Tile 1×1, 2×1, 2×2, 4×2 | Core KADAR | Tile menampilkan angka tersisa, daftar ringkas, atau bar kemajuan | Sinkronisasi state tile Start |

---

## 3. Peta Halaman, Sub-Halaman, Sheet & Dek

Semua tinggi dalam piksel perangkat (720×1280). Sasaran sentuh minimum 88×88 px (44 px CSS di HTML).

| Layar / Sheet | Tipe | Chevron `<` | Isi Utama | Dek (y 1108–1220) |
|---|---|---|---|---|
| **Tasks Home** | Halaman utama | Tidak (tampil hanya jika dibuka dari app lain) | Hero `numeral` (mis. `4` remaining, `60% done`), chip filter daftar aktif, daftar `track` scrollable | Kiri: `List` (buka switcher) · Tengah/Kanan: `Add task` (utama/aksen) · atau `Clear done` bila di tab Completed |
| **List Switcher** | Sheet bawah (radius 40) | Tidak (ketuk latar untuk tutup) | Daftar pilihan satu: `All`, `Personal`, `Work`, `Shopping`, `Completed`, `Archived` + baris `Create list` | `Cancel` |
| **Create / Rename List** | Sheet bawah | Tidak | Kolom teks nama daftar (tinggi 128 px, keyboard KADAR terbuka) | `Cancel` · `Save` (aktif jika terisi) |
| **Task Detail / Editor** | Sub-halaman (turnstile) | Ya (kiri atas) | Kolom `Title`, pemilih `List`, toggle `Priority` (`Normal`/`High`), baris `Due date & time`, saklar `Reminder` (`On`/`Off`), kolom `Notes`, daftar `Sub-tasks` + `Add sub-task` | `Cancel` / `Save` (saat ada perubahan) atau `Delete` (`holdBtn` 800 ms) |
| **Hold Task Menu** | Menu tekan lama (lebar 416 px) | Tidak | Menempel pada baris `track` yang ditahan: `Edit`, `Move list`, `Mark done / undone`, `Archive`, `Delete` | Tidak ada (ketuk di luar = tutup) |
| **Move List Sheet** | Sheet bawah | Tidak | Pilihan satu daftar tujuan | `Cancel` |
| **Clear Done Confirm** | Sheet bawah | Tidak | Konfirmasi jumlah tugas selesai yang akan dipindahkan ke Archive/Trash atau dihapus permanen | `Cancel` · `Hold to clear` (800 ms) untuk hapus permanen |

---

## 4. Flow Antar-Halaman & Menu

### 4.1 Alur Utama, Daftar & Penyelesaian Tugas

```mermaid
flowchart TD
    A["Tasks Home (Hero numeral + scrollable track list)"] --> B["Tap track row"]
    A --> C["Drag track horizontally (outside 34 px edge)"]
    A --> D["Tap Add task in deck"]
    A --> E["Tap List switcher in deck"]
    A --> F["Tap Clear done in deck"]

    B --> B1["Toggle 0% or 100% done"]
    B1 --> A

    C --> C1["Update progress % live (240 ms)"]
    C1 --> A

    D --> G["Task Detail / Editor (Keyboard active)"]
    G --> G1{"Title filled?"}
    G1 -- "No" --> G2["Save button disabled"]
    G1 -- "Yes" --> G3["Save task to active list"]
    G3 --> A

    E --> H["List Switcher Sheet"]
    H --> H1["Select All / Personal / Work / Shopping / Archived"]
    H --> H2["Tap Create list"]
    H1 --> A
    H2 --> H3["Create List Sheet"]
    H3 --> A

    F --> F1["Clear Done Confirm Sheet"]
    F1 --> F2["Move to Archive/Trash or Hold 800ms to clear"]
    F2 --> A
```

### 4.2 Flow Menu Tekan Lama, Editor & Hapus

```mermaid
flowchart TD
    A["Tasks Home"] --> B["Long-press task row (550 ms)"]
    B --> C["Hold Menu (Edit / Move list / Archive / Delete)"]

    C --> D["Tap Edit"]
    D --> E["Task Detail / Editor (Chevron <)"]
    E --> E1["Set Due date & time"]
    E --> E2["Toggle Reminder (On/Off)"]
    E --> E3["Toggle Priority (Normal/High)"]
    E --> E4["Add Notes & Sub-tasks checklist"]
    E --> E5["Hold Delete button (800 ms)"]
    E5 --> E6{"Held full 800 ms?"}
    E6 -- "Released early" --> E
    E6 -- "Completed" --> T["Move to Trash / Update header status"]
    T --> A

    C --> F["Tap Move list"]
    F --> F1["Move List Sheet (Pick target)"]
    F1 --> A

    C --> G["Tap Archive"]
    G --> G1["Move to Archived filter"]
    G1 --> T

    C --> H["Tap Delete"]
    H --> T
```

### 4.3 Jalur Error, Degraded & Pengingat

```mermaid
flowchart TD
    A["Tasks Home / Editor"] --> B{"Save to storage"}
    B -- "Success" --> C["Update Live Tile & state"]
    B -- "Write failed" --> D["stateView / inline error banner + Retry"]

    E["Reminder time reached"] --> F{"Device notification allowed?"}
    F -- "Yes" --> G["Heads-up card (5s) + Notification"]
    F -- "No" --> H["Degraded banner: Reminders muted"]
    G --> I["Tap notification -> Open Task Detail"]
    H --> J["Open Settings -> Notifications"]
```

---

## 5. Matriks Keadaan Layar (State Matrix)

| Keadaan | Visual KADAR | Teks UI (English) | Aksi di Dek |
|---|---|---|---|
| **Normal** | Hero `numeral` + daftar `track` (redup untuk selesai, aksen penuh untuk aktif, penanda garis/kata untuk `High` priority) | `4` / `remaining · 60% done` | `List` · `Add task` |
| **Empty** | `stateView` ikon centang 192 px rata tengah | `No tasks here` / `Add a task to track your day.` | `List` · `Add task` |
| **Loading** | Petak/lintasan berkedip (`1100 ms`) saat memuat arsip besar | `Loading tasks...` | Terkunci sementara |
| **Error** | `stateView` ikon peringatan 192 px | `Could not save changes` / `Storage may be full. Free space and try again.` | `Try again` |
| **Degraded (Alarm/Notif mati)** | Pita keterangan di atas daftar (tanpa mengarang angka) | `Reminders are off in Notifications.` | `Open settings` |
| **Offline** | Tidak relevan (100% lokal); tetap berfungsi penuh tanpa jaringan | — | `List` · `Add task` |

---

## 6. Keterkaitan Lintas-App (Cross-App Flows)

**Titik masuk (Entry points):**
- **Live Tile Start:**
  - `1×1`: angka tugas tersisa (tanpa nama jika jelas).
  - `2×1`: angka tersisa + `Tasks`.
  - `2×2`: 2 tugas terdekat + mini bar `% done`.
  - `4×2`: 3–4 tugas + progres daftar + waktu jatuh tempo berikutnya.
- **Cari semua (Global Search):** mencari judul tugas, catatan, dan nama sub-tugas; mengetuk hasil membuka Task Detail dengan chevron `<`.
- **Intent dari app lain:** mis. dari Notes ("Create task from selection") atau Notification (tap pengingat).

**Tautan keluar (Outgoing links):**
- Ke **Calendar:** tugas dengan jatuh tempo dapat dibuka di tampilan hari Calendar.
- Ke **Notifications / Settings:** bila izin notifikasi dimatikan, tautan membuka halaman izin Tasks.

---

## 7. Model Data & Kebutuhan Backend Rust

- **Penyimpanan:** file JSON atau SQLite ringan di penyimpanan aplikasi Mini OS (`/var/lib/minios/tasks.db` atau JSON atomik `write` -> `fsync` -> `rename`).
- **Struktur data inti:**
  - `TaskList`: `{ id: u64, name: String, sort_order: u32 }`
  - `SubTask`: `{ id: u64, title: String, done: bool }`
  - `TaskItem`: `{ id: u64, list_id: u64, title: String, progress: u8, done: bool, priority: Priority, due_epoch: Option<i64>, reminder_on: bool, notes: String, subtasks: Vec<SubTask>, archived: bool, updated_at: i64 }`
- **Trait OS / HAL:** penjadwalan wake/alarm pengingat lewat abstraksi `os-hal` timer/notification (tidak memanggil backend vendor langsung dari `os-ui`).
- **Catatan RAM 2 GB & 60 FPS GPU:**
  - Daftar `track` hanya merender baris yang terlihat di viewport (`y 304..1084`) untuk menjaga jumlah `DrawList` kecil bahkan dengan ratusan tugas.
  - Tidak ada I/O disk di dalam fungsi `gambar()` / `render()`; semua mutasi menulis di thread latar / debounce.
