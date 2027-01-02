# Notes — Daily-Driver Feature & UX Flow Spec (KADAR UI)

> Target: Mini OS native Rust (`os-ui`, `os-hal`), resolusi acuan 720×1280 (skala `lebar / 720`), 60 FPS GPU (`DrawList`). Bahasa prosa: Indonesia; label UI: Inggris sesuai keputusan KADAR 2026-12-24.

## 1. Tujuan & Filosofi KADAR

**Komponen utama KADAR:** `blocks` (tata letak `treemap` di mana luas setiap petak sebanding dengan panjang teks catatan) sebagai identitas visual khas Notes, dipadukan dengan opsi **Compact List** untuk navigasi cepat saat catatan sudah sangat banyak.

**Aturan KADAR yang dijaga:**
- Aksen menunjukkan kepadatan/status (catatan yang di-pin memakai penanda jelas, catatan pendek lebih redup, tombol `New note` di dek).
- Tanpa tombol Back/Start di dek; kembali lewat geser tepi kiri/kanan (> 54 px). Chevron `<` muncul di Editor catatan.
- Catatan kosong otomatis dibuang saat ditutup (aturan jujur: tidak memenuhi layar dengan petak kosong).

**Perbandingan MVP vs Daily-Driver v1:**
- **MVP (`kadar.html`):** batas 500 karakter, hanya tampilan petak `treemap`, tanpa pin, tanpa folder/tag, tanpa checklist, tanpa Undo/Redo ketik, tanpa Find di dalam catatan, tanpa ekspor.
- **Daily-Driver v1:** batas 500 karakter dihapus menjadi **editor tak terbatas yang dapat digulir**, **View switcher (`Treemap` vs `Compact List`)**, **Pin catatan penting ke atas**, **Folder / Tag filter sheet**, **In-note Checklist toggle** (campuran teks + checkbox), **Undo/Redo ketik + Find inside note + Word/Char counter**, **Auto-save & auto-discard empty**, **Export/Share `.txt` / `.md`**, serta **Hold note sheet** (`Pin`, `Move folder`, `Copy`, `Share`, `Delete` + Undo).

---

## 2. Daftar Fitur Lengkap (Daily-Driver v1)

| Fitur | Status | Komponen & Gestur KADAR | Kebutuhan OS / HAL |
|---|---|---|---|
| Editor tak terbatas (scrollable) | Upgrade Daily-Driver | Layar penuh dengan keyboard KADAR, scroll mulus | Text buffer efisien (`String`/gap buffer) |
| View switcher: Treemap vs Compact List | Upgrade Daily-Driver | Tombol di dek / sheet: `blocks` (`treemap`) atau baris ringkas 96 px | Fungsi tata letak `treemap` murni di `os-ui` |
| Pin catatan penting ke atas | Upgrade Daily-Driver | Tanda pin + ditempatkan di grup teratas | Flag `pinned: bool` di storage |
| Folder / Tag filter sheet | Upgrade Daily-Driver | Sheet bawah pilihan satu (`All`, `Pinned`, folder/tag, `Create folder`) | Relasi `folder_id` / `tags` |
| In-note Checklist toggle | Upgrade Daily-Driver | Toggle baris teks ↔ checkbox di toolbar atas keyboard | Parsing baris `- [ ]` / `- [x]` |
| Undo / Redo ketik | Upgrade Daily-Driver | Tombol di bilah editor saat mengetik | Riwayat snapshot/diff in-memory |
| Find inside note | Upgrade Daily-Driver | Baris pencarian kecil di dalam editor + lompat kecocokan | Pencarian string non-blocking |
| Word / Char counter | Upgrade Daily-Driver | Keterangan redup (`fg_ter`) di bawah judul/toolbar | Kalkulasi ringan per debounce |
| Auto-save & auto-discard empty | Core KADAR | Simpan otomatis saat jeda mengetik / keluar; buang bila kosong | Write atomik ke disk |
| Export / Share `.txt` / `.md` | AOSP Parity | Sheet ekspor ke app **Files** atau Share sheet | Abstraksi clipboard / Files intent |
| Hold note sheet | Core KADAR | Tekan lama 550 ms -> menu tekan lama (`Pin`, `Move folder`, `Copy`, `Share`, `Delete` via Archive/Trash sheet) | Timer long-press + status inline |
| Live Tile 1×1, 2×1, 2×2, 4×2 | Core KADAR | Tile menampilkan jumlah catatan, judul pin terbaru, atau mini treemap | Sinkronisasi state tile Start |

---

## 3. Peta Halaman, Sub-Halaman, Sheet & Dek

| Layar / Sheet | Tipe | Chevron `<` | Isi Utama | Dek (y 1108–1220) |
|---|---|---|---|---|
| **Notes Home** | Halaman utama | Tidak (hanya jika dari app lain) | Grup `Pinned` (jika ada) + `Treemap` (`blocks`) atau `Compact List` scrollable; label folder aktif di bawah judul | Kiri: `Folders` · Tengah: `View` (Treemap/List) · Kanan: `New note` (aksen) |
| **Folder / Tag Switcher** | Sheet bawah (radius 40) | Tidak | Pilihan satu folder/tag (`All`, `Pinned`, folder buatan) + `Create folder` | `Cancel` |
| **Create / Rename Folder** | Sheet bawah | Tidak | Kolom teks nama folder (keyboard KADAR) | `Cancel` · `Save` |
| **Note Editor** | Sub-halaman (turnstile) | Ya (kiri atas) | Judul opsional (baris pertama), meta (`142 words · 890 chars` + status `Saved`), isi teks/checklist scrollable, bilah mini `Undo`, `Redo`, `Checklist`, `Find`, `More` | Keyboard KADAR (saat mengetik) atau `Share` / `Checklist` / `More` |
| **Find in Note Bar** | Bar melayang di editor | Tidak | Kolom teks kata kunci + jumlah hasil + tombol naik/turun + tutup | Keyboard KADAR |
| **Hold Note Menu** | Menu tekan lama (lebar 416 px) | Tidak | `Pin / Unpin`, `Move folder`, `Copy text`, `Share / Export`, `Delete` | Tidak ada |
| **Export / Share Sheet** | Sheet bawah | Tidak | Pilihan: `Copy text`, `Export as .txt`, `Export as .md` (pilih lokasi di Files) | `Cancel` |

---

## 4. Flow Antar-Halaman & Menu

### 4.1 Alur Utama, Ganti Tampilan & Folder

```mermaid
flowchart TD
    A["Notes Home (Treemap / Compact List)"] --> B["Tap New note in deck"]
    A --> C["Tap existing note block or row"]
    A --> D["Tap View toggle (Treemap / List)"]
    A --> E["Tap Folders in deck"]

    B --> F["Note Editor (Empty draft)"]
    C --> G["Note Editor (Existing note)"]
    F --> H{"Text empty on close?"}
    H -- "Yes" --> I["Auto-discard draft silently"]
    H -- "No" --> J["Auto-save & return"]
    I --> A
    J --> A
    G --> J

    D --> A

    E --> K["Folder / Tag Switcher Sheet"]
    K --> K1["Filter by All / Pinned / Folder"]
    K --> K2["Create folder"]
    K1 --> A
    K2 --> A
```

### 4.2 Flow Editor, Checklist, Find, Export & Hold Menu

```mermaid
flowchart TD
    A["Note Editor"] --> B["Type with KADAR keyboard"]
    B --> B1["Auto-save + update word/char counter"]
    A --> C["Tap Undo / Redo"]
    A --> D["Tap Checklist toggle"]
    D --> D1["Toggle line checkbox mode"]
    A --> E["Tap Find inside note"]
    E --> E1["Highlight matches & jump next/prev"]

    F["Notes Home"] --> G["Long-press note (550 ms)"]
    G --> H["Hold Note Menu"]
    H --> H1["Pin / Unpin -> Move to top"]
    H --> H2["Move folder -> Folder Sheet"]
    H --> H3["Copy -> Clipboard + inline row status Copied"]
    H --> H4["Share / Export (.txt / .md)"]
    H --> H5["Delete -> Confirm Sheet (Move to Trash / holdBtn 800ms)"]
    H1 --> F
    H2 --> F
    H3 --> F
    H4 --> F
    H5 --> F
```

### 4.3 Jalur Error & Degraded

```mermaid
flowchart TD
    A["Auto-save / Export note"] --> B{"Storage write success?"}
    B -- "Yes" --> C["Status shows Saved"]
    B -- "No (disk full / error)" --> D["Keep draft in RAM + inline header error banner"]
    D --> E["User taps Retry or Export to another folder"]
    E --> A
```

---

## 5. Matriks Keadaan Layar (State Matrix)

| Keadaan | Visual KADAR | Teks UI (English) | Aksi di Dek |
|---|---|---|---|
| **Normal** | Petak `treemap` proporsional atau `Compact List`, grup `Pinned` di atas | `Notes` / `12 notes` | `Folders` · `View` · `New note` |
| **Empty** | `stateView` ikon catatan 192 px rata tengah | `No notes yet` / `Capture a thought or checklist.` | `Folders` · `New note` |
| **Loading** | Petak berkedip (`1100 ms`) saat memuat indeks besar | `Loading notes...` | Terkunci sementara |
| **Error** | `stateView` ikon peringatan 192 px | `Could not save note` / `Free some storage and try again.` | `Try again` |
| **Degraded** | Jika ekspor ke Files gagal izin/ruang | `Export unavailable. Text copied to clipboard.` | `Done` |
| **Offline** | Tidak relevan (100% lokal) | — | Normal |

---

## 6. Keterkaitan Lintas-App (Cross-App Flows)

**Titik masuk:**
- **Live Tile Start:** `1×1` (jumlah catatan), `2×1` (jumlah + `Notes`), `2×2` (cuplikan catatan di-pin atau mini treemap), `4×2` (2 catatan terbaru + mini treemap).
- **Cari semua (Global Search):** mencari judul dan isi teks catatan; ketuk hasil membuka Editor dengan chevron `<`.
- **Share dari app lain:** teks yang dibagikan dari app Android/DockDroid atau clipboard dapat disimpan sebagai catatan baru.

**Tautan keluar:**
- Ke **Files:** menyimpan hasil ekspor `.txt` atau `.md`.
- Ke **Clipboard:** aksi `Copy` menyalin isi teks.
- Ke **Tasks:** (opsional) mengubah item checklist menjadi tugas.

---

## 7. Model Data & Kebutuhan Backend Rust

- **Penyimpanan:** file `.md`/`.txt` per catatan atau SQLite/JSON terindeks agar beban RAM kecil saat catatan panjang.
- **Struktur data inti:**
  - `NoteFolder`: `{ id: u64, name: String }`
  - `Note`: `{ id: u64, folder_id: Option<u64>, title: String, body: String, pinned: bool, char_count: usize, word_count: usize, updated_at: i64 }`
- **Algoritma `treemap`:** fungsi murni (mudah dites unit test) dengan pembatasan jumlah petak teratas + scroll agar ukuran petak tetap terbaca minimal 88×88 px.
- **Catatan RAM 2 GB & 60 FPS GPU:**
  - Untuk catatan sangat panjang, editor memotong layout baris yang terlihat saja saat menggambar (`DrawList`), bukan merasterisasi seluruh dokumen.
  - Tidak ada I/O disk di `render()`.
