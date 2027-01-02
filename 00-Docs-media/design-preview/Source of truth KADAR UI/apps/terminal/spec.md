# Terminal — Daily-Driver Feature & UX Flow Spec (KADAR UI)

Spesifikasi lengkap **Terminal** (standalone local Linux shell) untuk Mini OS Daily-Driver v1 berbasis bahasa desain KADAR. Narasi berbahasa Indonesia, label UI berbahasa Inggris.

---

## 1. Tujuan & Filosofi KADAR

**Terminal** menyediakan akses shell lokal (`sh`/`ash`) cepat dan nyaman di layar 720×1280 untuk pengguna tingkat lanjut dan debugging langsung di perangkat tanpa harus menyambungkan laptop.

- **Komponen KADAR utama:** area **scrollback monospace** dengan prompt aktif, **deck aksi cepat** (`Input`, `Keys`, `Clear`, `Copy`), integrasi keyboard **`kbd()` KADAR** (geser spasi untuk kursor), dan `stateView` jujur bila shell berakhir/crash.
- **Upgrade dari MVP ke Daily-Driver:** menambahkan **multi-tab sesi shell**, lembar **tombol kontrol cepat** (`Tab`, `Ctrl-C`, `Up`, `Down`, `Esc`, `Clear`), lembar **Quick Command Presets** (`uname -a`, `free -m`, `dmesg`, `ip a`, `ping`), **Copy selection -> Clipboard (status inline)**, **toggle ukuran font**, dan retensi sesi di **Task View**.

---

## 2. Daftar Fitur Lengkap (Daily-Driver v1)

| Fitur | Status | Komponen & Gestur KADAR | Kebutuhan OS / HAL |
|---|---|---|---|
| **Local Shell (`sh`/`ash`) + Scrollback** | Core KADAR | Area monospace dengan stdout/stderr hidup & gulir inersia | PTY (`/dev/ptmx`) di `os-init` / `os-ui` |
| **Multiple Shell Tabs / Sessions** | Upgrade Daily-Driver | Strip tab ringkas di atas / tombol `+` sesi baru | Pool PTY instance terpisah |
| **KADAR `kbd()` Integration** | Core KADAR | Ketuk area input / tombol dek -> `kbd()` muncul dari bawah | `mini/keyboard.rs` (saran dimatikan di mode raw) |
| **Quick Control Keys Sheet/Bar** | Upgrade Daily-Driver | `Tab`, `Ctrl-C`, `Up`, `Down`, `Esc`, `Clear` | Pengiriman escape sequence PTY |
| **Quick Command Presets Sheet** | Upgrade Daily-Driver | `uname -a`, `free -m`, `dmesg`, `ip a`, `ping 1.1.1.1` | Preset array -> tulis ke stdin PTY |
| **Copy Selection / Output -> Clipboard** | Core KADAR | Tahan output / tombol dek `Copy` -> status inline `Copied` di header | Clipboard daemon (`clip`) |
| **Font Size Toggle** | Upgrade Daily-Driver | `Small` / `Medium` / `Large` dari menu dek | Skala glyph monospace atlas |
| **Shell Exited / Crashed `stateView`** | Core KADAR | Ikon 192 px + `Shell session ended` + dek `Restart shell` | Deteksi `SIGCHLD` / EOF PTY |
| **Keep Session Alive in Task View** | Upgrade Daily-Driver | Geser tepi / Home pill menjaga PTY tetap berjalan | Retensi state app di `os-ui` |

---

## 3. Peta Halaman, Sub-Halaman, Sheet & Dek

| Layar / Sheet | Chevron `<` | Isi Utama | Aksi Dek (Bawah) |
|---|---|---|---|
| **Terminal Main** | Tidak | Strip tab sesi, scrollback monospace, prompt aktif | `Keys`, `Presets`, `Clear`, `Copy` (44 px+ CSS / 88 px dev) |
| **Quick Keys Bar / Sheet** | — | Tombol `Tab`, `Ctrl-C`, `Up`, `Down`, `Esc`, `Clear`, ukuran font | Tutup / ketuk luar |
| **Command Presets Sheet** | — | Daftar perintah diagnostik cepat (`uname -a`, `free -m`, `dmesg`, `ip a`, `ping`) | `Cancel` |
| **Copy Selection Sheet** | — | Muncul saat tekan lama area output (`Copy line` / `Copy all` / `Paste`) | `Cancel` |
| **Shell Ended State** | Tidak | `stateView`: `Shell session ended` + exit code ringkas | `Restart shell` |

---

## 4. Flow Antar-Halaman & Menu

### 4.1 Siklus Sesi Shell & Input Keyboard

```mermaid
flowchart TD
    T0["Entry: All Apps / Start Tile / Search"] --> T1["Terminal Main (Tab Bar + Monospace Scrollback)"]
    T1 --> T2{"Shell Process Alive?"}
    T2 -- "No / Exited" --> T3["stateView: Shell session ended"]
    T3 --> T4["Deck: Restart shell"]
    T4 --> T1

    T2 -- "Yes" --> T5["Tap Output / Input -> Open KADAR kbd()"]
    T5 --> T6["Type Command + Enter -> Stream stdout/stderr"]
    T1 --> T7["Deck: Keys Sheet (Tab / Ctrl-C / Up / Down / Esc)"]
    T1 --> T8["Deck: Presets Sheet (uname / free / dmesg / ip / ping)"]
    T8 --> T6
    T1 --> T9["Deck: Clear -> Clear Scrollback"]
    T1 --> T10["Tap '+' -> Open New Shell Tab"]
```

### 4.2 Salin Output, Ubah Font & Retensi Task View

```mermaid
flowchart TD
    C0["Terminal Output"] --> C1["Long Press Output -> Selection Sheet"]
    C1 --> C2["Copy Line / Copy All -> Clipboard (clip)"]
    C2 --> C3["Inline header status: Copied to clipboard"]
    C1 --> C4["Paste from Clipboard -> Write to stdin"]

    C0 --> C5["Font Size Toggle (Small / Medium / Large)"]
    C5 --> C6["Reflow Scrollback Instantly"]

    C0 --> C7["Edge Swipe / Home Pill"]
    C7 --> C8["Keep PTY Alive in Task View"]
```

---

## 5. Matriks Keadaan Layar (State Matrix)

| Keadaan | Tampilan `stateView` / UI (Bahasa Inggris) | Aksi di Dek |
|---|---|---|
| **Normal** | Scrollback monospace hidup + prompt + tab aktif | `Keys` / `Presets` / `Clear` / `Copy` |
| **Empty (fresh session)** | Prompt aktif menunggu perintah | `Presets` / `kbd()` |
| **Loading** | Sesi baru membuka PTY singkat | — |
| **Error (spawn gagal)** | `Could not start shell` — `Check system permissions and retry` | `Restart shell` |
| **Degraded (shell exited)** | `Shell session ended` | `Restart shell` |
| **Offline** | Perintah lokal normal; perintah jaringan (`ping`) menampilkan error standar | — |

---

## 6. Keterkaitan Lintas-App (Cross-App Flows)

- **Entry Points:** Start Tile (`1×1` ikon prompt, `2×1` jumlah tab aktif), All Apps, `Search Everything`.
- **Outgoing Links:** `Clipboard History` (`clip`) menyimpan teks yang disalin dari Terminal.

---

## 7. Model Data & Kebutuhan Backend Rust

- **PTY Backend:** tiap tab memiliki struct `PtySession` dengan ring buffer scrollback terbatas (mis. maks 1000 baris) agar hemat RAM pada perangkat **2 GB**.
- **60 FPS GPU:** teks scrollback dirender lewat atlas glyph GPU (cache baris statis, hanya render ulang baris baru/saat scroll) tanpa I/O berat di dalam loop `gambar()`.
