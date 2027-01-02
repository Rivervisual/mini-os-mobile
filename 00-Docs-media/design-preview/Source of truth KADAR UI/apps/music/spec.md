# Music — Daily-Driver Feature & UX Flow Spec (KADAR UI)

## 1. Tujuan & Filosofi KADAR

Music di Mini OS menempatkan **Sisir gelombang (`comb`) kiri-ke-kanan** sebagai alat kadar utama: posisi pemutaran tampil sebagai gelombang yang terisi warna aksen dan dapat ditarik langsung dengan jari. Daftar antrean (`Up Next`) memakai **Lintasan (`track`)** agar posisi dan progres lagu mudah dipindai dengan satu jempol.

- **Minimal di MVP:** hanya layar Now Playing dasar (Play/Pause, Prev/Next, scrubber) dan antrean sederhana, tanpa library browser, playlist, equalizer, atau sleep timer.
- **Upgrade ke Daily-Driver v1:** Library Browser lengkap (`Songs`, `Albums`, `Artists`, `Folders`, `Playlists` + Create/Edit Playlist), Search di dek, antrean interaktif (reorder, remove, Shuffle, Repeat Off/All/One), sheet tekan lama lagu, Sleep timer, Playback speed, Equalizer / Audio output sheet, album art tint halus, serta kontrol mini di Lock Screen & Quick Panel.

---

## 2. Daftar Fitur Lengkap (Daily-Driver v1)

| Fitur | Status | Komponen & Gestur KADAR | Kebutuhan OS / HAL |
|---|---|---|---|
| **Now Playing (Waveform Scrubber)** | Core KADAR | `comb` gelombang kiri-ke-kanan (tarik langsung untuk seek), judul, artis, durasi | Decoder audio + generator peak waveform ter-cache |
| **Album Art Subtle Tint** | Upgrade Daily-Driver | Warna latar aksen halus yang diambil dari rata-rata warna album art (tetap patuh kontras WCAG) | Extractor warna dominan ringan saat track dimuat |
| **Prev / Play-Pause / Next** | Core KADAR | Tombol besar di dek (minimal 112 px tinggi, sasaran >= 88 px) | Kontrol transport `os-hal::audio` |
| **Sleep Timer Sheet** | Upgrade Daily-Driver | Lembar pilihan: `Off`, `15 min`, `30 min`, `45 min`, `60 min`, `End of track` | Timer background yang meredupkan & menjeda audio |
| **Playback Speed** | Upgrade Daily-Driver | Slider/pilihan: `0.75×`, `1.0×`, `1.25×`, `1.5×`, `2.0×` | Time-stretching / speed di backend audio |
| **Equalizer / Audio Output Sheet** | Upgrade Daily-Driver | Preset EQ (`Flat`, `Bass`, `Vocal`, `Acoustic`) + pilihan output (`Speaker`, `Headphones`, `Bluetooth`) | Routing audio & DSP sederhana via `os-hal::audio` |
| **Library Browser** | Upgrade Daily-Driver | Tab di dek: `Songs`, `Albums`, `Artists`, `Folders`, `Playlists` | Media indexer (ID3/Vorbis tag reader) + SQLite/JSON cache |
| **Create / Edit Playlist** | Upgrade Daily-Driver | Layar isian (`editor`) nama playlist; tambah/hapus/urutkan lagu | Penyimpanan playlist lokal (`playlists.json`) |
| **Search in Deck** | Upgrade Daily-Driver | Tombol kaca pembesar di dek, filter instan lintas lagu/album/artis | Pencarian in-memory pada katalog lagu |
| **Up Next Queue** | Core KADAR | Daftar `track` antrean: seret untuk reorder, geser/ketuk hapus, `Shuffle`, `Repeat Off/All/One` | State queue terpisah dari library |
| **Hold Song Sheet** | Upgrade Daily-Driver | Menu tekan lama: `Play now`, `Play next`, `Add to playlist`, `Share`, `Details` | Intent share & metadata file |
| **Lock Screen & Quick Panel Controls** | AOSP Parity | Kartu mini media (`Play/Pause`, `Prev`, `Next`, progres `track` tipis) | IPC state media dari Music ke compositor/shell |
| **No-Tracks & No-Audio-Engine States** | Core KADAR | `stateView` jujur tanpa angka/lagu contoh saat kosong atau HAL audio belum siap | Status `os_hal::audio::is_ready()` |

---

## 3. Peta Halaman, Sub-Halaman, Sheet & Dek

1. **Now Playing (Halaman Utama saat ada lagu)**
   - Header: judul lagu & nama artis (chevron `<` muncul jika dibuka dari Library/Search).
   - Isi: area album art dengan tint halus + **waveform `comb`** interaktif yang bisa ditarik kiri-ke-kanan + indikator waktu (`01:24 / 03:48`).
   - Dek baris atas: `Queue`, `Shuffle`, `Repeat` (`Off`/`All`/`One`), `More` (`Sleep timer`, `Speed`, `Equalizer / Output`).
   - Dek baris bawah: `Prev`, `Play / Pause` (aksen utama), `Next`.
2. **Library Browser**
   - Header: tab aktif (`Songs`, `Albums`, `Artists`, `Folders`, `Playlists`).
   - Isi: daftar `track` atau petak album; tombol `+ New playlist` di tab Playlists.
   - Dek: tab navigasi + `Search` + mini bar kembali ke `Now Playing`.
3. **Album / Artist / Folder / Playlist Detail** (pakai chevron `<`)
   - Header: nama grup & jumlah lagu.
   - Dek: `Play all`, `Shuffle`, `Edit` (khusus Playlist).
4. **Up Next Queue** (pakai chevron `<`)
   - Daftar antrean aktif dengan pegangan reorder, tombol hapus per baris, `Clear queue` (`sheet` konfirmasi + `holdBtn` 800 ms).
   - Dek: `Shuffle`, `Repeat`, `Save as playlist`.
5. **Sheets**
   - `Sleep Timer Sheet`, `Playback Speed Sheet`, `Equalizer & Output Sheet`.
   - `Add to Playlist Sheet`: pilih playlist ada atau `New playlist`.
   - `Hold Song Sheet`: `Play now`, `Play next`, `Add to playlist`, `Share`, `Details`.
6. **Lock Screen & Quick Panel Mini Card**
   - Nama lagu, artis, bar progres tipis, tombol `Prev` / `Play-Pause` / `Next`.

---

## 4. Flow Antar-Halaman & Menu

### 4.1 Flow Pemutaran & Kontrol Audio

```mermaid
flowchart TD
    A["Now Playing"] --> B{"Kontrol Deck"}
    B -->|"Tarik waveform"| C["Seek Posisi Lagu"]
    C --> A
    B -->|"Prev / Play / Next"| D["Update Transport State"]
    D --> A
    B -->|"Queue"| E["Up Next Queue"]
    E --> F{"Aksi Queue"}
    F -->|"Seret baris"| G["Reorder Antrean"]
    F -->|"Hapus baris"| H["Remove + status inline di baris/header"]
    F -->|"Shuffle / Repeat"| I["Toggle Off / All / One"]
    B -->|"More"| J["Audio Options Sheet"]
    J --> K["Sleep Timer Sheet"]
    J --> L["Playback Speed (0.75x - 2.0x)"]
    J --> M["Equalizer & Output Sheet"]
```

### 4.2 Flow Library Browser, Playlist & Tekan Lama

```mermaid
flowchart TD
    A["Library Browser"] --> B{"Pilih Tab"}
    B -->|"Songs"| C["Daftar Semua Lagu"]
    B -->|"Albums / Artists / Folders"| D["Detail Grup (chevron <)"]
    B -->|"Playlists"| E["Daftar Playlist"]
    E --> F["Create / Edit Playlist (editor)"]
    C -->|"Ketuk Search"| G["Search in Deck"]
    C -->|"Ketuk lagu"| H["Now Playing"]
    C -->|"Tahan lagu"| I["Hold Song Sheet"]
    I -->|"Play now"| H
    I -->|"Play next"| J["Sisipkan ke Queue + status inline"]
    I -->|"Add to playlist"| K["Add to Playlist Sheet"]
    I -->|"Share"| L["System Share Sheet"]
    I -->|"Details"| M["Song Details Sheet (path, bitrate, format)"]
```

### 4.3 Flow Degraded & No-Audio-Engine

```mermaid
flowchart TD
    A["Buka Music"] --> B{"Audio Engine Ready?"}
    B -->|"Tidak"| C["Degraded: Audio Engine Unavailable"]
    C --> D["Retry / Browse Library Only"]
    B -->|"Ya"| E{"Ada lagu di storage?"}
    E -->|"Tidak"| F["Empty: No Music Found"]
    F --> G["Scan Again / Open Files"]
    E -->|"Ya"| H["Now Playing / Library Browser"]
```

---

## 5. Matriks Keadaan Layar (State Matrix)

| Keadaan | Visual & Ikon (`stateView`) | Judul & Copy (UI English) | Aksi di Dek |
|---|---|---|---|
| **Normal** | Waveform `comb` + album art tint + `track` queue | Judul lagu & artis asli | `Queue`, `Prev`, `Play/Pause`, `Next` |
| **Empty (No tracks)** | Ikon not musik 192 px | `"No music found"` / `"Copy audio files to your Music folder to play them here."` | `Scan again`, `Open Files` |
| **Empty (Playlist)** | Ikon playlist 192 px | `"Playlist is empty"` / `"Add songs from your library."` | `Add songs` |
| **Loading (Scan)** | Petak berkedip (1100 ms) | `"Scanning music library..."` | `Cancel` |
| **Error (Corrupt file)** | `stateView` / `degradedBanner` | `"Cannot play this file"` / `"The format is unsupported or the file is damaged."` | `Next track` |
| **Degraded (No audio engine)** | Ikon speaker silang 192 px | `"Audio output is unavailable"` / `"The audio service is not running yet."` | `Retry` |
| **Offline** | Sama seperti Normal (pemutaran lokal penuh) | Tanpa peringatan jaringan | Normal |

---

## 6. Keterkaitan Lintas-App (Cross-App Flows)

- **Live Tile (Start):**
  - `1×1`: Ikon Music (berdenyut halus hanya saat sedang memutar).
  - `2×1`: Nama lagu yang sedang diputar / `"Not playing"`.
  - `2×2`: Mini album art + mini waveform + status Play/Pause.
  - `4×2`: Judul, artis, progress bar, dan tombol `Prev / Play / Next`.
- **Lock Screen & Quick Panel:** menampilkan kontrol mini media yang tersinkronisasi real-time.
- **Files → Music:** membuka file audio dari Files atau via `Open with` langsung memutarnya di Now Playing (dengan chevron `<` kembali ke Files).
- **Bluetooth / Headphone disconnect:** otomatis pause pemutaran dan perbarui output di sheet Equalizer/Output.

---

## 7. Model Data & Kebutuhan Backend Rust

- **Model Data:**
  - `Track`: `{ id: u64, path: PathBuf, title, artist, album, duration_ms: u64, peaks: Vec<u8> }`
  - `Playlist`: `{ id: String, name: String, tracks: Vec<u64>, updated_at: u64 }`
  - `PlaybackState`: `{ current: Option<u64>, queue: Vec<u64>, position_ms: u64, playing: bool, speed: f32, shuffle: bool, repeat: RepeatMode, sleep_until: Option<u64> }`
- **OS / HAL Traits:**
  - `os_hal::audio` untuk PCM playback, routing output (`Speaker`/`Headphones`/`BT`), volume, dan deteksi ketersediaan engine audio.
  - Decoder audio berjalan di thread terpisah (prioritas menengah) agar UI tetap 60 FPS tanpa underrun.
- **Catatan 2 GB RAM / 60 FPS GPU:**
  - Waveform `comb` di-downsample menjadi ~64–120 batang tetap dan di-cache per file; dilarang membaca PCM penuh ke RAM.
  - Album art di-resize maksimal 320×320 px sebelum di-upload sebagai tekstur GPU.
  - Semua animasi waveform diam saat paused untuk menghemat baterai.
