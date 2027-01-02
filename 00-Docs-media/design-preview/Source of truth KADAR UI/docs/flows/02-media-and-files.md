# 02. Alur Media & File (Camera, Photos, Files, Music, Recorder)

Cakupan: **Camera**, **Photos**, **Files**, **Music**, dan **Recorder**. Semua app media memakai satu indikator **Kadar** utama (cahaya EV di Camera, sisir hari di Photos, treemap ukuran di Files, scrubber penuh di Music, waveform live di Recorder).

---

## 1. Camera

Jendela bidik menampilkan histogram cahaya langsung sebagai kadar, dengan kontrol zoom dan tombol rana di Deck bawah.

```mermaid
flowchart TD
    Start["Start / All Apps"] --> CheckPerm{"Izin kamera & hardware?"}
    CheckPerm -->|"Ditolak / Tidak ada"| Blocked["StateView: Camera is blocked · Allow camera / Retry"]
    CheckPerm -->|"Siap"| Viewfinder["Viewfinder (Histogram EV langsung · Flash animation)"]

    Viewfinder -->|"Switch mode atas kanan"| Mode{"Mode aktif"}
    Mode -->|"Photo"| PhotoBtn["Deck: Shutter (kilatan rana 260 ms)"]
    Mode -->|"Video"| VideoBtn["Deck: Record / Stop video (badge timer merah)"]
    Mode -->|"QR Scanner (rencana OS)"| QrSheet["Sheet hasil scan QR (Open link · Copy · Close)"]

    Viewfinder -->|"Drag vertikal bidang"| EV["Ubah EV Exposure (-2.0 sampai +2.0)"]
    Viewfinder -->|"Ketuk 1x / 2x / 4x"| Zoom["Ubah Zoom (scale preview)"]
    Viewfinder -->|"Tombol CameraSwitch"| Flip["Ganti kamera depan / belakang"]
    Viewfinder -->|"Ketuk thumbnail kiri bawah"| Photos["Buka app Photos"]
    VideoBtn -->|"Stop"| SavedVid["Status inline di header: Video saved to Photos"]
```

### Ringkasan Alur Camera

| Alur | Pemicu | Hasil / Status | Catatan |
|---|---|---|---|
| **Mode Photo / Video** | Toggle kanan atas | Photo: kilatan rana 260 ms; Video: indikator rekam merah dengan timer hidup | Video berhenti → status inline di header `Video saved to Photos` |
| **Mode QR Scanner** | Ekstensi mode kamera | Deteksi kode QR memunculkan `sheet` hasil (buka tautan / salin) | Belum ada handler QR terpisah di `kadar.src.html` (gap porting) |
| **EV Drag** | Tarik vertikal di viewfinder | Nilai EV berubah dan histogram bergeser mengikuti kecerahan | Tidak mulai di zona tepi 34 px |
| **Zoom & Flip** | Tombol `1x`/`2x`/`4x`, `CameraSwitch` | Mengubah perbesaran dan kamera depan/belakang | Thumbnail kiri bawah melompat ke **Photos** |
| **Permission / No-camera** | Izin ditolak / driver gagal | `stateView` `Camera is blocked` dengan aksi `Allow camera` | Dialog izin 3 pilihan: While open, Only this time, Do not allow |

---

## 2. Photos

Menggunakan **sisir (comb)** bulanan di bagian bawah: tinggi batang mewakili jumlah foto pada hari tersebut, dan area atas menampilkan **treemap** foto harian.

```mermaid
flowchart TD
    Start["Start / All Apps / Camera"] --> Gallery["Photos Gallery (Header tanggal · Treemap harian · Sisir 1-31)"]
    Gallery -->|"Hari tanpa foto"| EmptyDay["Ikon kosong + No photos this day"]
    Gallery -->|"Seluruh galeri kosong"| EmptyAll["StateView: No photos yet · Open camera"]
    Gallery -->|"Drag horizontal sisir"| Gallery

    Gallery -->|"Ketuk foto di treemap"| Viewer["Fullscreen Viewer (Sisir tetap di atas Deck)"]
    Viewer -->|"Favourite (Heart)"| Viewer
    Viewer -->|"Share"| ShareSheet["Share Sheet (Treemap aplikasi tujuan)"]
    Viewer -->|"Edit (Crop)"| Crop["Crop Copy (Drag top/bottom edge · Save · Share · Delete)"]
    Crop -->|"Save"| SavedCopy["Simpan sebagai salinan baru"]
    Viewer -->|"Delete (Trash)"| DelUndo["Kembali ke Gallery · Pindah ke Trash (status inline)"]
    Viewer -->|"Close / Edge back"| Gallery
```

### Ringkasan Alur Photos

| Alur | Pemicu | Hasil / Status | Catatan |
|---|---|---|---|
| **Sisir Timeline** | Tarik horizontal di bagian bawah | Berpindah hari 1–31; batang aktif berwarna aksen penuh | Label angka ditampilkan tiap kelipatan 5 + hari aktif |
| **Fullscreen Viewer** | Ketuk petak foto | Deck berisi Favourite, Share, Edit (Crop), Delete, dan Close | Status bar teks berubah putih di atas foto |
| **Crop Copy** | Tombol Edit | Memakai layar `crop()` (drag tepi atas/bawah) | Tidak merusak foto asli; disimpan sebagai salinan |
| **Delete + Undo** | Tombol Trash | Foto disembunyikan sementara dari treemap | Dipindahkan ke Trash (status inline); dapat dipulihkan dari Trash |

---

## 3. Files

File manager serba guna dengan tampilan **Blocks (Treemap ukuran)** atau **List**, navigasi path breadcrumb yang bisa diketuk, pemilihan banyak (*multi-select*), clipboard Move/Copy (`Paste here`), Trash yang bisa dipulihkan, dan **File Viewer** terpadu.

```mermaid
flowchart TD
    Start["Start / All Apps"] --> Root["Files (Blocks Treemap / List view · Path breadcrumb)"]
    Root -->|"Folder kosong"| EmptyF["StateView: Empty folder"]
    Root -->|"Toggle Blocks/List"| Root
    Root -->|"Sort"| SortSheet["Sheet Sort by: Size · Name · Type"]
    Root -->|"New folder"| NewF["Editor Modal: New folder"]
    Root -->|"Find"| GlobalSearch["Search Everything"]

    Root -->|"Chip Large files"| Big["Large files (Top file terbesar · ketuk -> Open/Show in folder/Trash)"]
    Root -->|"Chip Trash"| Trash["Trash (Daftar terhapus · Empty Trash)"]
    Trash -->|"Kosong"| TrashEmpty["StateView: Trash is empty"]
    Trash -->|"Ketuk item"| TrashSheet["Sheet: Restore · Hold Delete forever 800 ms"]
    Trash -->|"Empty Trash"| EmptyConfirm["Sheet: Hold Empty Trash 800 ms"]

    Root -->|"Ketuk folder"| Root
    Root -->|"Ketuk chip breadcrumb"| Root
    Root -->|"Hold item"| Multi["Multi-select mode (Judul: X selected · tap tambah item)"]
    Multi -->|"Move / Copy"| PasteMode["Paste mode (Buka folder tujuan -> Paste here / Cancel)"]
    PasteMode -->|"Paste here"| PasteDone["Status inline: moved/copied"]
    Multi -->|"Share"| ShareGate["Share Sheet (folder harus di-zip dulu)"]
    Multi -->|"Delete"| MoveTrash["Masuk Trash · status inline"]
    Multi -->|"More"| MoreSheet["Sheet: Select all · Rename · Compress .zip · Details"]
    MoreSheet -->|"Rename"| RenEd["Editor Modal: Rename"]
    MoreSheet -->|"Compress .zip"| ZipDone["Buat Archive.zip · status inline created"]

    Root -->|"Ketuk file"| Viewer["File Viewer (PDF · Text · Image · Audio · Video · Zip)"]
    Viewer -->|"PDF"| PdfCtrl["Drag track Page X of N"]
    Viewer -->|"Audio / Video"| AvCtrl["Play / Pause track"]
    Viewer -->|"Zip"| ZipExt["Extract here -> buat folder baru"]
    Viewer -->|"Open with..."| OpenWith["Sheet Open with (pilihan app + toggle Always use this)"]
    Viewer -->|"Share"| ShareSheet["Share Sheet"]
    Viewer -->|"Delete"| MoveTrash
```

### Ringkasan Alur Files

| Alur | Pemicu | Hasil / Status | Catatan |
|---|---|---|---|
| **Blocks vs List** | Tombol kiri di Deck | Blocks = treemap `blocks()` proporsional ukuran file; List = lintasan `track()` | Mengurutkan lewat Sort otomatis beralih ke tampilan List |
| **Multi-select & Paste** | Tahan file/folder | Judul menjadi jumlah terpilih; pilih Move/Copy lalu navigasi dan ketuk `Paste here` | Cegah folder dipindah ke dalam dirinya sendiri |
| **Large files & Trash** | Chip di bawah judul | Large files melompat ke `Open`, `Show in folder`, atau `Move to Trash` | Hapus permanen dan Empty Trash wajib **Hold 800 ms** |
| **File Viewer** | Ketuk file | Satu kerangka adaptif untuk PDF, Text, Image, Audio, Video, dan Zip | File tanpa viewer menampilkan `stateView` + `Open with` |
| **Open with Sheet** | Tombol `Open with…` | Pilihan app + saklar `Always use this` | Memakai pola `sheet()` dan `single()` |

---

## 4. Music

Seluruh layar adalah scrubber kadar dari kiri ke kanan; teks dan gelombang berubah warna aksen tepat di garis posisi lagu.

```mermaid
flowchart TD
    Start["Start / All Apps"] --> CheckAudio{"Trek & audio tersedia?"}
    CheckAudio -->|"Tidak ada trek / audio"| Degraded["StateView: No tracks / Audio unavailable"]
    CheckAudio -->|"Siap"| Player["Now Playing (Waveform scrubber kiri->kanan · Prev/Play/Next)"]

    Player -->|"Drag horizontal layar"| Player
    Player -->|"Prev / Next / Play-Pause"| Player
    Player -->|"Up next (Playlist)"| Queue["Up Next Queue (Bar = durasi lagu · Shuffle · Repeat)"]
    Queue -->|"Toggle Shuffle / Repeat"| Queue
    Queue -->|"Ketuk lagu"| Player
    Queue -->|"Hold lagu"| SongSheet["Sheet: Play now · Play next · Share"]
    SongSheet -->|"Share"| ShareSheet["Share Sheet"]
    Queue -->|"Back to the song"| Player
```

### Ringkasan Alur Music

| Alur | Pemicu | Hasil / Status | Catatan |
|---|---|---|---|
| **Kadar Scrubber** | Tarik horizontal di layar | `clip-path` memotong teks judul & gelombang tepat di posisi lagu | Status bar ikut menyesuaikan warna di atas aksen |
| **Up Next Queue** | Tombol `Playlist` di Deck | Daftar lagu (panjang bar = durasi); lagu aktif berwarna aksen penuh | Deck atas: `Shuffle` & `Repeat`; Deck bawah: `Back to the song` |
| **Hold Song** | Tahan baris di antrean | Sheet: `Play now`, `Play next`, `Share` | `Play next` memberi status inline di baris/header |
| **Degraded State** | Audio belum siap / pustaka kosong | Tampilkan `stateView` kosong atau gagal audio | Menunggu integrasi backend audio di OS |

---

## 5. Recorder

Menampilkan timer besar dan 48 batang waveform yang bergerak langsung saat merekam, ditambah daftar rekaman tersimpan di bawahnya.

```mermaid
flowchart TD
    Start["Start / All Apps"] --> CheckMic{"Mikrofon tersedia?"}
    CheckMic -->|"Tidak ada mic / izin ditolak"| Degraded["StateView: Microphone unavailable / Blocked"]
    CheckMic -->|"Siap"| Rec["Recorder (Timer · 48-bar live waveform · Saved list)"]

    Rec -->|"Record / Stop"| Rec
    Rec -->|"Kosong"| EmptyR["Pesan: No recordings yet. Tap Record"]
    Rec -->|"Ketuk rekaman tersimpan"| Play["Inline playback (bar isi mengikuti progres)"]
    Play -->|"Ketuk ulang / selesai"| Rec
    Rec -->|"Hold rekaman"| RecSheet["Sheet: Share · Rename · Delete (Undo 5s)"]
    RecSheet -->|"Share"| ShareSheet["Share Sheet"]
    RecSheet -->|"Rename"| RenEd["Editor Modal: Rename recording"]
    RecSheet -->|"Delete"| DelR["Pindah ke Trash · status inline"]
```

### Ringkasan Alur Recorder

| Alur | Pemicu | Hasil / Status | Catatan |
|---|---|---|---|
| **Live Recording** | Tombol `Record` / `Stop` | Waveform 48 batang aktif dengan warna aksen saat merekam | Label di HTML jujur: `Sample recordings, no sound yet` |
| **Saved Playback** | Ketuk baris rekaman | Ikon berubah ke `Pause`, bar memanjang sesuai waktu putar | Hanya 1 rekaman diputar dalam satu waktu |
| **Hold Menu** | Tahan baris rekaman | Sheet: `Share`, `Rename` (`editor`), `Delete` (Undo 5 detik) | Menghapus rekaman yang sedang diputar otomatis menghentikan playback |
| **No-Mic State** | Driver mikrofon belum jalan | Tampilkan `stateView` + opsi izin/coba lagi | Menunggu hardware mikrofon di OS |
