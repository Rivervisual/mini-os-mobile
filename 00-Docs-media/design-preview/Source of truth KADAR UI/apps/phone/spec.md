# Phone — Daily-Driver Feature & UX Flow Spec (KADAR UI)

## 1. Tujuan & Filosofi KADAR

Phone adalah app komunikasi utama untuk melakukan, menerima, dan mengelola panggilan suara di Mini OS. Dalam bahasa desain **KADAR**, komponen utamanya adalah **Angka (`numeral`)** untuk nomor yang sedang diketik, **Sisir (`comb`)** untuk gelombang suara/durasi panggilan di layar aktif dan Live Tile, serta **Petak (`blocks`)** untuk tab People (semakin besar petak, semakin lama waktu bicara).

**Minimal di MVP (referensi `08-fitur-app.md`):**
- Dialpad dasar dengan saran nama T9
- Tab People (petak lama bicara) dan Recents dasar
- Layar panggilan aktif dan panggilan masuk sederhana

**Upgrade ke Daily-Driver v1:**
- Dukungan kode **USSD** (`*123#`, `*888#`, dll.) dengan lembar respons teks jujur
- Filter Recents (**All** / **Missed**) dan menu tekan lama lengkap (Call, Message, Add to contacts, Block number, Remove + Undo)
- Kontrol panggilan aktif lengkap: **Mute**, **Speaker**, **Hold**, **Add/Merge call**, **Keypad (DTMF)**, **End**
- Panggilan masuk: gestur geser naik untuk menjawab, **Decline**, dan lembar **Quick reply** (tolak sambil kirim pesan)
- Pemilih **Dual-SIM** (SIM 1 / SIM 2) saat lebih dari satu kartu terdeteksi
- Tautan **Emergency call** langsung di dialpad maupun keadaan tanpa SIM/terkunci
- Keadaan terdegradasi (**No modem**) yang jujur memakai `stateView` saat modem seluler belum aktif

---

## 2. Daftar Fitur Lengkap (Daily-Driver v1)

| Fitur | Status | Komponen & Gestur KADAR | Kebutuhan OS / HAL |
|---|---|---|---|
| Dialpad numerik + hapus tekan lama | Core KADAR | Papan tombol selebar layar (min 88px perangkat), `numeral` di atas, tekan lama hapus untuk bersihkan semua | Tidak ada (UI lokal) |
| Saran nama T9 real-time | Core KADAR | Baris lintasan (`track`) di bawah `numeral`, ketuk untuk isi nomor atau panggil | Indeks kontak lokal |
| Kode USSD (`*123#`) | Upgrade Daily-Driver | Ketuk Call pada string `*...#` -> lembar respons USSD dengan tombol **Dismiss** / **Reply** | `os-hal` Telephony / RIL AT+CUSD |
| Tab People (sinkronisasi Contacts) | Core KADAR | Petak (`blocks`) treemap berdasarkan lama bicara; ketuk -> Contact Card | Database kontak bersama (`contacts.db`) |
| Tab Recents + filter All / Missed | Upgrade Daily-Driver | Tab **All** / **Missed** di atas daftar; baris 112px (56px CSS), tanda cincin putus-putus + kata "Missed" | Log panggilan lokal (`calls.db`) |
| Hold sheet pada baris Recents | Upgrade Daily-Driver | Menu tekan lama 416px (baris 96px): Call, Message, Add to contacts, Block number, Remove (Undo 5s) | `calls.db`, `contacts.db`, blocklist |
| Active Call lengkap | Upgrade Daily-Driver | `numeral` durasi panggilan, `comb` gelombang suara, tombol 64px ikon + label: Mute, Speaker, Hold, Add/Merge call, Keypad, End | Audio routing HAL, RIL voice call |
| Incoming Call | Core KADAR | Geser naik > 110px untuk Answer; tombol **Decline**; lembar **Quick reply** (3-4 template SMS) | Modem ring event, jembatan Messages |
| Dual-SIM selector | AOSP Parity | Pill pemilih SIM 1 / SIM 2 di atas tombol Call (hanya muncul bila 2 SIM aktif) | Multi-SIM RIL / modem slot status |
| Emergency call link | AOSP Parity | Tautan **Emergency call** di sudut dialpad & `stateView` saat No SIM / Locked | RIL emergency dial (112/911/110) |
| Degraded No-modem state | Core KADAR | `stateView` ikon 192px + judul "No cellular modem" + aksi ke Settings / Emergency | Deteksi ketersediaan `modem` di `os-hal` |

---

## 3. Peta Halaman, Sub-Halaman, Sheet & Dek

Aturan tata letak KADAR (720×1280 perangkat / 360×640 CSS):
- **Status bar:** y 0–48 (0–24 CSS)
- **Judul / Kepala:** y 48–192 (tab **Dialpad**, **Recents**, **People** di dek; chevron `<` **tidak** tampil di halaman pertama app)
- **Dek bawah:** y 1108–1220 (tinggi 112px perangkat / 56px CSS, target sentuh minimal 88px perangkat / 44px CSS)
- **Zona gestur:** y 1220–1280 (pill)

| Layar / Sheet | Tipe | Chevron `<` | Isi Utama | Aksi Dek (tinggi 112px / 56px CSS) |
|---|---|---|---|---|
| **Dialpad** (Tab 1) | Halaman utama | Tidak | `numeral` nomor, saran T9, papan 0–9/`*`/`#`, pemilih SIM 1/2, tautan **Emergency call** | Tab: Dialpad, Recents, People + tombol **Call** (aksen hijau) |
| **Recents** (Tab 2) | Halaman utama | Tidak | Filter pill **All** / **Missed**, daftar panggilan 112px (nama/nomor, waktu, ikon arah + durasi) | Tab: Dialpad, Recents, People |
| **People** (Tab 3) | Halaman utama | Tidak | Treemap `blocks` berdasarkan lama bicara (sinkron Contacts), kosong -> `stateView` | Tab: Dialpad, Recents, People + tombol **New** |
| **USSD Response** | Sheet bawah | Tidak (tutup/ketuk luar) | Teks respons operator, kolom input balasan opsional | **Reply** (utama) / **Dismiss** |
| **Recents Hold Sheet** | Menu tekan lama (416px) | Tidak | Baris 96px: **Call**, **Message**, **Add to contacts**, **Block number**, **Remove** | (menempel di baris yang ditahan) |
| **Incoming Call** | Layar penuh sistem | Tidak (tepi terkunci) | Nama/nomor, foto kontak, **SIM label**, lintasan geser naik **Answer** | **Decline**, **Quick reply** |
| **Quick Reply Sheet** | Sheet bawah | Tidak | Daftar template: "I'll call you back", "In a meeting", "Text me instead", **Custom message** | **Cancel** |
| **Active Call** | Layar penuh | Tidak | Nama/nomor, status (`Calling...` / `On hold` / durasi), `comb` audio, grid aksi: **Mute**, **Speaker**, **Hold**, **Add call**, **Merge**, **Keypad** | Tombol merah **End call** (tinggi 112px) |
| **In-Call Keypad** | Sheet bawah | Tidak | Papan DTMF 0–9/`*`/`#` untuk layanan otomatis | **Hide keypad** |
| **No-modem / No-SIM** | `stateView` | Tidak | Ikon 192px, penjelasan jujur, status perangkat | **Open Settings** / **Emergency call** |

---

## 4. Flow Antar-Halaman & Menu

### 4.1 Alur Utama: Dialpad, T9, USSD, Dual-SIM & Panggilan Aktif

```mermaid
flowchart TD
    A["Phone Start (Tab Dialpad)"] --> B["Ketik nomor / kode di Keypad"]
    B --> C{"Jenis input?"}
    C -->|"Nomor biasa"| D["Tampilkan saran T9 real-time"]
    C -->|"Kode USSD (*123#)"| E["Kirim request USSD ke HAL"]
    C -->|"Emergency (112/911)"| F["Bypass SIM selector"]
    D --> G{"Dual-SIM aktif?"}
    G -->|"Ya"| H["Pilih SIM 1 atau SIM 2"]
    G -->|"Tidak"| I["Pakai SIM default"]
    H --> J["Active Call"]
    I --> J
    F --> J
    E --> K["USSD Response Sheet"]
    K -->|"Reply"| E
    K -->|"Dismiss"| A
    J --> L["Kontrol: Mute, Speaker, Hold, Add/Merge, Keypad"]
    L --> M["End call -> simpan ke Recents"]
    M --> A
```

### 4.2 Alur Recents, Hold Sheet & Hapus dengan Undo

```mermaid
flowchart TD
    R["Tab Recents"] --> F{"Filter aktif"}
    F -->|"All"| L1["Semua riwayat panggilan"]
    F -->|"Missed"| L2["Hanya panggilan tak terjawab"]
    L1 --> T{"Gestur pengguna"}
    L2 --> T
    T -->|"Ketuk baris dikenal"| CC["Buka Contact Card (Contacts)"]
    T -->|"Ketuk nomor asing"| DP["Isi ke Dialpad"]
    T -->|"Tahan 550 ms"| HS["Hold Sheet (416px)"]
    HS --> H1["Call -> Active Call"]
    HS --> H2["Message -> buka thread di Messages"]
    HS --> H3["Add to contacts -> Contact Editor"]
    HS --> H4["Block number -> masuk blocklist + status inline"]
    HS --> H5["Remove -> pindah ke Trash + status inline"]
    H5 -->|"Undo diketuk"| R
    H5 -->|"Waktu 5s habis"| DEL["Hapus permanen dari calls.db"]
```

### 4.3 Alur Panggilan Masuk & Jalur Terdegradasi (No Modem)

```mermaid
flowchart TD
    EV["Event dari Modem / HAL"] --> CHK{"Modem tersedia?"}
    CHK -->|"Tidak"| DEG["stateView: No cellular modem"]
    DEG -->|"Open Settings"| SET["Buka Settings"]
    DEG -->|"Emergency"| EM["Coba Emergency call jika didukung"]
    CHK -->|"Ya, panggilan masuk"| INC["Incoming Call Screen"]
    INC --> ACT{"Aksi pengguna"}
    ACT -->|"Geser naik > 110px"| ANS["Active Call"]
    ACT -->|"Decline"| DEC["Tolak -> catat Missed di Recents"]
    ACT -->|"Quick reply"| QR["Quick Reply Sheet"]
    QR -->|"Pilih template"| SMS["Kirim SMS via Messages & tolak panggilan"]
    QR -->|"Custom message"| MSG["Buka Messages draft & tolak panggilan"]
```

---

## 5. Matriks Keadaan Layar (State Matrix)

| Keadaan | Layar Terkait | Judul & Salinan UI (Inggris) | Aksi Dek / Pemulihan |
|---|---|---|---|
| **Normal** | Dialpad / Recents / People | Data asli panggilan dan kontak; durasi & label SIM sesuai perangkat | Normal (Call, Filter, New) |
| **Empty** | Recents (All / Missed) | **"No recent calls"** — "Your call history will appear here." / **"No missed calls"** — "You're all caught up." | **Open dialpad** |
| **Empty** | People | **"No contacts yet"** — "People you talk to most will appear here." | **Add contact** |
| **Loading** | USSD / Sinkron log | Petak berkedip (`shimmer`) + **"Waiting for network response..."** | **Cancel** |
| **Error** | Panggilan gagal / USSD | **"Call failed"** — "Could not connect. Check signal and try again." / **"Request failed"** — "Operator did not respond." | **Try again** / **Dismiss** |
| **Degraded (Hardware Gap)** | Semua tab | **"No cellular modem"** — "Phone requires cellular hardware to place or receive calls." | **Open Settings** / **Emergency call** |
| **Offline (Airplane / No SIM)** | Dialpad / Active Call | **"No SIM card"** atau **"Airplane mode is on"** — "Turn off Airplane mode or insert a SIM to call." | **Emergency call** / **Open Settings** |

---

## 6. Keterkaitan Lintas-App (Cross-App Flows)

- **Live Tile (Start):**
  - `1×1`: Ikon telepon + angka panggilan tak terjawab (jika > 0).
  - `2×1`: Jumlah missed call + nama penelpon terakhir.
  - `2×2`: Gelembung bicara (`blocks`/circle) proporsional lama bicara; tak terjawab bercincin putus-putus.
  - `4×2`: Gelembung + daftar 2 panggilan tak terjawab terbaru.
- **Entry Points (Masuk):**
  - Dari **Contacts**: ketuk tombol **Call** pada Contact Card atau Hold Sheet.
  - Dari **Messages**: ketuk ikon telepon di kanan atas layar chat.
  - Dari **Search (Cari semua)**: ketuk hasil kontak atau nomor -> buka Dialpad/Contact Card.
  - Dari **Notification**: ketuk notifikasi missed call -> tab Recents (filter Missed).
- **Outgoing Links (Keluar):**
  - Ke **Contacts**: buka Contact Card dari People/Recents, atau **Add to contacts** dari Dialpad/Hold Sheet.
  - Ke **Messages**: **Message** dari Hold Sheet Recents atau **Quick reply** saat panggilan masuk.
  - Ke **Settings**: **Open Settings** saat mode No-modem, No-SIM, atau Airplane mode.

---

## 7. Model Data & Kebutuhan Backend Rust

- **Penyimpanan lokal:**
  - `calls.db` (SQLite ringan atau log biner terindeks di `/var/lib/minios/phone/`): `id`, `number`, `contact_id` (opsional), `direction` (`in`/`out`/`missed`/`blocked`), `sim_slot` (0/1), `timestamp`, `duration_sec`.
  - `blocklist.json` / tabel `blocked_numbers` bersama dengan app **Messages**.
  - Berbagi baca/tulis kontak dengan `contacts.db` (1 pintu repository di `os-hal` / layanan sistem).
- **OS / HAL Traits:**
  - `TelephonyHal`: `modem_available() -> bool`, `sim_slots() -> Vec<SimInfo>`, `dial(number, sim_slot)`, `answer()`, `hangup()`, `set_mute(bool)`, `set_speaker(bool)`, `set_hold(bool)`, `send_dtmf(char)`, `send_ussd(code) -> Result<String>`.
  - Kepatuhan `AGENTS.md`: **tidak ada** pemanggilan langsung driver modem dari `os-ui`; semua melalui trait di `crates/os-hal/src/`.
- **Catatan Performa (2 GB RAM / 60 FPS GPU):**
  - Semua animasi gelombang `comb` di layar Active Call dan pergeseran tab dirender lewat `DrawList` GPU (`draw_columns`), **tanpa** I/O `/sys` atau query SQLite di dalam `gambar()`.
  - Indeks T9 di-cache di memori (maksimal ~2.000 kontak < 500 KB RAM) dan diperbarui lewat background thread saat `contacts.db` berubah.
  - Layar panggilan masuk menggunakan event wakeup langsung tanpa polling per-frame.
