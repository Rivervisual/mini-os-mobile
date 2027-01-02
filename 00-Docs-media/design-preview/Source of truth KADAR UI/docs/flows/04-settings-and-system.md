# 04. Settings & System Tools (AOSP + Mini OS)

Spesifikasi alur UX untuk halaman **Settings**, pencarian pengaturan (`SETS`), seluruh sub-halaman bawaan KADAR, sub-halaman **celah AOSP** (yang ditambahkan agar setara pengaturan OS ponsel harian), serta alat sistem (`system`, `saver`, `limits`, `clip`, `backup`, `update`, `setup`). Semua diagram menggunakan orientasi vertikal (`flowchart TD`) tanpa tag HTML agar rapi di layar kecil.

- Acuan visual & komponen: `kadar.src.html` (`settings()`, `set_*`, `SETS`, `sfind`, `system()`, `saver()`, `limits()`, `clip()`, `backup()`, `update()`, `setup()`, `pinset()`)
- Prinsip bahasa: narasi Indonesia, label UI berbahasa Inggris sesuai aturan KADAR (kalimat kapital awal, tanpa titik di judul/tombol).

---

## 1. Settings Root & Search Settings (`SETS`)

Halaman utama **Settings** memadukan **6 petak cepat 2×3** (2 petak terang bisa ditarik langsung: `Brightness`, `Volume`; 4 petak tautan kadar redup: `Wi-Fi`, `Battery`, `Storage`, `Memory`), **strip 5 aksen warna + tombol Dark/Light**, dan **daftar sub-halaman** (termasuk sub-halaman AOSP gap yang dikelompokkan rapi). Tombol kaca pembesar di kanan atas membuka **Find a setting** (`sfind`) yang berbagi sumber data `SETS` dengan **Search everything**.

```mermaid
flowchart TD
    S0["Entry: All Apps / Start Tile / Quick Panel / Search"] --> S1["Settings Root"]
    S1 --> S2["Top Right: Search Icon (sfind)"]
    S2 --> S2A["Keyboard Auto-Open + Filter SETS"]
    S2A --> S2B{"Match Found?"}
    S2B -- "Yes" --> S2C["Tap Result -> Jump to Sub-page or System Tool"]
    S2B -- "No" --> S2D["stateView: No setting has that name"]

    S1 --> S3["Quick Tiles 2x3"]
    S3 --> Q1["Drag Brightness (0-100%, accent 100%)"]
    S3 --> Q2["Drag Volume (0-100%, accent 100%)"]
    S3 --> Q3["Tap Wi-Fi -> Wi-Fi Page"]
    S3 --> Q4["Tap Battery -> Battery Page"]
    S3 --> Q5["Tap Storage (6.1 GB free) -> Files"]
    S3 --> Q6["Tap Memory (1.6 of 2 GB used) -> Memory (system)"]

    S1 --> S4["Accent Strip (5 Colours) + Theme Toggle (Dark / Light)"]
    S1 --> S5["Category List"]
    S5 --> C1["Connectivity (Wi-Fi, Bluetooth, SIM & Mobile, Hotspot)"]
    S5 --> C2["Display, Sound, Notifications, Accessibility"]
    S5 --> C3["Security, Privacy & Permissions, Location, Default Apps, Gestures"]
    S5 --> C4["Storage, Battery, Memory, Keep Memory Free, Screen Time, Clipboard"]
    S5 --> C5["Date & Time, Language & Keyboard, Android Apps, Developer & Hardware, About"]
```

| Elemen Root | Sumber Data / Komponen | Aksi Utama |
|---|---|---|
| `Brightness` / `Volume` | Petak kadar `100%` (bisa ditarik mendatar) | Tarik langsung untuk ubah nilai |
| `Wi-Fi` / `Battery` | Petak kadar `34%` (keterangan) | Ketuk -> sub-halaman masing-masing |
| `Storage` | Petak kadar `34%` (`6.1 GB free`) | Ketuk -> buka app `Files` |
| `Memory` | Petak kadar `34%` (`1.6 of 2 GB used`) | Ketuk -> buka `Memory` (`system`) |
| Strip warna & tema | 5 tombol aksen (`AC`) + tombol `Sun`/`Moon` | Ubah aksen & Dark/Light seketika |
| `Search` (`sfind`) | Indeks `SETS` (nama + kata kunci EN/ID) | Ketuk hasil -> buka `set:*` atau `open:*` |

---

## 2. Connectivity (Wi-Fi, Bluetooth, SIM & Mobile Network, Hotspot & Tethering)

Dua sub-halaman (`Wi-Fi`, `Bluetooth`) sudah ada di `kadar.src.html`. Dua lainnya (**SIM & Mobile Network** dan **Hotspot & Tethering**) adalah **AOSP gap** yang mengikuti pola `page()` KADAR (saklar, lintasan `track`, `editor`, dan `stateView` jujur bila modem belum aktif).

```mermaid
flowchart TD
    C0["Settings -> Connectivity"] --> W0["Wi-Fi"]
    W0 --> W1["Toggle Wi-Fi (On / Off)"]
    W1 -- "On" --> W2["Network List (track: signal strength %)"]
    W2 --> W3{"Network Status?"}
    W3 -- "Connected" --> W4["Sheet: Forget this network"]
    W3 -- "Known" --> W5["Connect Immediately"]
    W3 -- "New / Secured" --> W6["Editor: Password -> Connect"]
    W1 -- "On" --> W7["Deck: Scan again"]

    C0 --> B0["Bluetooth"]
    B0 --> B1["Toggle Bluetooth (On / Off, visible as Mini OS)"]
    B1 -- "On" --> B2["Paired Devices (track: Connected 100% / Paired 0%)"]
    B2 --> B3{"Already Connected?"}
    B3 -- "Yes" --> B4["Sheet: Disconnect"]
    B3 -- "No" --> B5["Connect Device"]
    B1 -- "On" --> B6["Row: Pair a new device -> Scan Sheet + status inline"]

    C0 --> M0["SIM & Mobile Network (AOSP Gap)"]
    M0 --> M1{"Modem / SIM Detected?"}
    M1 -- "No" --> M2["stateView: No SIM or modem available"]
    M1 -- "Yes" --> M3["Toggle Mobile Data + Toggle Roaming"]
    M3 --> M4["Single-Choice: Preferred Network (4G / 3G)"]
    M3 --> M5["Row: Access Point Names (APN) -> Editor"]

    C0 --> H0["Hotspot & Tethering (AOSP Gap)"]
    H0 --> H1["Toggle Wi-Fi Hotspot (On / Off)"]
    H1 --> H2["Rows: Network Name (SSID) & Password -> Editor"]
    H0 --> H3["Toggle USB Tethering (RNDIS)"]
    H3 --> H4{"USB Cable Connected?"}
    H4 -- "No" --> H5["Disabled Row / Helper: Connect USB cable"]
    H4 -- "Yes" --> H6["Active RNDIS Indicator (e.g. 192.168.7.2)"]
```

| Sub-halaman | Status di KADAR | Komponen Kunci | Catatan Implementasi |
|---|---|---|---|
| **Wi-Fi** | Ada (`set_wifi`) | `toggle`, `track` sinyal, `editor` sandi, `sheet` Forget, tombol deck `Scan again` | Teks status `Off` / `Scanning…` / penjelasan panjang bar = kekuatan sinyal |
| **Bluetooth** | Ada (`set_bt`) | `toggle`, `track` perangkat, `sheet` Disconnect, `plain` Pair a new device | Saat `Off`, tampil petunjuk `Turn it on to see your devices.` |
| **SIM & Mobile Network** | **AOSP Gap** | `stateView` (no modem), `toggle` Data & Roaming, `single` 4G/3G, `editor` APN | Di perangkat tanpa modem aktif, wajib tampil `stateView` jujur tanpa angka palsu |
| **Hotspot & Tethering** | **AOSP Gap** | `toggle` Wi-Fi Hotspot, `toggle` USB Tethering (RNDIS), `editor` SSID & Password | Sangat relevan untuk debug/SSH USB RNDIS di Mini OS |

---

## 3. Display, Sound, Notifications & Accessibility

Tiga sub-halaman utama sudah ada di `kadar.src.html` (`set_display`, `set_sound`, `set_notif`). **Accessibility** ditambahkan sebagai **AOSP gap** untuk keterbacaan, sensitivitas gerak, dan kontras tinggi.

```mermaid
flowchart TD
    D0["Settings -> Experience"] --> DP["Display"]
    DP --> DP1["Slider: Brightness (drag 0-100%)"]
    DP --> DP2["Toggle: Dark theme"]
    DP --> DP3["Accent Colour Strip (5 choices)"]
    DP --> DP4["Single-Choice: Screen timeout (15s / 30s / 1m / 5m)"]
    DP --> DP5["Toggle: Lock rotation"]

    D0 --> SD["Sound"]
    SD --> SD1["Slider: Volume (drag 0-100%)"]
    SD --> SD2["Toggle: Vibrate (calls and alarms)"]
    SD --> SD3["Single-Choice: Ringtone (Ombak / Lonceng / Bambu)"]
    SD --> SD4["Single-Choice: Alarm sound (Gentle / Rising / Loud)"]

    D0 --> NF["Notifications"]
    NF --> NF1["Toggle: Focus (silences everything except alarms)"]
    NF --> NF2["Toggle: Quiet hours (22:00 to 06:00)"]
    NF --> NF3["Toggle: Show on the lock screen"]
    NF --> NF4["Per-App Toggles (Phone, Messages, Tasks, Brave, ...)"]

    D0 --> AC["Accessibility (AOSP Gap)"]
    AC --> AC1["Single-Choice: Text size (100% / 115% / 130%)"]
    AC --> AC2["Toggle: Reduce motion (disables turnstile & tile animations)"]
    AC --> AC3["Toggle: High contrast (stronger text & surface contrast)"]
```

| Sub-halaman | Status di KADAR | Isi / Pilihan | Catatan Desain |
|---|---|---|---|
| **Display** | Ada (`set_display`) | Brightness, Dark theme, 5 Accents, Timeout (`15s`/`30s`/`1m`/`5m`), Lock rotation | Nilai Brightness tersinkron dengan petak cepat & Quick Panel |
| **Sound** | Ada (`set_sound`) | Volume, Vibrate, Ringtone (`Ombak`/`Lonceng`/`Bambu`), Alarm (`Gentle`/`Rising`/`Loud`) | Volume tersinkron dengan tombol fisik (`PageUp`/`PageDown` di HTML) |
| **Notifications** | Ada (`set_notif`) | Focus, Quiet hours (`22:00 to 06:00`), Show on lock screen, per-app toggles | Notifikasi Android (mis. `Brave`) ikut muncul dengan keterangan `Android app` |
| **Accessibility** | **AOSP Gap** | Text size (`100%`/`115%`/`130%`), Reduce motion, High contrast | Menutup item "Belum diputuskan" High contrast di `07-design-system-kadar.md` |

---

## 4. Security, Privacy, Location, Default Apps & Gestures

Halaman **Lock and PIN** (`set_lock`, `pinset`) dan **Gestures** (`set_gestures`) sudah ada di `kadar.src.html`. **Privacy & App Permissions**, **Location / GPS**, dan **Default Apps** ditambahkan sebagai **AOSP gap** yang selaras dengan lembar izin 3-pilihan KADAR dan lembar **Open With** (`Always use this`).

```mermaid
flowchart TD
    P0["Settings -> Security & Privacy"] --> LK["Lock and PIN"]
    LK --> LK1["Toggle: Ask for a PIN"]
    LK --> LK2["Row: Change PIN -> pinset (6 digits x2)"]
    LK2 --> LK2A{"Both Entries Match?"}
    LK2A -- "No" --> LK2B["Error Text: Those did not match, start again"]
    LK2B --> LK2
    LK2A -- "Yes" --> LK2C["Save PIN + status inline: PIN changed"]
    LK --> LK3["Single-Choice: Lock after (Right away / 30s / 5m)"]
    LK --> LK4["Row: Lock the phone -> Lock Screen"]

    P0 --> PR["Privacy & App Permissions (AOSP Gap)"]
    PR --> PR1["Permission Groups: Camera / Microphone / Location / Storage"]
    PR1 --> PR2["Per-App List -> Tap App"]
    PR2 --> PR3["Sheet: While using / Only this time / Deny"]

    P0 --> LC["Location / GPS (AOSP Gap)"]
    LC --> LC1["Toggle: Location (On / Off)"]
    LC1 -- "On" --> LC2["Single-Choice: High accuracy / Battery saving / Device only"]
    LC1 -- "On" --> LC3["Per-App Location Access List"]

    P0 --> DA["Default Apps (AOSP Gap)"]
    DA --> DA1["Rows: Browser / PDF & Files Viewer / Phone / Messages"]
    DA1 --> DA2["Sheet: Select Handler (Synced with Open With 'Always use this')"]

    P0 --> GS["Gestures (Reference)"]
    GS --> GS1["Read-only list: Back, Start, Open apps, Quick panel, Search, One hand"]
```

| Sub-halaman | Status di KADAR | Komponen Kunci | Keterkaitan |
|---|---|---|---|
| **Lock and PIN** | Ada (`set_lock`, `pinset`) | `toggle`, `plain` -> keypad 6 digit 2×, `single` jeda kunci, `plain` Lock now | Salah ketik memicu reset 2 langkah; konfirmasi lewat status inline di header/baris |
| **Privacy & App Permissions** | **AOSP Gap** | Daftar grup izin -> daftar app -> `sheet` 3 opsi (`While using` / `Only this time` / `Deny`) | Selaras dengan aturan lembar izin di `07-design-system-kadar.md` |
| **Location / GPS** | **AOSP Gap** | `toggle`, `single` mode akurasi, daftar app | Jika GPS tidak tersedia di perangkat, tampil `stateView` / label `Unavailable` |
| **Default Apps** | **AOSP Gap** | `plain` per kategori -> `sheet` pilih aplikasi | Satu sumber kebenaran dengan opsi `Always use this` di `Files -> Open With` |
| **Gestures** | Ada (`set_gestures`) | Daftar baca-saja `lr` (ikon + nama + keterangan) | Menjelaskan navigasi tanpa tombol Back/Start di dek |

---

## 5. Storage, Power & System Tools

Seluruh alat sistem di bagian ini sudah dirancang di `kadar.src.html` kecuali **Language & Keyboard** dan **Factory Reset** yang ditambahkan sebagai **AOSP gap**.

### 5.1 Storage, Battery, Memory & Daily System Tools

```mermaid
flowchart TD
    T0["Settings -> Storage, Power & Tools"] --> ST["Storage Overview (6.1 GB free) -> Open Files"]

    T0 --> BT["Battery"]
    BT --> BT1["Big Numeral (%) + Usage Curve SVG + Estimate"]
    BT1 --> BT2["Top Usage Tracks (Phone / Music / Screen) -> Open Screen Time"]
    BT1 --> BT3["Deck Toggle: Battery saver on / off"]

    T0 --> MM["Memory (system)"]
    MM --> MM1["16 MB Cell Grid + 8 CPU Core Bars + Temp / Uptime"]
    MM1 --> MM2["Tap Category Chip (Android / System / Mini OS / Cache) to Highlight"]
    MM2 --> MM3["Link / Open: Keep memory free (saver)"]

    T0 --> SV["Keep memory free (saver)"]
    SV --> SV1["Drag Vertical Level: Target Free RAM (MB)"]
    SV1 --> SV2["Preview List: Would close, oldest first"]
    SV2 --> SV3["Deck Button: Free it now -> Stop Idle Apps & status inline"]

    T0 --> LM["Screen Time (limits)"]
    LM --> LM1["Big Numeral: Total Used Today (h m)"]
    LM1 --> LM2["App Tracks: Drag Row Horizontally to Adjust Daily Limit"]
    LM2 --> LM3{"Usage >= Limit?"}
    LM3 -- "Yes" --> LM4["Row Fill 100% + Label: Paused"]
    LM3 -- "No" --> LM5["Show Remaining Minutes"]
    LM1 --> LM6["Deck: Done"]

    T0 --> CL["Clipboard History (clip)"]
    CL --> CL1{"Has Copied Items?"}
    CL1 -- "No" --> CL2["stateView: Nothing copied"]
    CL1 -- "Yes" --> CL3["Tracks Decay Over 1 Hour + Pin Button"]
    CL3 --> CL4["Tap Track -> Copy Again"]
    CL3 --> CL5["Deck: Clear unpinned"]
```

### 5.2 Time, Language, Backup, Update, About, Factory Reset & First Setup

```mermaid
flowchart TD
    U0["Settings -> System & About"] --> DT["Date and time"]
    DT --> DT1["Toggle: Set from the network"]
    DT --> DT2["Single-Choice: 24-hour / 12-hour"]
    DT --> DT3["Track Slider: Time zone (UTC-12 to UTC+14)"]

    U0 --> LK["Language & Keyboard (AOSP Gap)"]
    LK --> LK1["Row: System Language -> Single-Choice Sheet"]
    LK --> LK2["Toggle: Keyboard Word Suggestions & Haptics"]

    U0 --> BK["Backup (to microSD)"]
    BK --> BK1{"microSD Card Ready?"}
    BK1 -- "No" --> BK2["stateView: Insert microSD card"]
    BK1 -- "Yes" --> BK3["Toggle Categories (Tracks) + Total Size"]
    BK3 --> BK4["Deck: Back up now"]
    BK4 --> BK5["Full-Screen Kadar Level (0-100%) -> Done / Cancel"]

    U0 --> UP["System update"]
    UP --> UP1["Latest Version (e.g. 0.4) + Release Notes + Size"]
    UP1 --> UP2["Deck: Download (track %) -> Restart and install"]
    UP1 --> UP3["Previous Kept Versions (e.g. 0.3 in use, 0.2 previous)"]
    UP3 --> UP4["Rollback Action: Go back to previous version"]

    U0 --> AB["About"]
    AB --> AB1["Specs: Mini OS Version / Device / DockDroid / Storage"]
    AB --> AB2["Care Links: System update / Backup / Power"]
    AB --> AB3["Row: Run first setup again -> Confirm Sheet -> Setup"]
    AB --> AB4["Factory Reset (AOSP Gap) -> Sheet with holdBtn 800ms"]

    AB3 --> SU["First Setup (5 Steps with Top Progress Bar)"]
    SU --> SU0["Step 1: Clock (24h/12h) & Time zone"]
    SU0 --> SU1["Step 2: Accent Colour & Dark/Light Theme"]
    SU1 --> SU2["Step 3: Wi-Fi (or Skip)"]
    SU2 --> SU3["Step 4: Lock PIN 6 digits (or Skip)"]
    SU3 --> SU4["Step 5: Ready (level 100%) -> Start"]
```

| Alat / Sub-halaman | Pola Kadar Utama | Aksi Dek / Destruktif | Catatan Kejujuran Data |
|---|---|---|---|
| **Storage Overview** | Petak `34%` di Root Settings | Ketuk -> masuk `Files` | Ukuran bebas mengikuti partisi asli |
| **Battery** | Angka besar + kurva SVG + `track` konsumsi | Toggle `Battery saver` di dek | Status charging ikut ditampilkan bila terhubung daya |
| **Memory (`system`)** | Grid sel `16 MB` + 8 batang core CPU | Chip filter pemilik RAM | Mini OS tidak memiliki angka terpisah per app bawaan (`Built in`) |
| **Keep memory free (`saver`)** | `level` vertikal yang bisa ditarik | `Free it now` di dek | Daftar `Would close` dihitung langsung dari proses terbuka |
| **Screen Time (`limits`)** | `track` yang ditarik mendatar | `Done` di dek | Batas tercapai menampilkan status `Paused` |
| **Clipboard (`clip`)** | `track` menyusut 60 menit + tombol `Pin` | `Clear unpinned` di dek | Kosong menampilkan `stateView: Nothing copied` |
| **Date & Time** | `toggle`, `single`, `track` drag UTC | — | Berpengaruh ke seluruh jam sistem & Setup langkah 1 |
| **Language & Keyboard** | **AOSP Gap** — `plain` + `sheet` + `toggle` | — | Kolom sandi wajib mematikan saran kata |
| **Backup** | Daftar kategori `track` -> `level` penuh 0–100% | `Back up now` / `Cancel` / `Done` | Jika microSD tidak ada -> `stateView` |
| **System Update** | Angka versi + `track` unduh + slot versi lama | `Download` / `Restart and install` / `Undo` rollback | Nomor versi di HTML (`0.2/0.3/0.4`) hanya contoh |
| **About & Factory Reset** | Daftar `plain` + **AOSP Gap** reset pabrik | **`holdBtn` 800 ms** untuk Factory Reset | Tidak boleh ada reset tanpa tahan penuh 800 ms |
| **First Setup** | 5 ruas bar kemajuan di atas | `Back` & `Next` / `Skip` / `Start` | Pengecualian KADAR: tombol `Back` boleh muncul di Setup awal |
