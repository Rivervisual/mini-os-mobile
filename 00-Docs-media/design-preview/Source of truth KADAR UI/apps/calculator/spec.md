# Calculator — Daily-Driver Feature & UX Flow Spec (KADAR UI)

> Target: Mini OS native Rust (`os-ui`, `os-hal`), resolusi acuan 720×1280 (skala `lebar / 720`), 60 FPS GPU (`DrawList`). Bahasa prosa: Indonesia; label UI: Inggris sesuai keputusan KADAR 2026-12-24.

## 1. Tujuan & Filosofi KADAR

**Komponen utama KADAR:** `numeral` raksasa untuk hasil langsung (live-as-you-type) di atas **keypad penuh lebar layar** dengan sasaran sentuh besar (`>= 88 px`).

**Aturan KADAR yang dijaga:**
- Aksen hanya pada operator utama (`=`) dan tombol mode aktif (`Sci`).
- **Satu layar, tanpa gangguan:** ekspresi diketik, hasil langsung dihitung dan ditampilkan tanpa harus menekan `=` terlebih dahulu.
- Ketuk/tahan hasil untuk langsung menyalin ke clipboard dengan status inline `Copied` pada baris/header.

**Perbandingan MVP vs Daily-Driver v1:**
- **MVP (`kadar.html`):** hitung sambil mengetik, hitungan lama bisa dipakai lagi.
- **Daily-Driver v1:** **live-as-you-type evaluation**, **toggle Standard vs Scientific keypad** (`%`, `()`, `±`, `√`, `x²`, `xʸ`, `π`, `sin`/`cos`/`tan`, `log`), **Scrollable History Tape sheet** (ketuk untuk memakai ulang ekspresi/hasil, `Clear history` via `holdBtn` 800 ms), **Tap/Hold result to Copy to Clipboard (inline status)**, dan **Quick Unit Converter sub-view** (Length, Weight, Temp, Data MB/GB).

---

## 2. Daftar Fitur Lengkap (Daily-Driver v1)

| Fitur | Status | Komponen & Gestur KADAR | Kebutuhan OS / HAL |
|---|---|---|---|
| Live-as-you-type evaluation | Core KADAR | `numeral` besar + baris ekspresi di atasnya | Parser ekspresi matematika aman (tanpa overflow/panic) |
| Toggle Standard vs Scientific keypad | Upgrade Daily-Driver | Tombol `Sci` / `Std` di dek/bar atas keypad (`%`, `()`, `±`, `√`, `x²`, `xʸ`, `π`, `sin/cos/tan`, `log`) | Evaluasi fungsi trigonometri & logaritma |
| Scrollable History Tape sheet | Core KADAR | Sheet bawah: daftar riwayat, ketuk untuk reuse, `Clear history` (confirmation `sheet` + `holdBtn` 800 ms) | Persistensi riwayat JSON |
| Tap/Hold result to Copy | Upgrade Daily-Driver | Ketuk/tahan area hasil -> salin + status inline `Copied` di header/baris | Abstraksi Clipboard OS |
| Quick Unit Converter sub-view | Upgrade Daily-Driver | Sub-halaman chevron `<`: Length, Weight, Temp, Data (MB/GB) | Fungsi konversi lokal murni |
| Live Tile 1×1, 2×1, 2×2, 4×2 | Core KADAR | Tile menampilkan ikon `=` atau hasil perhitungan terakhir | Sinkronisasi state tile Start |

---

## 3. Peta Halaman, Sub-Halaman, Sheet & Dek

| Layar / Sheet | Tipe | Chevron `<` | Isi Utama | Dek (y 1108–1220) |
|---|---|---|---|---|
| **Calculator Home** | Halaman utama | Tidak (hanya jika dari app lain) | Area hasil (`expression` + `numeral` live result), bar mini mode (`Std/Sci`, `History`, `Convert`), grid keypad penuh lebar | Terintegrasi baris bawah keypad (`0`, `.`, `±`, `=` aksen) |
| **History Tape Sheet** | Sheet bawah (radius 40) | Tidak | Daftar scrollable ekspresi & hasil; ketuk baris untuk masukkan ke layar hitung | `Close` · `Clear` (confirm `sheet` + `holdBtn` 800 ms) |
| **Unit Converter** | Sub-halaman (turnstile) | Ya (kiri atas) | Tab kategori (`Length`, `Weight`, `Temp`, `Data`), 2 kolom nilai (`From` / `To`) + pemilih satuan + keypad angka | `Swap` · `Copy` |

---

## 4. Flow Antar-Halaman & Menu

### 4.1 Alur Utama Hitung, Mode Scientific & Copy

```mermaid
flowchart TD
    A["Calculator Home (Standard keypad)"] --> B["Type digits & operators"]
    B --> B1["Live-as-you-type result updates"]
    B1 --> B2["Tap = -> Commit expression to History Tape"]
    B2 --> A

    A --> C["Tap / Hold result numeral"]
    C --> C1["Copy result to Clipboard + inline header status Copied"]
    C1 --> A

    A --> D["Tap Sci toggle"]
    D --> D1["Expand Scientific keys (%, (), √, x², xʸ, π, sin/cos/tan, log)"]
    D1 --> A
```

### 4.2 Flow History Tape & Unit Converter

```mermaid
flowchart TD
    A["Calculator Home"] --> B["Tap History"]
    B --> C["History Tape Sheet (Scrollable)"]
    C --> C1["Tap history row"]
    C1 --> C2["Insert expression/result into Calculator"]
    C2 --> A
    C --> C3["Tap Clear history"]
    C3 --> C4["Confirm sheet + holdBtn 800ms -> Clear list"]
    C4 --> A

    A --> D["Tap Convert"]
    D --> E["Unit Converter Sub-view (Chevron <)"]
    E --> E1["Pick category (Length / Weight / Temp / Data)"]
    E1 --> E2["Enter value -> Live converted result"]
    E2 --> E3["Tap Swap units or Copy result"]
    E3 --> E
```

### 4.3 Jalur Error Ekspresi

```mermaid
flowchart TD
    A["User enters invalid math (e.g. divide by 0)"] --> B["Show inline honest error (Cannot divide by 0)"]
    B --> C["Keep expression editable without crashing"]
    C --> D["User presses Backspace or Clear (AC)"]
    D --> A
```

---

## 5. Matriks Keadaan Layar (State Matrix)

| Keadaan | Visual KADAR | Teks UI (English) | Aksi |
|---|---|---|---|
| **Normal** | Baris ekspresi + `numeral` hasil besar di atas keypad | `125 × 8` / `1,000` | Keypad / `=` |
| **Empty (History kosong)** | `stateView` ringan di dalam History sheet | `No history yet` / `Completed calculations appear here.` | `Close` |
| **Loading** | Instan (100% lokal) | — | Normal |
| **Error (Matematika)** | Teks galat merah `#ff8a80` (gelap) / `#b3261e` (terang) tanpa kode galat | `Cannot divide by 0` / `Invalid expression` | Edit / `AC` |
| **Degraded** | Tidak ada | — | — |
| **Offline** | Tidak relevan (100% lokal) | — | Normal |

---

## 6. Keterkaitan Lintas-App (Cross-App Flows)

**Titik masuk:**
- **Live Tile Start:** `1×1` (ikon), `2×1` (`Calculator`), `2×2`/`4×2` (hasil perhitungan terakhir).
- **Cari semua:** mengetik ekspresi sederhana atau nama app `Calculator`.

**Tautan keluar:**
- Ke **Clipboard** untuk menempel hasil di Notes/Messages/app Android.

---

## 7. Model Data & Kebutuhan Backend Rust

- **Penyimpanan:** file JSON riwayat (`max ~100` entri terbaru agar RAM & disk sangat kecil).
- **Struktur data inti:**
  - `HistoryEntry`: `{ id: u64, expr: String, result: String, timestamp: i64 }`
  - `ConverterCategory`: `enum { Length, Weight, Temp, Data }`
- **Catatan RAM 2 GB & 60 FPS GPU:**
  - Parser ekspresi murni Rust (shunting-yard / recursive descent), tanpa dependensi berat.
  - Keypad hanya merender ulang tombol yang sedang ditekan (respon `120 ms`).
