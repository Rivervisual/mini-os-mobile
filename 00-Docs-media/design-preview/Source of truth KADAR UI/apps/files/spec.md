# Files — Daily-Driver Feature & UX Flow Spec (KADAR UI)

## 1. Tujuan & Filosofi KADAR

Files di Mini OS memakai bahasa visual **Petak (`blocks`)** sebagai identitas utama (luas kotak = ukuran file/folder secara proporsional) dan **Lintasan (`track`)** untuk mode daftar. Dengan pendekatan ini, pengguna langsung melihat file/folder mana yang paling menghabiskan ruang penyimpanan tanpa membaca angka satu per satu.

- **Minimal di MVP:** hanya browsing satu root (Internal Storage), tampilan Blocks/List dasar, Trash sederhana, dan viewer baca-saja (tanpa edit teks, tanpa filter tipe, tanpa ekstraksi `.zip` / install `.apk`).
- **Upgrade ke Daily-Driver v1:** dukungan multi-storage (Internal Storage, microSD, USB OTG), breadcrumb interaktif, pencarian dalam folder + filter tipe, pengurutan, Large files, Trash lengkap (Restore, Hold Delete Forever, Empty Trash), multi-select penuh (Move/Copy → Paste here dengan progress bar untuk transfer besar, Share, Rename, Compress `.zip`, Details/Hash), File Viewer lengkap (termasuk inline edit teks sederhana, ekstraksi `.zip`, dan install `.apk` via DockDroid), serta sheet **Open With** + toggle default.

---

## 2. Daftar Fitur Lengkap (Daily-Driver v1)

| Fitur | Status | Komponen & Gestur KADAR | Kebutuhan OS / HAL |
|---|---|---|---|
| **Blocks (treemap) & List view** | Core KADAR | `blocks` (treemap proporsional ukuran) & `track` (baris daftar dengan bar kapasitas), toggle di dek | Pembacaan `std::fs::metadata` asinkron + kalkulasi `treemap` murni |
| **Storage Switcher** | Upgrade Daily-Driver | Lembar pilihan dari judul/header: `Internal storage`, `microSD`, `USB OTG` (dengan bar sisa ruang) | Enumerasi mount point `/storage`, `/mnt/sdcard`, `/mnt/otg` via `os-hal` |
| **Interactive Breadcrumb** | Core KADAR | Deretan path horizontal tepat di bawah judul; tiap segmen bisa diketuk untuk lompat ke folder atas | Stack path aktif di state Files |
| **In-folder Search** | Upgrade Daily-Driver | Kolom teks di atas daftar / tombol kaca pembesar di dek; hasil langsung menyaring isi folder aktif | Indeks/scan rekursif ringan ber-debounce (dibatalkan saat query berubah) |
| **Type Filter** | Upgrade Daily-Driver | Pilihan satu di baris chip/sheet: `All`, `Images`, `Videos`, `Audio`, `Docs`, `APK` | Klasifikasi ekstensi & MIME dasar |
| **Sort Sheet** | Core KADAR | Lembar pilihan: `Size`, `Name`, `Date`, `Type` (ascending/descending) | Sorting in-memory pada daftar entri ter-cache |
| **New Folder** | Core KADAR | Layar isian (`editor`) dengan validasi nama unik; tombol `Create` di dek | `std::fs::create_dir` |
| **Large Files** | Core KADAR | Sub-halaman `Large files` menampilkan file terbesar lintas folder dengan `blocks` / `track` | Background scanner ukuran file dengan batas RAM aman |
| **Trash (Restore, Hold Delete Forever, Empty Trash)** | Upgrade Daily-Driver | Sub-halaman `Trash`; `Restore` sekali ketuk + status inline; `Delete forever` & `Empty trash` pakai `holdBtn` 800 ms | Direktori `.Trash/` + metadata asal file (JSON) |
| **Multi-Select Mode** | Core KADAR | Tahan file/folder untuk mulai memilih; judul berubah menjadi jumlah item terpilih (`3 selected`), tombol tutup di kiri atas, aksi pindah ke dek | State seleksi `HashSet<PathBuf>` |
| **Move / Copy → Paste Here** | Upgrade Daily-Driver | Pilih item → `Move` / `Copy` → navigasi ke folder tujuan → `Paste here` di dek (`Cancel` tetap ada sampai selesai). Transfer besar menampilkan progress bar (`track`) | Worker thread I/O non-blocking dengan buffer tetap & pembatalan |
| **Share, Rename, Compress `.zip`** | Upgrade Daily-Driver | `Share` lewat sheet intent sistem; `Rename` lewat `editor`; `Compress` membuat `.zip` di folder aktif dengan progress | Encoder `.zip` murni Rust (atau `zip` crate tanpa C bloat) |
| **Details / Hash** | Upgrade Daily-Driver | Lembar detail: ukuran, path, tanggal ubah, izin, checksum `SHA-256` (opsional tombol `Calculate hash`) | Streaming hash reader agar tidak memuat file besar ke RAM |
| **File Viewer: PDF** | AOSP Parity | Penampil PDF penuh dengan geser/tarik antar halaman (`page drag`), indikator halaman di atas | Decoder PDF ringan/rendering tile per halaman |
| **File Viewer: Text + Inline Edit** | Upgrade Daily-Driver | Viewer teks monospace + tombol `Edit` di dek untuk edit sederhana dan `Save` | Baca/tulis file UTF-8 dengan batas ukuran aman (mis. <= 2 MB untuk edit) |
| **File Viewer: Image** | Core KADAR | Tampilan gambar layar penuh, zoom cubit/ketuk ganda, aksi `Share` / `Open with` / `Delete` | Decoder gambar + upload tekstur GPU terbatas |
| **File Viewer: Audio / Video** | Core KADAR | Kontrol putar/jeda, scrubber `track`, durasi; opsi `Open with` untuk player penuh | Jembatan media `os-hal` / intent ke Music |
| **File Viewer: Zip Preview & Extract Here** | Upgrade Daily-Driver | Daftar isi arsip tanpa ekstrak penuh; tombol `Extract here` di dek dengan progress | Zip reader streaming + proteksi path traversal (Zip Slip) |
| **`.apk` Install via DockDroid** | AOSP Parity | Layar konfirmasi info paket `.apk` + tombol `Install` yang memanggil `dockdroid` CLI/CTL | `/run/dockdroid/ctl` & verifikasi signature/storage |
| **Open With Sheet + Always Default** | AOSP Parity | Lembar pilihan app kompatibel (native & Android via DockDroid) + saklar `Always use this app` | Penyimpanan asosiasi MIME di `/var/lib/minios/mime_defaults.json` |

---

## 3. Peta Halaman, Sub-Halaman, Sheet & Dek

Aturan umum: tinggi dek minimal 112 px perangkat (56 px CSS, sasaran sentuh minimal 88 px perangkat / 44 px CSS). **Chevron `<`** hanya tampil di sub-halaman, penampil file, atau saat Files dibuka dari app lain — tidak di root pertama Files dan tidak saat mode editor/multi-select yang sudah memiliki `Cancel` / tutup.

1. **Root / Folder View (`Blocks` atau `List`)**
   - Header: judul folder aktif (ketuk untuk **Storage Switcher**), keterangan jumlah item & sisa ruang, breadcrumb interaktif di bawah judul.
   - Isi: petak `blocks` atau daftar `track` + chip filter tipe (`All / Images / Videos / Audio / Docs / APK`).
   - Dek (2 baris opsional saat mode aktif): `Search`, `Sort`, `View` (`Blocks`/`List`), `More` (`New folder`, `Large files`, `Trash`).
2. **Multi-Select Mode (di atas Folder View)**
   - Header: `X selected`, tombol tutup (`X`) di kiri atas.
   - Dek: `Move`, `Copy`, `Share`, `More` (`Rename` jika 1 item, `Compress`, `Details`, `Delete`).
3. **Paste Mode (di atas Folder View tujuan)**
   - Header: breadcrumb tujuan tetap interaktif.
   - Dek: `Paste here` (aksen utama) dan `Cancel`. Jika transfer besar sedang berjalan, kartu progress `track` muncul di atas dek dengan tombol `Cancel`.
4. **Search & Filter View**
   - Keyboard langsung terbuka; hasil tersaring real-time di dalam folder aktif.
   - Dek: chip filter tipe & `Done`.
5. **Large Files View** (pakai chevron `<`)
   - Daftar file terbesar di penyimpanan aktif, dirender sebagai `blocks` / `track`.
   - Dek: `Sort`, `View`, `Clean up` (pindah ke Trash dengan multi-select).
6. **Trash View** (pakai chevron `<`)
   - Daftar item terhapus dengan usia ("Deleted 2 days ago").
   - Dek: `Empty trash` (`holdBtn` 800 ms, teks merah).
   - Ketuk/tahan item: `Restore` (status inline) atau `Delete forever` (`holdBtn` 800 ms).
7. **File Viewer** (pakai chevron `<`)
   - Konten sesuai tipe: PDF (page drag), Text (toggle `Edit`/`Save`), Image, Audio/Video, Zip (daftar isi + `Extract here`), APK (info + `Install`).
   - Dek: aksi utama sesuai tipe (`Edit` / `Extract here` / `Install` / `Play`), `Open with`, `Share`, `Delete`.
8. **Sheets & Modals**
   - `Storage Switcher Sheet`: Internal storage, microSD, USB OTG.
   - `Sort Sheet`: Size, Name, Date, Type.
   - `Open With Sheet`: daftar app + saklar `Always use this app`.
   - `Details / Hash Sheet`: metadata file + `Calculate SHA-256`.
   - `Long-Press Menu`: `Open with`, `Rename`, `Move`, `Copy`, `Compress`, `Details`, `Delete` (ke Trash + Undo).

---

## 4. Flow Antar-Halaman & Menu

### 4.1 Flow Utama Navigasi, Multi-Select & Transfer

```mermaid
flowchart TD
    A["Files Root (Blocks / List)"] --> B{"Aksi Pengguna"}
    B -->|"Ketuk judul"| C["Storage Switcher Sheet"]
    C --> A
    B -->|"Ketuk breadcrumb"| A
    B -->|"Ketuk Sort"| D["Sort Sheet (Size / Name / Date / Type)"]
    D --> A
    B -->|"Ketuk Search / Filter"| E["In-Folder Search & Type Filter"]
    E --> A
    B -->|"Ketuk More"| F["More Sheet"]
    F --> G["New Folder (editor)"]
    F --> H["Large Files View"]
    F --> I["Trash View"]
    B -->|"Tahan file / folder"| J["Multi-Select Mode"]
    J --> K{"Aksi Multi-Select"}
    K -->|"Move / Copy"| L["Paste Mode (navigasi tujuan)"]
    L --> M["Paste Here"]
    M --> N{"Ukuran transfer besar?"}
    N -->|"Ya"| O["Progress Bar (non-blocking)"]
    N -->|"Tidak"| A
    O --> A
    K -->|"Compress"| P["Compress to .zip + Progress"]
    P --> A
    K -->|"Rename (1 item)"| Q["Editor Rename"]
    K -->|"Details / Hash"| R["Details & SHA-256 Sheet"]
    K -->|"Share"| S["System Share Sheet"]
```

### 4.2 Flow File Viewer, Open With & Install APK

```mermaid
flowchart TD
    A["Ketuk File"] --> B{"Tipe File?"}
    B -->|"PDF"| C["PDF Viewer (page drag)"]
    B -->|"Text"| D["Text Viewer"]
    D --> E["Inline Edit & Save"]
    B -->|"Image"| F["Image Viewer (zoom)"]
    B -->|"Audio / Video"| G["Media Preview & Scrubber"]
    B -->|"ZIP"| H["Zip Contents Preview"]
    H --> I["Extract Here + Progress"]
    B -->|"APK"| J["APK Info & Install via DockDroid"]
    J --> K{"DockDroid aktif?"}
    K -->|"Ya"| L["Install Progress & Result"]
    K -->|"Tidak"| M["Degraded: Start DockDroid First"]
    C --> N["Dek: Open With / Share / Delete"]
    D --> N
    F --> N
    G --> N
    H --> N
    N -->|"Open with"| O["Open With Sheet + Always Default Toggle"]
```

### 4.3 Flow Hapus, Trash & Kondisi Galat

```mermaid
flowchart TD
    A["Delete dari Menu / Viewer"] --> B["Pindah ke Trash"]
    B --> C["Pindah ke Trash (status inline)"]
    C -->|"Ketuk Undo"| D["Item Kembali ke Folder Asal"]
    C -->|"Waktu habis"| E["Item Tetap di Trash"]
    E --> F["Trash View"]
    F --> G{"Aksi di Trash"}
    G -->|"Restore"| H["Kembali ke Lokasi Asal + status inline"]
    G -->|"Delete forever"| I["Hold Delete Forever (800 ms)"]
    I -->|"Lepas < 800 ms"| F
    I -->|"Penuh 800 ms"| J["Hapus Permanen"]
    G -->|"Empty trash"| K["Hold Empty Trash (800 ms)"]
    K -->|"Penuh 800 ms"| J
    J --> L{"Ruang cukup / Izin ada?"}
    L -->|"Galat izin / Read-only"| M["stateView / degradedBanner: Explain + Retry / Cancel"]
    L -->|"Sukses"| F
```

---

## 5. Matriks Keadaan Layar (State Matrix)

| Keadaan | Visual & Ikon (`stateView`) | Judul & Copy (UI English) | Aksi di Dek |
|---|---|---|---|
| **Normal** | `blocks` atau `track` penuh data asli | Nama folder + `"12 items · 1.4 GB free"` | `Search`, `Sort`, `View`, `More` |
| **Empty (Folder)** | Ikon folder 192 px, rata tengah | `"This folder is empty"` / `"Create a folder or copy files here."` | `New folder` |
| **Empty (Trash)** | Ikon trash 192 px, rata tengah | `"Trash is empty"` / `"Deleted files stay here until you remove them."` | *(kosong, kembali lewat `<`)* |
| **Empty (Search)** | Ikon kaca pembesar 192 px | `"No matching files"` / `"Try another word or clear the filter."` | `Clear filter` |
| **Loading** | Petak `blocks` berkedip (1100 ms) | `"Loading files..."` | `Cancel` (jika scan besar) |
| **Error (I/O / Permission)** | Ikon peringatan 192 px | `"Cannot open this folder"` / `"Storage is busy or access was denied."` | `Retry` |
| **Degraded (OTG/SD Unmounted)** | Ikon storage 192 px | `"Drive disconnected"` / `"Reconnect the drive to browse its files."` | `Internal storage` |
| **Degraded (DockDroid Off for APK)** | Ikon Android/box 192 px | `"Android runtime is off"` / `"Turn on Android apps in Settings to install this APK."` | `Open Settings` |
| **Offline** | Sama seperti Normal (Files lokal 100% offline) | Tanpa peringatan; hanya `Share` ke layanan jaringan yang tidak tersedia | Normal |

---

## 6. Keterkaitan Lintas-App (Cross-App Flows)

- **Live Tile (Start):**
  - `1×1`: Ikon Files.
  - `2×1`: Sisa ruang bebas (mis. `"4.2 GB free"`).
  - `2×2`: Mini `blocks` 4 kategori terbesar (`Photos`, `Videos`, `Apps`, `Docs`).
  - `4×2`: Mini `blocks` + 2 file terbaru/terbesar yang bisa langsung diketuk.
- **Cari Semua (Global Search):** menampilkan hasil file berdasarkan nama/ekstensi; ketuk langsung membuka folder atau **File Viewer** dengan chevron `<`.
- **Intent Masuk dari App Lain:**
  - `Share / Save to Files` dari browser Android, Camera, atau Recorder.
  - File picker (pilih foto/dokumen/APK) dengan tombol `Cancel` di dek.
- **Tautan Keluar:**
  - Buka audio → `Music`, buka gambar → `Photos` (via `Open with`), install `.apk` → `DockDroid`, buka Settings saat DockDroid mati.

---

## 7. Model Data & Kebutuhan Backend Rust

- **Model Data:**
  - `FileEntry`: `{ path: PathBuf, name: String, is_dir: bool, size: u64, modified: u64, kind: FileKind }`
  - `TrashMeta` (`.Trash/.meta.json`): `{ id, original_path, deleted_at, size }`
  - `MimeDefaults` (`/var/lib/minios/mime_defaults.json`): `HashMap<String, String>` (extension/MIME → app id)
- **OS / HAL Traits:**
  - `os_hal::storage::list_mounts() -> Vec<StorageVolume>` (kapasitas total, bebas, tipe Internal/SD/OTG, status read-only).
  - Worker thread terpisah untuk `scan_large_files`, `copy_move_batch`, `compress_zip`, `extract_zip`, dan `sha256_file` dengan kanal progress & `AtomicBool` cancel.
- **Catatan 2 GB RAM / 60 FPS GPU:**
  - Dilarang melakukan I/O filesystem di dalam `gambar()` / `render()`. Semua daftar file di-cache di state; `treemap` adalah perhitungan murni tanpa alokasi berulang.
  - Hash SHA-256, zip/unzip, dan copy/move wajib memakai streaming buffer tetap (mis. 64 KB) agar puncak RAM tetap rendah.
  - Thumbnail gambar di `blocks` dibatasi ukuran maksimum dan di-decode di background thread sebelum di-upload ke tekstur GPU.
