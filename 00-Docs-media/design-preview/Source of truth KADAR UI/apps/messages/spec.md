# Messages — Daily-Driver Feature & UX Flow Spec (KADAR UI)

## 1. Tujuan & Filosofi KADAR

Messages adalah app SMS/MMS harian di Mini OS yang tetap ringkas, cepat dioperasikan satu tangan, dan jujur terhadap ketersediaan modem. Dalam bahasa desain **KADAR**, daftar percakapan memakai **Baris daftar** 112px (56px CSS) dengan penanda **belum dibaca** memakai warna aksen (bukan hanya titik, tetapi juga bobot teks dan badge jumlah), sedangkan tampilan percakapan menggunakan gelembung dua sisi dengan status pengiriman eksplisit (**Sending / Sent / Failed + Retry**).

**Minimal di MVP (referensi `08-fitur-app.md`):**
- Daftar percakapan -> baca dan balas -> kirim
- New message -> pilih orang
- Tombol telepon di kanan atas, tahan gelembung untuk salin/hapus

**Upgrade ke Daily-Driver v1:**
- Hold sheet daftar percakapan lengkap: **Pin**, **Archive**, **Mute**, **Block/Spam**, dan **Delete (Undo 5s)**
- **Search inside messages** (cari kata di seluruh percakapan)
- Dukungan **MMS / lampiran foto & file** lewat picker **Photos** / **Files**
- Status pengiriman per gelembung: **Sending**, **Sent**, dan **Failed + Retry**
- Dukungan **Group chat** (daftar penerima + nama pengirim di tiap gelembung masuk)
- **Quick OTP copy** pada kartu notifikasi melayang (heads-up banner 5 detik)
- Keadaan terdegradasi (**No modem**): mode baca riwayat + simpan **local draft**

---

## 2. Daftar Fitur Lengkap (Daily-Driver v1)

| Fitur | Status | Komponen & Gestur KADAR | Kebutuhan OS / HAL |
|---|---|---|---|
| Thread list + unread highlight | Core KADAR | Baris 112px, aksen pada jumlah belum dibaca + ikon pin/mute bila aktif | `messages.db` |
| Hold sheet pada thread | Upgrade Daily-Driver | Menu tekan lama 416px (baris 96px): **Pin**, **Archive**, **Mute**, **Block/Spam**, **Delete** (+ Undo 5s) | `messages.db`, `blocklist` bersama Phone |
| Search inside messages | Upgrade Daily-Driver | Tombol **Search** di dek membuka `kbd()` dan menyorot potongan kata cocok | Indeks FTS lokal (`messages.db`) |
| Chat thread + delivery status | Upgrade Daily-Driver | Gelembung kiri/kanan, label status di bawah gelembung keluar: **Sending**, **Sent**, **Failed (tap to retry)** | RIL SMS send + delivery report |
| MMS / Photo / File attachment | Upgrade Daily-Driver | Tombol `+` di sebelah input -> lembar pilih **Photos** atau **Files** | MMS PDU encoder / HAL data |
| Call shortcut top-right | Core KADAR | Ikon telepon 48px di header chat (hanya untuk chat 1-on-1) | Jembatan ke **Phone** |
| Group chat support | AOSP Parity | Multi-penerima saat New message; tiap gelembung masuk menampilkan nama pengirim | MMS group messaging / `messages.db` |
| New message picker | Core KADAR | Cari/pilih satu atau lebih kontak, atau ketik nomor manual | `contacts.db` |
| Hold bubble sheet | Core KADAR | Menu tekan lama: **Copy** (ke Clipboard), **Forward / Share**, **Delete** (+ Undo 5s) | Clipboard OS, Share Sheet |
| Quick OTP copy (banner) | Upgrade Daily-Driver | Kartu notifikasi melayang (5 detik) mendeteksi 4–8 digit kode OTP -> tombol **Copy code** | Parser regex OTP di layanan notifikasi |
| Degraded No-modem mode | Core KADAR | Banner info di atas daftar; tetap bisa baca arsip & simpan **local draft**, tombol **Send** nonaktif jujur | Deteksi `modem_available()` di `os-hal` |

---

## 3. Peta Halaman, Sub-Halaman, Sheet & Dek

Aturan tata letak KADAR (720×1280 perangkat / 360×640 CSS):
- **Judul / Kepala:** y 48–192
- **Dek bawah:** tinggi 112px (56px CSS), target sentuh minimal 88px (44px CSS)
- **Chevron `<`:** tampil di **Chat Thread**, **New Message**, dan **Archived Threads**; tidak tampil di daftar utama.

| Layar / Sheet | Tipe | Chevron `<` | Isi Utama | Aksi Dek (tinggi 112px / 56px CSS) |
|---|---|---|---|---|
| **Thread List** | Halaman utama | Tidak | Daftar percakapan (Pinned di atas, unread highlight), banner No-modem bila terdegradasi, akses **Archived** | **Search**, **New message** |
| **Archived Threads** | Sub-halaman | Ya | Daftar percakapan yang diarsipkan; tahan untuk **Unarchive** / **Delete** | **Search** |
| **Chat Thread** | Sub-halaman detail | Ya | Header nama + ikon **Call** (kanan atas, 1-on-1), gelembung pesan + lampiran + status **Sending/Sent/Failed** | Tombol `+` (attach), kolom input (`kbd()`), tombol **Send** |
| **New Message Picker** | Sub-halaman | Ya | Input penerima multi-token (bisa Group chat), saran kontak dari `contacts.db` | **Next / Start chat** (aktif saat >= 1 penerima) |
| **Thread Hold Sheet** | Menu tekan lama (416px) | Tidak | Baris 96px: **Pin/Unpin**, **Archive**, **Mute/Unmute**, **Block/Spam**, **Delete** | (menempel di baris) |
| **Bubble Hold Sheet** | Menu tekan lama (416px) | Tidak | Baris 96px: **Copy**, **Forward / Share**, **Retry** (jika Failed), **Delete** | (menempel di gelembung) |
| **Attachment Sheet** | Sheet bawah | Tidak | Pilihan **Photos**, **Files**, **Camera** | **Cancel** |
| **OTP Notification Banner** | Kartu melayang (5s) | Tidak | Pratinjau pengirim + kode terdeteksi, isi surut 5 detik | **Copy code** |

---

## 4. Flow Antar-Halaman & Menu

### 4.1 Alur Utama: Thread List, Search, Group Chat & Kirim Pesan

```mermaid
flowchart TD
    A["Messages Start (Thread List)"] --> B{"Aksi pengguna"}
    B -->|"Ketuk Search"| S["Search Overlay + Keyboard"]
    S -->|"Ketuk hasil"| TH["Chat Thread (loncat ke pesan cocok)"]
    B -->|"Ketuk thread"| TH
    B -->|"Ketuk New message"| NM["New Message Picker"]
    NM --> REC{"Jumlah penerima?"}
    REC -->|"1 kontak / nomor"| TH
    REC -->|"2+ kontak"| GRP["Group Chat Thread"]
    GRP --> TH
    TH --> COMP["Tulis pesan / tekan + lampiran"]
    COMP --> ATT["Attachment Sheet: Photos / Files"]
    ATT --> COMP
    COMP --> SEND{"Modem tersedia?"}
    SEND -->|"Tidak"| DRF["Simpan local draft + inline/degradedBanner No modem"]
    SEND -->|"Ya"| ST["Gelembung: Sending"]
    ST -->|"Berhasil"| OK["Gelembung: Sent"]
    ST -->|"Gagal"| FL["Gelembung: Failed (tap Retry)"]
    FL -->|"Retry"| ST
```

### 4.2 Alur Hold Sheet (Thread & Bubble) + Undo

```mermaid
flowchart TD
    L["Thread List"] -->|"Tahan baris 550 ms"| THS["Thread Hold Sheet"]
    THS --> T1["Pin / Unpin -> pindah ke atas"]
    THS --> T2["Archive -> pindah ke Archived + Undo 5s"]
    THS --> T3["Mute / Unmute -> ikon bisu"]
    THS --> T4["Block / Spam -> masuk blocklist + status inline"]
    THS --> T5["Delete -> pindah thread ke Trash + status inline"]

    CH["Chat Thread"] -->|"Tahan gelembung 550 ms"| BHS["Bubble Hold Sheet"]
    BHS --> B1["Copy -> simpan ke Clipboard"]
    BHS --> B2["Forward / Share -> Share Sheet"]
    BHS --> B3["Delete -> pindah pesan ke Trash + status inline"]
```

### 4.3 Alur Quick OTP Copy & Mode Terdegradasi

```mermaid
flowchart TD
    IN["SMS masuk dari Modem"] --> PARSE{"Ada pola OTP 4-8 digit?"}
    PARSE -->|"Ya"| BAN["Heads-up Banner (5 detik) + Copy code"]
    BAN -->|"Ketuk Copy code"| CLIP["Salin OTP ke Clipboard + status inline"]
    BAN -->|"Waktu 5s habis"| NOTIF["Tetap di Panel Notifikasi"]
    PARSE -->|"Tidak"| NOTIF

    OPEN["Buka Messages"] --> MOD{"Modem tersedia?"}
    MOD -->|"Tidak"| DEG["Banner: No cellular modem (read + draft only)"]
    DEG --> RD["Bisa baca riwayat & tulis local draft"]
    MOD -->|"Ya"| A2["Normal Thread List"]
```

---

## 5. Matriks Keadaan Layar (State Matrix)

| Keadaan | Layar Terkait | Judul & Salinan UI (Inggris) | Aksi Dek / Pemulihan |
|---|---|---|---|
| **Normal** | Thread List / Chat Thread | Daftar thread asli, unread highlight, status gelembung akurat | **Search**, **New message** |
| **Empty** | Thread List | **"No messages yet"** — "Start a conversation with someone from your contacts." | **New message** |
| **Empty** | Archived | **"No archived chats"** — "Archived conversations will appear here." | Kembali |
| **Loading** | Search / Load MMS | Petak berkedip (`shimmer`) + **"Loading messages..."** | **Cancel** |
| **Error** | Pengiriman gagal | Badge **"Failed"** pada gelembung — **"Message not sent. Tap to retry."** | **Retry** |
| **Degraded (Hardware Gap)** | Thread List / Chat | Banner jujur: **"No cellular modem"** — "You can read messages and save drafts." | **Open Settings** |
| **Offline (Airplane / No Signal)** | Chat Thread | Gelembung masuk antrean **"Queued (no signal)"** / **Failed** | **Retry** saat sinyal kembali |

---

## 6. Keterkaitan Lintas-App (Cross-App Flows)

- **Live Tile (Start):**
  - `1×1`: Ikon pesan + jumlah thread belum dibaca.
  - `2×1`: Jumlah unread + nama pengirim terakhir.
  - `2×2`: Pratinjau 2 pesan belum dibaca terbaru.
  - `4×2`: Pratinjau + cuplikan singkat pesan terakhir.
- **Entry Points (Masuk):**
  - Dari **Phone**: Hold Sheet Recents (**Message**) atau **Quick reply** saat panggilan masuk.
  - Dari **Contacts**: tombol **Message** pada Contact Card atau Hold Sheet.
  - Dari **Notification**: ketuk kartu pesan masuk atau **Copy code** OTP.
  - Dari **Photos / Files**: tombol **Share -> Messages** untuk mengirim lampiran.
- **Outgoing Links (Keluar):**
  - Ke **Phone**: tombol telepon kanan atas di Chat Thread (1-on-1).
  - Ke **Contacts**: ketuk nama di header chat untuk membuka Contact Card.
  - Ke **Photos / Files**: pemilihan lampiran MMS dari tombol `+`.
  - Ke **Clipboard**: aksi **Copy** gelembung atau **Copy code** pada banner OTP.

---

## 7. Model Data & Kebutuhan Backend Rust

- **Penyimpanan lokal:**
  - `messages.db` (SQLite dengan FTS5 di `/var/lib/minios/messages/`):
    - `threads`: `id`, `title`, `is_group`, `is_pinned`, `is_archived`, `is_muted`, `unread_count`, `draft_text`, `last_message_at`.
    - `participants`: `thread_id`, `phone_number`, `contact_id` (opsional).
    - `messages`: `id`, `thread_id`, `sender_number`, `direction` (`in`/`out`), `body`, `attachment_path`, `status` (`draft`/`sending`/`sent`/`failed`), `timestamp`.
- **OS / HAL Traits:**
  - `MessagingHal`: `modem_available() -> bool`, `send_sms(recipients, body) -> Result<MsgId>`, `send_mms(recipients, body, attachments) -> Result<MsgId>`, event stream pesan masuk & delivery report.
  - Parser OTP lokal di Rust (`regex` ringan 4–8 digit di sekitar kata kunci `code`/`OTP`/`PIN`/`verification`) berjalan di background thread notifikasi.
- **Catatan Performa (2 GB RAM / 60 FPS GPU):**
  - Daftar gelembung memakai virtualisasi baris (hanya merender gelembung yang terlihat di layar).
  - Thumbnail MMS di-decode asinkron di luar thread UI dan dibatasi ukuran teksturnya agar hemat RAM/VRAM.
