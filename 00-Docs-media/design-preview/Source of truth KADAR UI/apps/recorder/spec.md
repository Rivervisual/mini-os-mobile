# Recorder — Daily-Driver Feature & UX Flow Spec (KADAR UI)

## 1. Tujuan & Filosofi KADAR

Recorder memakai **Sisir gelombang langsung (`comb`)** yang bergerak dari kanan ke kiri mengikuti amplitudo mikrofon secara real-time. Pengguna langsung tahu apakah suara tertangkap dengan baik tanpa membaca dB meter yang rumit.

- **Minimal di MVP:** hanya rekam/berhenti dasar, daftar rekaman singkat, dan putar ulang.
- **Upgrade ke Daily-Driver v1:** Pause & Resume saat merekam, penanda Bookmark/Marker timestamp langsung, indikator sisa penyimpanan, daftar rekaman penuh yang bisa digulir + Search di dek, layar Playback dengan lompat `±10s`, kecepatan `0.5×–2.0×`, daftar lompat bookmark, **Trim audio** (tarik tepi awal/akhir seperti Screenshot Crop → simpan salinan), sheet kualitas/format (`OGG`/`WAV`/`AAC`, sample rate), menu tekan lama lengkap, serta keadaan degraded jujur untuk izin/mikrofon.

---

## 2. Daftar Fitur Lengkap (Daily-Driver v1)

| Fitur | Status | Komponen & Gestur KADAR | Kebutuhan OS / HAL |
|---|---|---|---|
| **Live Waveform Comb** | Core KADAR | `comb` amplitudo real-time selama merekam | Stream PCM dari `os_hal::audio::mic` |
| **Pause & Resume Recording** | Upgrade Daily-Driver | Tombol `Pause` / `Resume` di dek tanpa menutup file rekaman | Append/pause writer di thread perekam |
| **Drop Bookmark / Marker** | Upgrade Daily-Driver | Tombol `Mark` di dek saat merekam; memberi penanda pada waveform | Daftar timestamp `Vec<u64>` tersimpan di metadata rekaman |
| **Live Duration & Remaining Storage** | Upgrade Daily-Driver | Angka besar (`numeral`) durasi + keterangan sisa waktu rekam (mis. `"4 h 12 m left"`) | Query ruang bebas storage / bitrate aktif |
| **Recordings List & Search** | Upgrade Daily-Driver | Daftar `track` scrollable + tombol `Search` di dek | Penyimpanan metadata rekaman (`recordings.json`) |
| **Playback Screen** | Core KADAR | Scrubber interaktif (`comb`/`track`), tombol `±10s`, kecepatan `0.5×–2.0×`, daftar bookmark yang bisa diketuk | Decoder & transport audio |
| **Trim Audio (Save Copy)** | Upgrade Daily-Driver | Tarik tepi awal & akhir langsung di waveform (pola Screenshot Crop) → `Save copy` | Pemotong audio non-destruktif (asli tetap utuh) |
| **Quality / Format Settings Sheet** | Upgrade Daily-Driver | Pilihan format (`OGG`, `WAV`, `AAC`) dan sample rate (`16 kHz`, `44.1 kHz`, `48 kHz`) | Konfigurasi encoder di backend Rust |
| **Hold Recording Sheet** | Upgrade Daily-Driver | Menu tekan lama: `Rename`, `Trim`, `Share`, `Delete` (pindah ke Trash, status inline) | Operasi file & intent share |
| **Permission & No-Mic Degraded States** | Core KADAR | Lembar izin 3 pilihan (`While using`, `Only this time`, `Deny`) & `stateView` jujur jika mic tidak tersedia | Cek izin & probe device ALSA/mic |

---

## 3. Peta Halaman, Sub-Halaman, Sheet & Dek

1. **Live Recording Screen (Halaman Utama saat merekam / siap)**
   - Header: status (`Ready` / `Recording` / `Paused`), keterangan sisa ruang (`"4 h 12 m left"`).
   - Isi: **angka durasi besar (`numeral`)** + **live waveform `comb`** dengan titik penanda bookmark.
   - Dek:
     - Saat `Ready`: `List`, `Record` (aksen utama), `Quality`.
     - Saat `Recording` / `Paused`: `Mark`, `Pause`/`Resume`, `Stop & Save`.
2. **Recordings List** (pakai chevron `<` jika dibuka dari layar rekam)
   - Header: judul `Recordings`, jumlah item.
   - Isi: daftar scrollable dengan nama, tanggal, durasi, jumlah bookmark.
   - Dek: `Search`, `New recording`, `Quality`.
3. **Playback Screen** (pakai chevron `<`)
   - Header: nama rekaman & tanggal.
   - Isi: scrubber waveform interaktif + titik bookmark + daftar bookmark yang bisa diketuk untuk langsung lompat.
   - Dek atas: `Speed (0.5×–2×)`, `Trim`, `More` (`Rename`, `Share`, `Delete`).
   - Dek bawah: `-10s`, `Play / Pause` (aksen utama), `+10s`.
4. **Trim Screen** (gaya Screenshot Crop, pakai `Cancel` & `Save copy`)
   - Header: rentang trim (`00:12 – 01:05`).
   - Isi: waveform penuh dengan dua pegangan tepi yang dapat ditarik + tombol `Preview`.
   - Dek: `Cancel`, `Save copy` (aksen utama).
5. **Sheets**
   - `Quality / Format Sheet`: `OGG` / `WAV` / `AAC` + sample rate.
   - `Hold Recording Sheet`: `Rename`, `Trim`, `Share`, `Delete` (pindah ke Trash, status inline).
   - `Permission Sheet`: izin mikrofon (`While using`, `Only this time`, `Deny`).

---

## 4. Flow Antar-Halaman & Menu

### 4.1 Flow Rekam, Pause/Resume & Bookmark

```mermaid
flowchart TD
    A["Recorder Ready"] --> B{"Cek Izin & Mic"}
    B -->|"Belum izin"| C["Permission Sheet (3 Pilihan)"]
    C -->|"Tolak"| D["Degraded: Mic Permission Required"]
    C -->|"Izinkan"| E["Live Recording"]
    B -->|"No mic hardware"| F["Degraded: No Microphone Available"]
    B -->|"Siap"| E
    E --> G{"Aksi Saat Merekam"}
    G -->|"Pause / Resume"| E
    G -->|"Mark"| H["Drop Bookmark Timestamp"]
    H --> E
    G -->|"Stop & Save"| I["Simpan File + Buka Recordings List"]
```

### 4.2 Flow Playback, Trim & Kualitas

```mermaid
flowchart TD
    A["Recordings List"] --> B{"Aksi"}
    B -->|"Search"| C["Search in Deck"]
    B -->|"Quality"| D["Format & Sample Rate Sheet (OGG / WAV / AAC)"]
    B -->|"Ketuk rekaman"| E["Playback Screen"]
    E --> F["Scrubber / Jump +-10s / Speed 0.5x-2x"]
    E --> G["Ketuk Bookmark -> Lompat Timestamp"]
    E --> H["Trim Screen (drag start / end edges)"]
    H --> I["Preview Selection"]
    H --> J["Save Copy (file asli tetap aman)"]
    B -->|"Tahan rekaman"| K["Hold Recording Sheet"]
    K -->|"Rename"| L["Editor Rename"]
    K -->|"Trim"| H
    K -->|"Share"| M["System Share Sheet"]
    K -->|"Delete"| N["Pindah ke Trash (status inline)"]
```

---

## 5. Matriks Keadaan Layar (State Matrix)

| Keadaan | Visual & Ikon (`stateView`) | Judul & Copy (UI English) | Aksi di Dek |
|---|---|---|---|
| **Normal (Ready)** | `comb` datar + `00:00` + sisa ruang | `"Ready to record"` / `"4 h 12 m left"` | `List`, `Record`, `Quality` |
| **Recording** | `comb` bergerak real-time + `numeral` | `"Recording..."` | `Mark`, `Pause`, `Stop` |
| **Empty (List)** | Ikon mikrofon 192 px | `"No recordings yet"` / `"Tap Record to capture audio."` | `Record` |
| **Loading (Save/Trim)** | Progress bar `track` | `"Saving recording..."` | `Cancel` (khusus Trim) |
| **Error (Storage full)** | Ikon peringatan 192 px | `"Storage is full"` / `"Free up space in Files to keep recording."` | `Open Files` |
| **Degraded (No permission)** | Ikon mic 192 px | `"Microphone access needed"` / `"Allow access to record voice notes."` | `Allow mic` |
| **Degraded (No mic hardware)** | Ikon mic silang 192 px | `"Microphone unavailable"` / `"Audio input hardware is not ready on this device."` | `Retry` |
| **Offline** | Sama seperti Normal (100% lokal) | Tanpa peringatan jaringan | Normal |

---

## 6. Keterkaitan Lintas-App (Cross-App Flows)

- **Live Tile (Start):**
  - `1×1`: Ikon Recorder.
  - `2×1`: `"Ready"` atau durasi rekaman terakhir / status `"REC 01:12"`.
  - `2×2`: Mini tombol `Record` langsung + durasi aktif.
  - `4×2`: Mini waveform + 2 rekaman terakhir yang bisa langsung diputar.
- **Files:** file hasil rekaman tersimpan di `Recordings/` dan dapat dibuka lewat Files (`Open with` → Recorder/Music).
- **Share Sheet:** kirim file `.ogg`/`.wav`/`.aac` ke app lain (termasuk app Android di DockDroid).

---

## 7. Model Data & Kebutuhan Backend Rust

- **Model Data:**
  - `Recording`: `{ id, path, title, created_at, duration_ms, format, sample_rate, bookmarks: Vec<u64>, peaks: Vec<u8> }`
- **OS / HAL Traits:**
  - `os_hal::audio::input` untuk capture PCM, deteksi perangkat mikrofon, dan pengecekan ruang bebas secara berkala (di luar `gambar()`).
- **Catatan 2 GB RAM / 60 FPS GPU:**
  - Encoder menulis langsung secara streaming ke disk; buffer PCM di memori dibatasi (ring buffer <= 256 KB).
  - Data `comb` live hanya menyimpan 64–96 batang terakhir; animasi berhenti saat `Ready`/`Paused`.
