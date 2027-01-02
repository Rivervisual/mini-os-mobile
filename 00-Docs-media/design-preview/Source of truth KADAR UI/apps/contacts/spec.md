# Contacts — Daily-Driver Feature & UX Flow Spec (KADAR UI)

## 1. Tujuan & Filosofi KADAR

Contacts adalah buku alamat tunggal untuk Mini OS yang terhubung erat dengan **Phone**, **Messages**, dan **Calendar**. Dalam bahasa desain **KADAR**, komponen utamanya adalah **Petak (`blocks`)** treemap berdasarkan lama waktu bicara (pola People Windows Phone) dan **Sisir (`comb`)** untuk grafik 8 minggu waktu bicara di dalam kartu kontak.

**Minimal di MVP (referensi `08-fitur-app.md`):**
- Daftar A–Z dengan favorit di atas, atau petak menurut lama bicara
- Cari nama/nomor, tambah, ubah, hapus (hold + Undo)
- Kartu kontak dasar (nama, nomor, email, alamat, catatan, favorit)

**Upgrade ke Daily-Driver v1:**
- **Contact Card** kaya: Foto/Avatar, tombol Favourite, **multi-phone** (Mobile / Home / Work), Email, Address, **Birthday** (tersinkron ke Calendar), **Groups/Labels**, Notes, dan grafik **8-week talk chart** (`comb`)
- **Full Editor** memakai layar `editor` KADAR dengan `kbd()` dan validasi wajib nama
- **Import / Export `.vcf`** (vCard) melalui app **Files**
- **Merge duplicates sheet** otomatis mendeteksi nomor/nama serupa
- **Hold-to-Delete 800 ms** (`holdBtn`) untuk penghapusan permanen yang tidak bisa dibatalkan, plus Undo 5 detik dari daftar bila memungkinkan

---

## 2. Daftar Fitur Lengkap (Daily-Driver v1)

| Fitur | Status | Komponen & Gestur KADAR | Kebutuhan OS / HAL |
|---|---|---|---|
| List A–Z (Favourites di atas) | Core KADAR | Baris daftar 112px (56px CSS), header huruf A–Z redup 34%, Favourites disematkan teratas | `contacts.db` |
| Grid by talk time | Core KADAR | Treemap `blocks`: luas petak proporsional durasi bicara dari `calls.db`; makin terang makin sering | `contacts.db` + `calls.db` |
| Bottom Search deck | Core KADAR | Dek bawah dengan tombol **Search** yang langsung membuka keyboard & menyaring nama/nomor | Indeks pencarian in-memory |
| Contact Card lengkap | Upgrade Daily-Driver | Foto/Avatar, toggle **Favourite**, multi-phone (**Mobile**, **Home**, **Work**), Email, Address, Birthday (sync Calendar), Groups/Labels, Notes, grafik `comb` 8 minggu, aksi **Call** / **Message** / **Share** | `contacts.db`, `calls.db`, `calendar.db` |
| Full Editor (`editor` + `kbd()`) | Core KADAR | Kolom teks 128px (56–64px CSS), tombol **Save** mati sampai nama terisi, tambah baris nomor/label | Penyimpanan atomik `contacts.db` |
| Import / Export `.vcf` | Upgrade Daily-Driver | Sheet pilih file / simpan lewat intent ke app **Files**; ringkasan jumlah kontak terimpor | Parser/writer vCard 3.0/4.0 pure-Rust |
| Merge duplicates sheet | Upgrade Daily-Driver | Lembar daftar kandidat duplikat (nomor/nama sama) dengan pratinjau hasil gabung & tombol **Merge** | Logika normalisasi nomor telepon |
| Hold-to-Delete 800 ms | Core KADAR | `holdBtn` merah di bawah Editor/Card; lepas sebelum 800 ms = batal; konfirmasi lewat `sheet` + `holdBtn` 800 ms atau pindah ke Trash (status inline) | `contacts.db` transaksi aman |
| Hold sheet pada baris daftar | Core KADAR | Menu tekan lama 416px: **Call**, **Message**, **Favourite/Unfavourite**, **Delete** | Jembatan Phone & Messages |

---

## 3. Peta Halaman, Sub-Halaman, Sheet & Dek

Aturan tata letak KADAR (720×1280 perangkat / 360×640 CSS):
- **Judul / Kepala:** y 48–192 (tanpa chevron `<` di halaman utama)
- **Dek bawah:** tinggi 112px (56px CSS), target sentuh minimal 88px (44px CSS)
- **Chevron `<`:** hanya tampil di **Contact Card** dan sub-halaman yang dibuka dari app lain (tidak di Editor karena sudah ada **Cancel** dan **Save**).

| Layar / Sheet | Tipe | Chevron `<` | Isi Utama | Aksi Dek (tinggi 112px / 56px CSS) |
|---|---|---|---|---|
| **Contacts List / Grid** | Halaman utama | Tidak | Toggle tampilan **List (A–Z)** / **Grid (Talk time)**, Favourites di atas, menu **More** (Import/Export, Merge duplicates) | **Search**, **New contact** |
| **Search Overlay** | Mode dek aktif | Tidak | Kolom ketik + `kbd()` di bawah, hasil tersaring real-time nama/nomor | **Close** (kembali ke List/Grid) |
| **Contact Card** | Sub-halaman detail | Ya | Foto/Avatar, nama, badge **Favourite**, tombol **Call** / **Message** / **Share**, multi-phone, Email, Address, Birthday (tautan Calendar), Groups/Labels, Notes, grafik **8-week talk chart** (`comb`) | **Edit** (utama), **More** |
| **Contact Editor** | Layar `editor` + `kbd()` | Tidak (ada Cancel/Save) | Foto/Avatar picker, Name (wajib), multi-phone + label (Mobile/Home/Work), Email, Address, Birthday picker, Groups/Labels, Notes, `holdBtn` **Delete contact** (mode edit) | **Cancel**, **Save** (mati jika nama kosong) |
| **Import / Export `.vcf` Sheet** | Sheet bawah | Tidak | Pilihan **Import from .vcf** (buka Files) dan **Export all to .vcf** (simpan via Files) | **Cancel** |
| **Merge Duplicates Sheet** | Sheet bawah | Tidak | Daftar pasangan kontak duplikat, centang pilih, pratinjau field gabungan | **Cancel**, **Merge selected** |
| **List Hold Sheet** | Menu tekan lama (416px) | Tidak | Baris 96px: **Call**, **Message**, **Toggle favourite**, **Delete** | (menempel di baris yang ditahan) |

---

## 4. Flow Antar-Halaman & Menu

### 4.1 Alur Utama: List/Grid, Search & Contact Card

```mermaid
flowchart TD
    A["Contacts Start (List A-Z / Grid)"] --> B{"Aksi pengguna"}
    B -->|"Toggle view"| V["Ganti List A-Z atau Grid Talk Time"]
    V --> A
    B -->|"Ketuk Search di dek"| S["Buka Keyboard & saring nama/nomor"]
    S -->|"Ketuk hasil"| CC["Contact Card"]
    B -->|"Ketuk kontak"| CC
    B -->|"Tahan baris 550 ms"| HS["Hold Sheet: Call, Message, Favourite, Delete"]
    HS -->|"Delete"| UNDO["Pindah ke Trash + status inline"]
    CC --> C1["Call -> Phone Active Call"]
    CC --> C2["Message -> Messages Thread"]
    CC --> C3["Share -> Share Sheet (vCard teks)"]
    CC --> C4["Birthday -> buka tanggal di Calendar"]
    CC --> C5["Edit -> Contact Editor"]
```

### 4.2 Alur Editor, Simpan & Hold-to-Delete 800 ms

```mermaid
flowchart TD
    E0["New contact atau tombol Edit"] --> ED["Contact Editor (editor + kbd)"]
    ED --> F1["Isi Name (wajib)"]
    ED --> F2["Tambah multi-phone: Mobile, Home, Work"]
    ED --> F3["Isi Email, Address, Birthday, Groups, Notes"]
    F1 --> VAL{"Name terisi?"}
    VAL -->|"Tidak"| DIS["Tombol Save mati (fg_ter)"]
    VAL -->|"Ya"| EN["Tombol Save aktif (aksen)"]
    EN -->|"Save"| SAV["Simpan ke contacts.db + sync Birthday ke Calendar"]
    SAV --> BACK["Kembali ke Contact Card / List"]
    ED -->|"Mode Edit: Hold-to-Delete"| HB{"Tahan 800 ms?"}
    HB -->|"Lepas sebelum 800 ms"| ED
    HB -->|"Penuh 800 ms"| DEL["Hapus permanen / pindah ke Trash + status inline"]
    DEL --> BACK
```

### 4.3 Alur Import/Export `.vcf` & Merge Duplicates

```mermaid
flowchart TD
    M0["Menu More di Contacts"] --> OP{"Pilih alat"}
    OP -->|"Import / Export .vcf"| VS["vCard Sheet"]
    VS -->|"Import from .vcf"| FI["Buka File Picker di Files"]
    FI --> PARSE{"File valid?"}
    PARSE -->|"Ya"| IMP["Impor kontak -> status inline jumlah berhasil"]
    PARSE -->|"Tidak"| ERR["Error state: Invalid vCard file"]
    VS -->|"Export to .vcf"| EXP["Simpan .vcf lewat Files -> status inline tersimpan"]
    OP -->|"Merge duplicates"| MD{"Ada duplikat?"}
    MD -->|"Tidak"| NONE["stateView: No duplicates found"]
    MD -->|"Ya"| LIST["Daftar kandidat duplikat + pratinjau"]
    LIST -->|"Merge selected"| MRG["Gabung field & simpan ke contacts.db"]
    MRG --> A["Kembali ke Contacts List"]
```

---

## 5. Matriks Keadaan Layar (State Matrix)

| Keadaan | Layar Terkait | Judul & Salinan UI (Inggris) | Aksi Dek / Pemulihan |
|---|---|---|---|
| **Normal** | List / Grid / Card | Daftar A–Z atau treemap `blocks` sesuai data asli `contacts.db` | **Search**, **New contact** |
| **Empty** | List / Grid | **"No contacts yet"** — "Add someone or import a .vcf file from Files." | **New contact**, **Import .vcf** |
| **Empty (Search)** | Search Overlay | **"No matching contacts"** — "Try a different name or phone number." | **Clear search** |
| **Loading** | Import `.vcf` / Scan duplicates | Petak berkedip (`shimmer`) + **"Reading contacts..."** | **Cancel** |
| **Error** | Import `.vcf` gagal | **"Could not import file"** — "This file is not a valid vCard. Choose another file." | **Try again** |
| **Degraded (No talk history)** | Contact Card (8-week chart) | Grafik `comb` kosong dengan tanda **"—"** dan teks **"No call history yet"** | Normal (aksi Call/Message tetap aktif) |
| **Offline** | Semua layar | Tidak terdampak — seluruh data kontak tersimpan lokal di perangkat | Normal |

---

## 6. Keterkaitan Lintas-App (Cross-App Flows)

- **Live Tile (Start):**
  - `1×1`: Ikon orang / jumlah kontak favorit.
  - `2×1`: Jumlah kontak + nama yang paling sering dihubungi.
  - `2×2`: Mosaik `blocks` kotak-kotak (gaya People WP) — makin terang makin sering bicara.
  - `4×2`: Mosaik + nama 2 kontak favorit terbaru.
- **Entry Points (Masuk):**
  - Dari **Phone**: tab **People**, ketuk baris di **Recents**, atau **Add to contacts**.
  - Dari **Messages**: ketuk nama di header chat untuk membuka **Contact Card**.
  - Dari **Files**: ketuk file `.vcf` untuk menawarkan impor ke Contacts.
  - Dari **Search (Cari semua)**: ketuk hasil orang.
- **Outgoing Links (Keluar):**
  - Ke **Phone**: tombol **Call** pada nomor (Mobile/Home/Work).
  - Ke **Messages**: tombol **Message**.
  - Ke **Calendar**: ketuk **Birthday** di Contact Card untuk melompat ke tanggal ulang tahun (sinkron otomatis saat disimpan).
  - Ke **Files**: **Import / Export `.vcf`**.

---

## 7. Model Data & Kebutuhan Backend Rust

- **Penyimpanan lokal:**
  - `contacts.db` (SQLite atau store biner terindeks di `/var/lib/minios/contacts/`):
    - `contacts`: `id`, `display_name`, `avatar_path`, `is_favourite`, `birthday` (ISO `YYYY-MM-DD`, opsional), `notes`, `updated_at`.
    - `contact_phones`: `id`, `contact_id`, `label` (`Mobile`/`Home`/`Work`/custom), `number`, `normalized_e164`.
    - `contact_emails`: `id`, `contact_id`, `email`.
    - `contact_addresses`: `id`, `contact_id`, `address`.
    - `contact_groups`: `contact_id`, `group_name`.
  - Sinkronisasi **Birthday** ke `calendar.db` sebagai acara tahunan *read-only* bertanda sumber `contacts:<id>`.
- **OS / HAL Traits:**
  - Menggunakan modul filesystem aman untuk membaca/menulis `.vcf` melalui intent **Files** (tidak membuka path sembarangan di luar izin).
- **Catatan Performa (2 GB RAM / 60 FPS GPU):**
  - Tata letak **Grid by talk time** memakai fungsi murni `treemap()` dari `mini-ui-kit` sehingga bisa dihitung sekali saat data berubah dan dirender langsung lewat `DrawList`.
  - Grafik **8-week talk chart** memakai `draw_columns` GPU (8 batang).
  - Foto avatar di-resize ke thumbnail maksimal 192×192 px saat disimpan agar konsumsi tekstur GPU tetap rendah.
