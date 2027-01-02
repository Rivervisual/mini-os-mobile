# Photos — Daily-Driver Feature & UX Flow Spec (KADAR UI)

## 1. Tujuan & Filosofi KADAR

Photos adalah galeri media pribadi untuk menelusuri, mengedit ringan, dan mengelola foto/video. Dalam bahasa desain **KADAR**, komponen utamanya adalah **Sisir (`comb`)** bulanan (*monthly comb scrubber*) di sisi kanan/bawah untuk melompat cepat antar bulan berdasarkan kepadatan foto, serta **Petak (`blocks`)** rapat untuk grid media tanpa bingkai berlebih.

**Minimal di MVP (referensi `08-fitur-app.md`):**
- Geser sisir untuk hari
- Buka foto: favorit, bagikan, potong (disimpan sebagai salinan), hapus

**Upgrade ke Daily-Driver v1:**
- **Timeline** dengan **monthly comb scrubber** (`comb`) + **Album switcher**: **All**, **Camera**, **Screenshots**, **Downloads**, **Favourites**, **Folders**
- **Multi-select** (tahan foto): **Share**, **Add to Album**, **Move to Trash**
- **Fullscreen viewer**: **Pinch-to-zoom & pan**, **Video playback scrubber**, **Favourite**, **Share sheet**, **Edit** (**Crop / Rotate / Light** disimpan sebagai salinan), **EXIF & Details sheet** (filename, format JPG/PNG/WEBP, resolution, size, date, camera, ISO), **Delete to Trash** (status inline, pulihkan dari Trash)
- **Recently Deleted Trash**: **Restore**, **Hold Delete Forever** (`holdBtn` 800 ms), **Empty Trash** (`holdBtn` 800 ms)
- Keadaan **Empty** dan **Corrupt image** memakai `stateView` jujur

---

## 2. Daftar Fitur Lengkap (Daily-Driver v1)

| Fitur | Status | Komponen & Gestur KADAR | Kebutuhan OS / HAL |
|---|---|---|---|
| Timeline + monthly comb scrubber | Core KADAR | Grid foto rapat + batang `comb` bulanan yang bisa ditarik langsung | Indeks metadata media (`photos.db`) |
| Album switcher | Upgrade Daily-Driver | Tab/sheet album: **All**, **Camera**, **Screenshots**, **Downloads**, **Favourites**, **Folders** | Pemindai folder DCIM/Pictures/Downloads |
| Multi-select | Upgrade Daily-Driver | Tekan lama foto -> judul jadi jumlah terpilih, dek jadi **Share**, **Add to Album**, **Move to Trash** | Seleksi batch UI + transaksi DB |
| Fullscreen viewer + pinch-to-zoom | Upgrade Daily-Driver | Layar penuh gelap; cubit zoom & geser pan; ketuk untuk sembunyikan/tampilkan kontrol | Texture GPU tiling / mipmap |
| Video playback scrubber | Upgrade Daily-Driver | Lintasan durasi interaktif (`track`), Play/Pause, waktu berjalan/total | Media decoder / audio HAL |
| Favourite | Core KADAR | Toggle hati/bintang di viewer; masuk ke album **Favourites** | Flag di `photos.db` |
| Edit (Crop / Rotate / Light) | Upgrade Daily-Driver | Editor ringan, selalu menyimpan sebagai **salinan baru** (tidak menimpa foto asli) | Image processor pure-Rust / GPU |
| EXIF & Details sheet | Upgrade Daily-Driver | Sheet bawah menampilkan: filename, format (**JPG/PNG/WEBP**), resolution, size, date, camera, ISO | Parser EXIF ringan |
| Delete to Trash | Core KADAR | Pindah ke **Recently Deleted Trash** dengan status inline di header; dapat dipulihkan dari Trash | Soft-delete di `photos.db` |
| Recently Deleted Trash | Upgrade Daily-Driver | Sub-halaman Trash: **Restore**, `holdBtn` 800 ms **Delete forever**, `holdBtn` 800 ms **Empty trash** | Manajemen file aman |
| Empty & Corrupt image `stateView` | Core KADAR | Ikon 192px + penjelasan jujur + aksi di dek | Deteksi error decode gambar |

---

## 3. Peta Halaman, Sub-Halaman, Sheet & Dek

Aturan tata letak KADAR (720×1280 perangkat / 360×640 CSS):
- **Judul / Kepala:** y 48–192
- **Dek bawah:** tinggi 112px (56px CSS), target sentuh minimal 88px (44px CSS)
- **Chevron `<`:** tampil di **Album detail**, **Trash**, dan **Fullscreen viewer**; tidak tampil di halaman utama Timeline atau saat mode Edit/Multi-select aktif (punya **Cancel** / **Done**).

| Layar / Sheet | Tipe | Chevron `<` | Isi Utama | Aksi Dek (tinggi 112px / 56px CSS) |
|---|---|---|---|---|
| **Timeline** | Halaman utama | Tidak | Grid foto + **monthly comb scrubber** (`comb`), label bulan berjalan saat digeser | **Timeline**, **Albums**, **Trash** |
| **Albums** | Halaman utama (tab) | Tidak | Kartu/petak **All**, **Camera**, **Screenshots**, **Downloads**, **Favourites**, **Folders** | **Timeline**, **Albums**, **Trash** |
| **Album Detail** | Sub-halaman | Ya | Grid foto dalam album terpilih | **Select**, **Sort** |
| **Multi-select Mode** | Mode layar yang sama | Tidak (ada Cancel) | Judul menjadi jumlah terpilih (`3 selected`), centang di sudut tiap foto | **Cancel**, **Share**, **Add to Album**, **Trash** |
| **Fullscreen Viewer** | Sub-halaman gelap | Ya | Foto (pinch-to-zoom/pan) atau Video (play/pause + scrubber), ketuk untuk toggle UI | **Favourite**, **Edit**, **Details**, **Share**, **Delete** |
| **Light Editor** | Layar edit | Tidak (Cancel/Save) | Pratinjau + kontrol **Crop**, **Rotate 90°**, **Light** (slider exposure/brightness) | **Cancel**, **Save copy** |
| **EXIF & Details Sheet** | Sheet bawah | Tidak | Baris info: Filename, Format (JPG/PNG/WEBP), Resolution, Size, Date, Camera, ISO | **Close** |
| **Add to Album Sheet** | Sheet bawah | Tidak | Daftar album yang ada + **Create new album** | **Cancel** |
| **Recently Deleted (Trash)** | Sub-halaman | Ya | Grid foto terhapus sementara + sisa hari sebelum dihapus | **Restore**, `holdBtn` **Empty trash** |

---

## 4. Flow Antar-Halaman & Menu

### 4.1 Alur Utama: Timeline, Album Switcher & Multi-Select

```mermaid
flowchart TD
    A["Photos Start (Timeline)"] --> B{"Aksi pengguna"}
    B -->|"Tarik monthly comb"| JMP["Lompat cepat ke bulan terpilih"]
    B -->|"Ketuk tab Albums"| AL["Album Switcher: All, Camera, Screenshots, Downloads, Favourites, Folders"]
    AL --> AD["Album Detail"]
    AD --> FV["Fullscreen Viewer"]
    B -->|"Ketuk foto/video"| FV
    B -->|"Tahan foto 550 ms"| MS["Multi-select Mode"]
    MS --> M1["Share -> Share Sheet"]
    MS --> M2["Add to Album -> Add to Album Sheet"]
    MS --> M3["Move to Trash -> status inline"]
    M3 -->|"Undo"| A
```

### 4.2 Alur Fullscreen Viewer, Edit Salinan & EXIF

```mermaid
flowchart TD
    FV["Fullscreen Viewer"] --> CHK{"Valid?"}
    CHK -->|"File rusak"| COR["stateView: Cannot open image"]
    COR -->|"Move to Trash"| TR0["Trash + Undo 5s"]
    CHK -->|"Valid"| OPT{"Aksi di dek"}
    OPT -->|"Pinch / pan"| ZM["Zoom & geser foto"]
    OPT -->|"Play video"| VID["Video Playback Scrubber"]
    OPT -->|"Favourite"| FAV["Toggle masuk album Favourites"]
    OPT -->|"Edit"| ED["Light Editor: Crop, Rotate, Light"]
    ED -->|"Save copy"| NEW["Simpan salinan baru ke Camera/Edited"]
    OPT -->|"Details"| EX["EXIF & Details Sheet (format, res, size, date, camera, ISO)"]
    OPT -->|"Share"| SH["Share Sheet (Messages, Files, dll.)"]
    OPT -->|"Delete"| DEL["Move to Trash + status inline"]
```

### 4.3 Alur Recently Deleted Trash (Restore vs Hold-to-Delete 800 ms)

```mermaid
flowchart TD
    T["Recently Deleted Trash"] --> ACT{"Aksi pengguna"}
    ACT -->|"Pilih foto -> Restore"| RS["Kembalikan ke album asal + status inline"]
    ACT -->|"Pilih foto -> Delete forever"| HB1{"Tahan 800 ms?"}
    HB1 -->|"Lepas sebelum 800 ms"| T
    HB1 -->|"Penuh 800 ms"| PERM["Hapus file permanen dari disk"]
    ACT -->|"Empty trash"| HB2{"Tahan 800 ms?"}
    HB2 -->|"Lepas sebelum 800 ms"| T
    HB2 -->|"Penuh 800 ms"| ALL["Kosongkan seluruh isi Trash"]
```

---

## 5. Matriks Keadaan Layar (State Matrix)

| Keadaan | Layar Terkait | Judul & Salinan UI (Inggris) | Aksi Dek / Pemulihan |
|---|---|---|---|
| **Normal** | Timeline / Albums / Viewer | Foto/video asli dari storage, comb scrubber sesuai tanggal EXIF/file | Timeline, Albums, Trash |
| **Empty** | Timeline | **"No photos yet"** — "Take a photo with Camera or copy images into Pictures." | **Open Camera** |
| **Empty** | Recently Deleted | **"Trash is empty"** — "Deleted photos and videos appear here." | Kembali |
| **Loading** | Pemindaian awal / Edit | Petak berkedip (`shimmer`) + **"Loading gallery..."** / **"Saving copy..."** | **Cancel** |
| **Error (Corrupt image)** | Fullscreen Viewer | **"Cannot open this image"** — "The file appears to be corrupted or unsupported." | **Move to Trash** / **Back** |
| **Degraded (No EXIF)** | EXIF & Details Sheet | Field Camera/ISO tampil tanda **"—"** (data tidak tersedia) | **Close** |
| **Offline** | Semua layar | Tidak terdampak — seluruh galeri bersifat lokal | Normal |

---

## 6. Keterkaitan Lintas-App (Cross-App Flows)

- **Live Tile (Start):**
  - `1×1`: Foto penuh tunggal yang bergantian.
  - `2×1` / `2×2` / `4×2`: Foto penuh bergantian (efek zoom pelan lalu terdorong foto berikutnya tiap 4 detik; mati saat *Reduce animations*).
- **Entry Points (Masuk):**
  - Dari **Camera**: ketuk thumbnail hasil jepretan di dek kiri.
  - Dari **Files**: ketuk file gambar/video -> dibuka di penampil Photos.
  - Dari **Messages**: lampiran foto/video -> **Open in Photos** atau pilih saat attach.
- **Outgoing Links (Keluar):**
  - Ke **Camera**: aksi **Open Camera** pada keadaan kosong.
  - Ke **Messages / Files / Share Sheet**: aksi **Share** dari viewer atau multi-select.

---

## 7. Model Data & Kebutuhan Backend Rust

- **Penyimpanan lokal:**
  - Memindai folder standar: `/var/lib/minios/media/DCIM/`, `Pictures/`, `Screenshots/`, `Downloads/`.
  - `photos.db` (cache metadata ringan): `path`, `mime`, `width`, `height`, `size_bytes`, `taken_at`, `camera_model`, `iso`, `is_favourite`, `album`, `trashed_at`.
  - Trash memindahkan file secara atomik ke `/var/lib/minios/media/.trash/` (satu filesystem, tanpa copy besar).
- **OS / HAL Traits:**
  - Decode gambar JPG/PNG/WEBP dilakukan di background worker dengan batas resolusi thumbnail (256×256 px untuk grid) dan cache LRU agar RAM 2 GB aman.
  - Video playback memakai hardware/codec overlay jika tersedia, dengan fallback jujur jika format tidak didukung.
- **Catatan Performa (2 GB RAM / 60 FPS GPU):**
  - Batang **monthly comb scrubber** dirender lewat `draw_columns` GPU.
  - Thumbnail grid menggunakan lazy texture upload dan **unload** tekstur di luar viewport agar tidak melebihi anggaran memori GPU.
  - **Save copy** pada Light Editor berjalan di background thread agar UI tidak membeku.
