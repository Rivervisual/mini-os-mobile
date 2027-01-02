# Water — Daily-Driver Feature & UX Flow Spec (KADAR UI)

> Target: Mini OS native Rust (`os-ui`, `os-hal`), resolusi acuan 720×1280 (skala `lebar / 720`), 60 FPS GPU (`DrawList`). Bahasa prosa: Indonesia; label UI: Inggris sesuai keputusan KADAR 2026-12-24.

## 1. Tujuan & Filosofi KADAR

**Komponen utama KADAR:** `level` (bidang cairan/gelombang setinggi nilai harian penuh layar) dengan **teks terbalik warna tepat di garis permukaan cairan** dan `numeral` raksasa jumlah gelas / ml yang diminum hari ini.

**Aturan KADAR yang dijaga:**
- Aksen adalah cairan itu sendiri; saat permukaan melewati teks, teks digambar dua kali agar kontras tetap ≥ 4,5 di tema gelap maupun terang.
- **Tarik nilainya langsung:** pengguna menarik permukaan air naik/turun secara vertikal untuk menambah/mengurangi konsumsi harian.
- Animasi gelombang cairan adalah salah satu gerak berulang yang diizinkan di KADAR (mati otomatis jika `Reduce motion` aktif).

**Perbandingan MVP vs Daily-Driver v1:**
- **MVP (`kadar.html`):** tarik permukaan atau tambah gelas, target 6/8/10/12 gelas.
- **Daily-Driver v1:** **full-screen animated wave `kadar` vertical drag**, **`+1 cup` / `-1 cup` / Custom amount sheet** (`100` / `250` / `500 ml`), **Daily goal sheet** (`6`/`8`/`10`/`12` cups atau custom ml), **Weekly 7-day history `comb`/bars sub-view**, **Drink reminder toggle & interval** (terhubung ke Notifications), dan **Daily auto-reset at midnight + live tile sync**.

---

## 2. Daftar Fitur Lengkap (Daily-Driver v1)

| Fitur | Status | Komponen & Gestur KADAR | Kebutuhan OS / HAL |
|---|---|---|---|
| Full-screen animated wave `kadar` | Core KADAR | `level` penuh layar; tarik vertikal mengubah isi real-time | Clip horizontal/vertikal di `UiPainter` / GPU |
| `+1 cup` / `-1 cup` aksi cepat | Core KADAR | Tombol di dek (`-1 cup`, `+1 cup`, `Custom`) | Simpan harian atomik |
| Custom amount sheet (`100`/`250`/`500 ml`) | Upgrade Daily-Driver | Sheet bawah pilihan cepat + kolom custom ml | Input angka keypad |
| Daily goal sheet (`6`/`8`/`10`/`12` cups / custom ml) | Core KADAR | Sheet bawah pilihan satu + input custom ml | Preferensi lokal |
| Weekly 7-day history (`comb`/bars) | Upgrade Daily-Driver | Sub-halaman dengan chevron `<`: 7 batang `comb` per hari | Riwayat 7–30 hari di storage |
| Drink reminder toggle & interval | Upgrade Daily-Driver | Saklar `On`/`Off` + interval (mis. `1 h`, `2 h`, `3 h`) | `os-hal` timer / Notifications |
| Daily auto-reset at midnight | Upgrade Daily-Driver | Reset otomatis ke `0` saat tanggal berganti, hari sebelumnya masuk arsip | Cek tanggal lokal saat resume / timer |
| Live Tile 1×1, 2×1, 2×2, 4×2 | Core KADAR | Tile menampilkan jumlah gelas/ml + mini level cairan | Sinkronisasi state tile Start |

---

## 3. Peta Halaman, Sub-Halaman, Sheet & Dek

| Layar / Sheet | Tipe | Chevron `<` | Isi Utama | Dek (y 1108–1220) |
|---|---|---|---|---|
| **Water Home** | Halaman utama | Tidak (hanya jika dari app lain) | Bidang `level` gelombang penuh layar, `numeral` besar (mis. `5 / 8 cups` atau `1,250 / 2,000 ml`), persentase & tombol info ringkas `History` / `Goal` | Kiri: `-1 cup` · Tengah: `Custom` · Kanan: `+1 cup` (aksen) |
| **Custom Amount Sheet** | Sheet bawah (radius 40) | Tidak | Preset `100 ml`, `250 ml`, `500 ml` + kolom custom ml | `Cancel` · `Add` |
| **Goal & Reminders Sheet** | Sheet bawah | Tidak | Pilihan target `6` / `8` / `10` / `12` cups atau custom ml, saklar `Reminders` (`On`/`Off`), pilihan interval (`1 h`, `2 h`, `3 h`) | `Cancel` · `Save` |
| **Weekly History** | Sub-halaman (turnstile) | Ya (kiri atas) | Grafik `comb` 7 hari terakhir (garis target horizontal), rata-rata harian, jumlah hari tercapai | `Goal` / `Close` |

---

## 4. Flow Antar-Halaman & Menu

### 4.1 Alur Utama, Tambah Cairan & Custom Amount

```mermaid
flowchart TD
    A["Water Home (Wave level + numeral)"] --> B["Drag wave surface vertically"]
    B --> B1["Update cup/ml level live"]
    B1 --> A

    A --> C["Tap +1 cup in deck"]
    C --> C1["Animate wave up (240 ms) & save"]
    C1 --> A

    A --> D["Tap -1 cup in deck"]
    D --> D1["Animate wave down (min 0) & save"]
    D1 --> A

    A --> E["Tap Custom in deck"]
    E --> F["Custom Amount Sheet (100 / 250 / 500 ml / custom)"]
    F --> F1["Add selected ml"]
    F1 --> A
```

### 4.2 Flow Goal, Reminder, History & Reset Tengah Malam

```mermaid
flowchart TD
    A["Water Home"] --> B["Open Goal & Reminders Sheet"]
    B --> B1["Pick 6/8/10/12 cups or custom ml"]
    B --> B2["Toggle Drink Reminders & interval"]
    B2 --> C{"Notifications enabled?"}
    C -- "Yes" --> D["Schedule OS reminder timer"]
    C -- "No" --> E["Show degraded notice -> Settings"]
    B1 --> A
    D --> A

    A --> F["Open Weekly History (Chevron <)"]
    F --> F1["View 7-day comb bars & average"]
    F1 --> A

    G["Midnight date change"] --> H["Archive yesterday into 7-day history"]
    H --> I["Reset today to 0 & sync Live Tile"]
```

---

## 5. Matriks Keadaan Layar (State Matrix)

| Keadaan | Visual KADAR | Teks UI (English) | Aksi di Dek |
|---|---|---|---|
| **Normal** | Gelombang `level` bergerak halus, `numeral` terbalik warna di garis isi | `5` / `of 8 cups · 1,250 ml` | `-1 cup` · `Custom` · `+1 cup` |
| **Empty (0 ml hari ini)** | Layar tanpa isi cairan (dasar `base_bg`), teks tetap jelas | `0` / `of 8 cups · Start your day` | `Custom` · `+1 cup` |
| **Loading** | Nilai tampil instan dari storage lokal (tanpa spinner panjang) | — | Normal |
| **Error** | `stateView` / inline banner jika gagal menulis riwayat harian | `Could not save water log` | `Try again` |
| **Degraded (Notif mati)** | Pita keterangan saat pengingat diaktifkan tapi izin notif mati | `Reminders are muted in Notifications.` | `Open settings` |
| **Offline** | Tidak relevan (100% lokal) | — | Normal |

---

## 6. Keterkaitan Lintas-App (Cross-App Flows)

**Titik masuk:**
- **Live Tile Start:** `1×1` (angka gelas), `2×1` (`5/8 cups`), `2×2` (mini `level` cairan + angka), `4×2` (mini `level` + ringkasan ml & target).
- **Notifikasi pengingat:** mengetuk kartu pengingat membuka Water Home.

**Tautan keluar:**
- Ke **Settings -> Notifications** untuk mengaktifkan izin pengingat minum.

---

## 7. Model Data & Kebutuhan Backend Rust

- **Penyimpanan:** file JSON kecil di storage lokal app.
- **Struktur data inti:**
  - `WaterConfig`: `{ goal_ml: u32, cup_ml: u32, reminder_on: bool, reminder_interval_min: u16 }`
  - `DailyWaterLog`: `{ date_iso: String, total_ml: u32, entries: Vec<u32> }`
- **Catatan RAM 2 GB & 60 FPS GPU:**
  - Gelombang `level` digambar menggunakan strip/quad shader atau `draw_columns` yang hemat GPU tanpa alokasi tekstur baru per frame.
  - Animasi otomatis dijeda saat layar mati, app di latar belakang, atau `Reduce motion` aktif.
