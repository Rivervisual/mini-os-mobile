# Camera — Daily-Driver Feature & UX Flow Spec (KADAR UI)

## 1. Tujuan & Filosofi KADAR

Camera adalah alat bidik cepat yang memenuhi layar penuh. Dalam bahasa desain **KADAR**, komponen utamanya adalah **Sisir (`comb`)** untuk histogram cahaya (*live histogram*) di atas jendela bidik dan tarik vertikal langsung (**direct manipulation**) pada bidang layar untuk mengubah **EV (Exposure Value)**. Tidak ada hiasan berlebih: jendela bidik sendiri adalah kanvasnya, sementara kontrol utama berada di dek bawah dekat jempol.

**Minimal di MVP (referensi `08-fitur-app.md`):**
- Terang/gelap, zoom, ganti kamera depan/belakang
- Mode Photo atau Video
- Miniatur hasil jepretan membuka app Photos

**Upgrade ke Daily-Driver v1:**
- Mode ketiga: **QR Scanner** dengan lembar deteksi pintar (**Open URL in Browser**, **Copy text**, **Join Wi-Fi**)
- **EV vertical drag** + **live histogram** (`comb`)
- **Flash** (**Auto** / **On** / **Off** / **Torch**)
- **Self-timer** (**Off** / **3s** / **10s**) dengan hitungan mundur angka besar (`numeral`)
- Toggle **Rule-of-thirds grid**
- **Tap-to-focus** & tahan untuk **AE/AF lock**
- **Zoom 1× / 2× / 4×** dan switch **Front / Rear**
- Sheet **Resolution & Aspect Ratio** (4:3, 16:9, 1:1; 720p/1080p)
- **Permission sheet** 3 pilihan KADAR (**While using the app**, **Only this time**, **Deny**) dan **No-camera `stateView`** yang jujur

---

## 2. Daftar Fitur Lengkap (Daily-Driver v1)

| Fitur | Status | Komponen & Gestur KADAR | Kebutuhan OS / HAL |
|---|---|---|---|
| Mode Photo / Video / QR Scanner | Upgrade Daily-Driver | Pemilih mode mendatar di atas tombol rana; indikator titik merah & durasi saat Video | `CameraHal` V4L2 / Android camera bridge |
| EV vertical drag + live histogram | Core KADAR | Tarik vertikal di area bidik (bukan zona tepi) -> geser nilai EV; `comb` histogram mini transparan | Exposure control & frame luma sampling |
| Flash (Auto / On / Off / Torch) | Upgrade Daily-Driver | Tombol ikon di bilah atas jendela bidik; label kata saat berubah | LED torch / flash HAL |
| Self-timer (Off / 3s / 10s) | Upgrade Daily-Driver | Siklus Off/3s/10s; hitungan mundur `numeral` raksasa di tengah layar | Timer UI lokal |
| Rule-of-thirds grid toggle | Upgrade Daily-Driver | Garis tipis 3×3 opsional di atas jendela bidik (tidak mengganggu kontras) | Render GPU `DrawList` |
| Tap-to-focus & AE/AF lock | AOSP Parity | Ketuk -> kotak fokus; tahan 550 ms -> ikon gembok **"AE/AF locked"** | AF/AE metering HAL |
| Zoom 1× / 2× / 4× | Core KADAR | Pill cepat **1× / 2× / 4×** di atas pemilih mode | Digital/optical zoom HAL |
| Front / Rear switch | Core KADAR | Tombol putar kamera di kanan dek | Multi-camera ID di `CameraHal` |
| Resolution & Aspect Ratio sheet | Upgrade Daily-Driver | Sheet bawah: rasio **4:3**, **16:9**, **1:1** dan ukuran foto/video | Konfigurasi resolusi sensor |
| Thumbnail -> Photos | Core KADAR | Kotak miniatur foto/video terakhir di kiri dek; ketuk -> buka langsung di **Photos** | Jembatan intent ke **Photos** |
| QR detection sheet | Upgrade Daily-Driver | Otomatis mendeteksi QR di mode **QR Scanner** -> sheet aksi kontekstual | Decoder QR pure-Rust |
| Permission sheet (3 choices) | Core KADAR | Sheet izin KADAR: **While using**, **Only this time**, **Deny** | Permission manager OS |
| No-camera `stateView` | Core KADAR | `stateView` ikon 192px + penjelasan jujur saat driver kamera belum aktif | Deteksi `camera_available()` |

---

## 3. Peta Halaman, Sub-Halaman, Sheet & Dek

Aturan tata letak KADAR (720×1280 perangkat / 360×640 CSS):
- Jendela bidik memenuhi layar (pengecualian resmi KADAR untuk visual penuh).
- **Dek bawah:** tinggi minimal 112px (56px CSS), target sentuh semua tombol minimal 88px (44px CSS).
- **Chevron `<`:** tidak tampil di halaman utama Camera.

| Layar / Sheet | Tipe | Chevron `<` | Isi Utama | Aksi Dek (tinggi 112px / 56px CSS) |
|---|---|---|---|---|
| **Viewfinder (Photo / Video / QR)** | Halaman utama | Tidak | Live preview, grid 3×3 (opsional), live histogram `comb`, kotak fokus/AE-AF lock, pill Zoom **1×/2×/4×**, kontrol atas: **Flash**, **Timer**, **Grid**, **Settings** | **Thumbnail (Photos)**, **Shutter / Record**, **Flip camera** |
| **Resolution & Aspect Ratio Sheet** | Sheet bawah | Tidak | Pilihan rasio (**4:3**, **16:9**, **1:1**), resolusi foto, kualitas video (720p/1080p) | **Done** |
| **QR Detection Sheet** | Sheet bawah | Tidak | Pratinjau tipe QR (URL / Teks / Wi-Fi) + isi teksnya | **Open in Browser** / **Copy text** / **Join Wi-Fi** + **Dismiss** |
| **Permission Sheet** | Sheet izin KADAR | Tidak | Ikon 80px, judul **"Allow Camera to access the camera?"** | **While using the app**, **Only this time**, **Deny** |
| **No-camera / Denied State** | `stateView` | Tidak | Ikon 192px, judul jujur, satu kalimat langkah pemulihan | **Open Settings** / **Allow camera** |

---

## 4. Flow Antar-Halaman & Menu

### 4.1 Alur Utama: Photo, Video & Kontrol Jendela Bidik

```mermaid
flowchart TD
    A["Camera Start"] --> P{"Izin kamera?"}
    P -->|"Belum"| PS["Permission Sheet (3 pilihan)"]
    PS -->|"While using / Only this time"| HW{"Kamera tersedia?"}
    PS -->|"Deny"| DEN["stateView: Camera access denied"]
    P -->|"Ya"| HW
    HW -->|"Tidak"| NC["stateView: Camera not available"]
    HW -->|"Ya"| VF["Viewfinder"]
    VF --> G{"Interaksi di bidik"}
    G -->|"Tarik vertikal"| EV["Ubah EV + update histogram"]
    G -->|"Ketuk area"| AF["Tap-to-focus"]
    G -->|"Tahan 550 ms"| LOCK["AE/AF locked"]
    G -->|"Pill 1x/2x/4x"| ZM["Ubah Zoom"]
    G -->|"Rana (Photo)"| SH{"Self-timer aktif?"}
    SH -->|"3s / 10s"| CD["Countdown numeral"]
    CD --> CAP["Kilatan rana 260 ms -> simpan ke Photos"]
    SH -->|"Off"| CAP
    G -->|"Rana (Video)"| REC["Rekam video + timer merah -> simpan ke Photos"]
```

### 4.2 Alur Mode QR Scanner & Lembar Deteksi

```mermaid
flowchart TD
    VF["Viewfinder"] -->|"Geser ke mode QR"| QR["QR Scanner Mode"]
    QR --> SCAN["Analisis frame luma background"]
    SCAN --> DET{"QR terdeteksi?"}
    DET -->|"Belum"| SCAN
    DET -->|"Ya"| QS["QR Detection Sheet"]
    QS --> TYP{"Tipe konten QR?"}
    TYP -->|"URL"| U["Open URL in Browser / Copy"]
    TYP -->|"Teks biasa"| T["Copy text -> Clipboard + status inline"]
    TYP -->|"Wi-Fi config"| W["Join Wi-Fi -> Settings / Connect"]
    U --> DONE["Tutup sheet -> kembali ke QR Scanner"]
    T --> DONE
    W --> DONE
```

### 4.3 Alur Sheet Resolusi & Error Penyimpanan

```mermaid
flowchart TD
    TOP["Bilah atas Viewfinder"] -->|"Ketuk Settings"| RES["Resolution & Aspect Ratio Sheet"]
    RES --> R1["Pilih rasio: 4:3, 16:9, 1:1"]
    RES --> R2["Pilih resolusi foto / video"]
    R1 --> AP["Terapkan & tutup"]
    R2 --> AP
    TOP -->|"Ketuk Flash"| FL["Siklus: Auto -> On -> Off -> Torch"]
    TOP -->|"Ketuk Timer"| TM["Siklus: Off -> 3s -> 10s"]
    TOP -->|"Ketuk Grid"| GR["Toggle Rule-of-thirds"]
    CAP2["Menyimpan hasil"] --> STO{"Storage cukup?"}
    STO -->|"Tidak"| ERR["stateView / degradedBanner: Not enough storage"]
    STO -->|"Ya"| THM["Perbarui Thumbnail -> ketuk buka Photos"]
```

---

## 5. Matriks Keadaan Layar (State Matrix)

| Keadaan | Layar Terkait | Judul & Salinan UI (Inggris) | Aksi Dek / Pemulihan |
|---|---|---|---|
| **Normal** | Viewfinder | Live preview, indikator mode, Zoom, Flash, Timer, Thumbnail aktif | Thumbnail, Shutter, Flip |
| **Empty (No photo yet)** | Thumbnail dek | Kotak ikon foto redup (belum ada hasil jepretan) | Ketuk buka **Photos** |
| **Loading** | Inisialisasi sensor | Layar hitam lembut + **"Starting camera..."** | — |
| **Error (Storage full)** | Viewfinder | `stateView` / `degradedBanner`: **"Not enough storage to save photo. Free up space in Files."** | **Open Files** |
| **Error (Permission denied)** | `stateView` | **"Camera access is off"** — "Allow camera access in Settings to take photos." | **Open Settings** |
| **Degraded (Hardware Gap)** | `stateView` | **"Camera not available"** — "Camera driver is not ready on this device yet." | **Open Photos** / **Close** |
| **Offline** | Semua mode | Tidak terdampak — Photo/Video/QR bekerja 100% lokal | Normal |

---

## 6. Keterkaitan Lintas-App (Cross-App Flows)

- **Live Tile (Start):**
  - `1×1`: Ikon kamera.
  - `2×1`: Jendela bidik mini + label "Camera".
  - `2×2` / `4×2`: Bentuk khas **jendela bidik dengan tombol rana** (sesuai aturan KADAR: bukan foto).
- **Entry Points (Masuk):**
  - Dari **Messages**: Attachment Sheet -> **Camera**.
  - Dari **Lock / Start / All apps / Search**: ketuk ikon atau Live Tile Camera.
- **Outgoing Links (Keluar):**
  - Ke **Photos**: ketuk thumbnail terakhir di dek kiri.
  - Ke **Browser (DockDroid)**: aksi **Open URL** dari QR Detection Sheet.
  - Ke **Settings**: aksi **Join Wi-Fi** (QR) atau **Open Settings** saat izin ditolak.
  - Ke **Clipboard**: **Copy text** dari QR Detection Sheet.

---

## 7. Model Data & Kebutuhan Backend Rust

- **Penyimpanan hasil:**
  - Foto: `/var/lib/minios/media/DCIM/Camera/IMG_YYYYMMDD_HHMMSS.jpg` (atau `.webp`).
  - Video: `/var/lib/minios/media/DCIM/Camera/VID_YYYYMMDD_HHMMSS.mp4`.
- **OS / HAL Traits:**
  - `CameraHal`: `is_available() -> bool`, `open(camera_id, config)`, `set_ev(f32)`, `set_zoom(f32)`, `set_flash(FlashMode)`, `focus_at(x, y, lock)`, `capture_photo()`, `start_video()`, `stop_video()`.
- **Catatan Performa (2 GB RAM / 60 FPS GPU):**
  - Preview kamera diarahkan lewat buffer GPU/DMA langsung ke compositor (hindari copy piksel CPU per frame).
  - **Live histogram** (`comb`) dihitung dari sub-sample luma (mis. 64×36) maksimal 10–15 Hz di background thread agar tetap mulus 60 FPS.
  - Decoding **QR Scanner** juga hanya berjalan di mode QR pada background thread dengan frame luma yang diperkecil.
