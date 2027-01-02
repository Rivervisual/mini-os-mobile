# Settings — Daily-Driver Feature & UX Flow Spec (KADAR UI)

Spesifikasi lengkap **Settings** untuk Mini OS Daily-Driver v1 berbasis bahasa desain KADAR. Semua narasi berbahasa Indonesia, label antarmuka berbahasa Inggris (huruf kapital awal kalimat, tanpa titik di judul/tombol).

---

## 1. Tujuan & Filosofi KADAR

**Settings** adalah pusat kendali tunggal perangkat Mini OS yang menyatukan pengaturan inti OS, konektivitas, privasi/izin aplikasi, alat sistem harian, serta pintu masuk ke **Android Apps (DockDroid)** dan **Developer & Hardware**.

- **Komponen KADAR utama:** 6 petak kadar cepat `2×3` di halaman root (`Brightness` & `Volume` aktif `100%` bisa ditarik mendatar; `Wi-Fi`, `Battery`, `Storage`, `Memory` redup `34%` sebagai tautan status), strip 5 aksen warna + saklar tema Dark/Light, dan daftar sub-halaman berbasis `track`, `toggle`, `single`, `slider`, `editor`, `sheet`, serta `holdBtn` 800 ms untuk aksi destruktif.
- **Upgrade dari MVP ke Daily-Driver:** MVP hanya menyediakan Wi-Fi, Bluetooth, Display, Sound, Notifications, Lock & PIN, Date & Time, Gestures, Android Apps, dan About dasar. Versi Daily-Driver v1 melengkapi paritas AOSP penuh: **SIM & Mobile Network**, **Hotspot & Tethering (Wi-Fi Hotspot + USB RNDIS)**, **Accessibility**, **Privacy & App Permissions** (3 opsi izin), **Location / GPS**, **Default Apps**, **Language & Keyboard**, **Factory Reset** (`holdBtn` 800 ms), serta **Developer & Hardware** dan integrasi **Search Everything** (`SETS`).

---

## 2. Daftar Fitur Lengkap (Daily-Driver v1)

| Fitur | Status | Komponen & Gestur KADAR | Kebutuhan OS / HAL |
|---|---|---|---|
| **Settings Root + Quick Sliders** | Core KADAR | 6 petak `2×3`; tarik mendatar `Brightness`/`Volume`; ketuk `Wi-Fi`/`Battery`/`Storage`/`Memory` | `os-hal` backlight & audio mixer; cache status bar |
| **Search Settings (`sfind`)** | Core KADAR | Ikon kaca pembesar kanan atas -> keyboard `kbd()` auto-open, filter `SETS` | Indeks `SETS` terpusat (berbagi dengan Search Everything) |
| **Theme & 5 Accents Strip** | Core KADAR | 5 tombol aksen + tombol `Sun`/`Moon` (Dark/Light) | `UiTokens` theme store, `tint()` |
| **Wi-Fi** | Core KADAR | `toggle`, daftar `track` sinyal, `editor` sandi, `sheet` Forget & Static IP, dek `Scan again` | `wpa_supplicant` / `os-hal::net::wifi` |
| **Bluetooth** | Core KADAR | `toggle`, daftar `track` perangkat, `sheet` Pair/Connect/Rename/Forget | `bluez` / `os-hal::net::bt` |
| **SIM & Mobile Network** | AOSP Parity | `toggle` Data & Roaming, `single` 4G/3G, `editor` APN, `stateView` jujur tanpa modem | `os-hal::modem` (status SIM, APN, RAT) |
| **Hotspot & Tethering** | AOSP Parity | `toggle` Wi-Fi Hotspot (`editor` SSID/password), `toggle` USB RNDIS, hitungan perangkat terhubung | `hostapd` / `dnsmasq` / `os-hal::net::tethering` |
| **Display** | Core KADAR | `slider` Brightness, `toggle` Dark theme, 5 accents, `single` Timeout (`15s`/`30s`/`1m`/`5m`), `toggle` Rotation lock | `os-hal::display` & compositor config |
| **Sound** | Core KADAR | `slider` Volume, `toggle` Vibrate, `single` Ringtone (`Ombak`/`Lonceng`/`Bambu`), `single` Alarm tone (`Gentle`/`Rising`/`Loud`) | `os-hal::audio` & vibrator motor |
| **Notifications** | Core KADAR | `toggle` Focus, `toggle` Quiet hours (`22:00 to 06:00`), `toggle` Lock screen, `toggle` per-app (termasuk Android apps) | Daemon notifikasi Mini OS + bridge DockDroid |
| **Accessibility** | AOSP Parity | `single` Text size (`100%`/`115%`/`130%`), `toggle` Reduce motion, `toggle` High contrast | Skala font global `os-ui`, flag animasi & kontras `UiTokens` |
| **Lock & PIN** | Core KADAR | `toggle` Require PIN, `pinset` 6 digit 2×, `single` Lock delay (`Right away`/`30s`/`5m`), `plain` Lock now | Penyimpanan hash PIN aman di `/var/lib/minios/` |
| **Privacy & App Permissions** | AOSP Parity | Grup `Camera`/`Microphone`/`Location`/`Storage` -> daftar app -> `sheet` 3 opsi (`While using`/`Only this time`/`Deny`) | Manajer izin terpusat Mini OS & bridge APK |
| **Location / GPS** | AOSP Parity | `toggle` Location, `single` mode akurasi, daftar akses per-app, `stateView` bila GPS absen | `os-hal::gps` / sensor hub |
| **Default Apps** | AOSP Parity | `plain` per kategori (`Browser`/`PDF & Files`/`Phone`/`Messages`) -> `sheet` pilih handler | Registry MIME/intent (sinkron dengan `Open With`) |
| **Storage Overview** | Core KADAR | Petak `34%` (`6.1 GB free`) -> ketuk membuka `Files` | `statvfs` partisi `/data` & microSD |
| **Battery** | Core KADAR | Angka besar + `curve` SVG pemakaian + `track` per-app + dek `Battery saver` | `os-hal::power` (`/sys/class/power_supply/*`) |
| **Date & Time** | Core KADAR | `toggle` Automatic (NTP), `single` 24h/12h, `track` slider UTC offset | `systemd-timesyncd` / `chrony` / `os-hal::rtc` |
| **Language & Keyboard** | AOSP Parity | `plain` System language -> `sheet`, `toggle` Word suggestions & Haptics | Locale table & konfigurasi `mini/keyboard.rs` |
| **Screen Time (`limits`)** | Upgrade Daily-Driver | Angka besar total hari ini + `track` tarik mendatar batas harian per app (`Paused` saat penuh) | Tracker durasi foreground di `os-init` |
| **Keep Memory Free (`saver`)** | Upgrade Daily-Driver | `level` vertikal target RAM kosong + pratinjau `Would close` + dek `Free it now` | `/proc/meminfo` & `dockdroid` freeze/kill |
| **Clipboard History (`clip`)** | Upgrade Daily-Driver | `track` menyusut 60 menit + tombol `Pin` + dek `Clear unpinned` | Clipboard daemon in-memory (tanpa riwayat kolom sandi) |
| **Backup** | Upgrade Daily-Driver | Checklist `track` kategori ke microSD + layar `level` progres 0–100% + Restore | Mount microSD & arsip tar/zstd terverifikasi |
| **System Update** | Upgrade Daily-Driver | Angka versi, catatan rilis, `track` unduh + SHA256, `Restart and install`, slot rollback otomatis | Updater atomik A/B atau slot rootfs + verifikasi SHA256 |
| **About & Factory Reset** | AOSP Parity | Info OS/Device/DockDroid/Storage, link Care, `Run first setup again`, `Factory Reset` (`holdBtn` 800 ms) | Skrip reset aman `/data` & profil user |
| **First Setup (5 steps)** | Core KADAR | Progress bar 5 ruas: Clock/TZ -> Accent/Theme -> Wi-Fi -> PIN -> Ready | Wizard boot pertama (boleh pakai tombol `Back` di dek) |
| **Android Apps Hub** | Core KADAR | Link ke sub-halaman `Settings -> Android Apps` (spesifikasi terpisah di `android-apps.md`) | `dockdroid` daemon |
| **Developer & Hardware Hub** | Upgrade Daily-Driver | Link ke sub-halaman `Settings -> Developer & Hardware` (spesifikasi terpisah di `dev-hardware.md`) | `os-hal::sensor`, GPU, RNDIS |

---

## 3. Peta Halaman, Sub-Halaman, Sheet & Dek

Semua sasaran sentuh minimal **44 px CSS (88 px perangkat)**. Aturan chevron `<` di kiri atas: **tidak** muncul di halaman **Settings Root**, **selalu** muncul di seluruh sub-halaman dan halaman detail kecuali yang memiliki tombol `Cancel`/`Done` eksplisit di dek.

| Halaman / Sub-halaman | Chevron `<` | Isi Utama | Aksi Dek (Bawah) | Sheet / Editor Terkait |
|---|---|---|---|---|
| **Settings Root** | Tidak | 6 petak cepat `2×3`, strip 5 aksen + tema, daftar kategori | Tanpa dek (ruang gestur pill) | `sfind` (Search Settings) |
| **Wi-Fi** | Ya | Saklar On/Off, daftar `track` sinyal | `Scan again` (saat On) | Editor Password, Sheet Forget / Static IP |
| **Bluetooth** | Ya | Saklar On/Off, daftar perangkat `track` | `Pair a new device` (saat On) | Sheet Connect / Rename / Forget |
| **SIM & Mobile Network** | Ya | Saklar Data & Roaming, 4G/3G, APN | — (atau `Retry` jika error) | Editor APN |
| **Hotspot & Tethering** | Ya | Saklar Wi-Fi Hotspot, USB RNDIS, hitungan terhubung | — | Editor SSID & Password |
| **Display** | Ya | Slider Brightness, Dark theme, 5 aksen, Timeout, Rotation | — | — |
| **Sound** | Ya | Slider Volume, Vibrate, Ringtone, Alarm tone | — | — |
| **Notifications** | Ya | Focus, Quiet hours, Lock screen, daftar saklar per-app | — | — |
| **Accessibility** | Ya | Text size (`100%`/`115%`/`130%`), Reduce motion, High contrast | — | — |
| **Lock & PIN** | Ya | Saklar PIN, Change PIN, Lock delay, Lock now | — | Keypad `pinset` (6 digit 2×) |
| **Privacy & Permissions** | Ya | 4 grup izin -> daftar aplikasi | — | Sheet 3 opsi (`While using`/`Only this time`/`Deny`) |
| **Location / GPS** | Ya | Saklar Location, mode akurasi, daftar app | — | — |
| **Default Apps** | Ya | Kategori (`Browser`/`PDF & Files`/`Phone`/`Messages`) | — | Sheet pilih handler |
| **Battery** | Ya | Angka besar `%`, kurva SVG, daftar `track` per-app | `Battery saver on/off` | — |
| **Date & Time** | Ya | Saklar NTP, 24h/12h, slider `track` UTC | — | — |
| **Language & Keyboard** | Ya | System language, saklar saran kata & haptics | — | Sheet pilih bahasa |
| **Screen Time (`limits`)** | Ya | Angka besar total hari ini, `track` tarik batas per-app | `Done` | — |
| **Keep Memory Free (`saver`)** | Ya | `level` vertikal target RAM, daftar `Would close` | `Free it now` | Status inline di header jumlah MB bebas |
| **Clipboard History (`clip`)** | Ya | Daftar `track` menyusut 60 menit + ikon `Pin` | `Clear unpinned` | — |
| **Backup** | Ya | Daftar `track` kategori + ukuran total | `Back up now` / `Restore` | Layar penuh `level` (0–100%, `Cancel`/`Done`) |
| **System Update** | Ya | Versi baru, ukuran, slot versi aktif & sebelumnya | `Download` / `Restart and install` | Rollback ke versi sebelumnya |
| **About & Factory Reset** | Ya | Spesifikasi OS/Device/Storage, link Care | — | Sheet Factory Reset (`holdBtn` 800 ms) |
| **First Setup (5 steps)** | Tidak | Progress bar 5 ruas di atas | `Back` & `Next` / `Skip` / `Start` | — |

---

## 4. Flow Antar-Halaman & Menu

### 4.1 Alur Utama Settings Root & Konektivitas

```mermaid
flowchart TD
    S0["Entry: Start Tile / All Apps / Quick Panel / Search"] --> S1["Settings Root"]
    S1 --> S2["Top Right: Search Icon (sfind)"]
    S2 --> S2A["Keyboard Auto-Open + Filter SETS"]
    S2A --> S2B{"Match Found?"}
    S2B -- "Yes" --> S2C["Jump Directly to Sub-page or System Tool"]
    S2B -- "No" --> S2D["stateView: No setting has that name"]

    S1 --> Q["Quick Tiles 2x3"]
    Q --> Q1["Drag Brightness / Volume (100% Active)"]
    Q --> Q2["Tap Wi-Fi -> Wi-Fi Page"]
    Q --> Q3["Tap Battery -> Battery Page"]
    Q --> Q4["Tap Storage -> Open Files"]
    Q --> Q5["Tap Memory -> Open Memory App"]

    S1 --> C0["Connectivity"]
    C0 --> W["Wi-Fi: Toggle / Scan / Track List"]
    W --> W1{"Network Action"}
    W1 -- "New Secured" --> W2["Editor: Password -> Connect"]
    W1 -- "Connected" --> W3["Sheet: Static IP / Forget Network"]

    C0 --> B["Bluetooth: Toggle / Paired List"]
    B --> B1["Sheet: Pair / Connect / Rename / Forget"]

    C0 --> M["SIM & Mobile Network"]
    M --> M1{"Modem / SIM Present?"}
    M1 -- "No" --> M2["stateView: No SIM or modem available"]
    M1 -- "Yes" --> M3["Data / Roaming / 4G-3G / APN Editor"]

    C0 --> H["Hotspot & Tethering"]
    H --> H1["Wi-Fi Hotspot (SSID / Password / Count)"]
    H --> H2["USB RNDIS Tethering (192.168.7.2)"]
```

### 4.2 Alur Keamanan, Privasi, Pengalaman & Alat Sistem Harian

```mermaid
flowchart TD
    R0["Settings Root -> Categories"] --> EX["Experience"]
    EX --> DP["Display (Brightness / Theme / 5 Accents / Timeout / Rotation)"]
    EX --> SD["Sound (Volume / Vibrate / Ringtone / Alarm)"]
    EX --> NF["Notifications (Focus / Quiet Hours / Lock Screen / Per-App)"]
    EX --> AC["Accessibility (Text Size / Reduce Motion / High Contrast)"]

    R0 --> SP["Security & Privacy"]
    SP --> LK["Lock & PIN"]
    LK --> LK1["Change PIN (pinset 6 digits x2)"]
    LK1 --> LK2{"Entries Match?"}
    LK2 -- "No" --> LK3["Error Text: Those did not match, start again"]
    LK3 --> LK1
    LK2 -- "Yes" --> LK4["Save PIN + inline header status: PIN changed"]

    SP --> PR["Privacy & App Permissions"]
    PR --> PR1["Camera / Mic / Location / Storage -> App List"]
    PR1 --> PR2["Sheet: While using / Only this time / Deny"]

    SP --> LC["Location / GPS (Toggle / Accuracy / Per-App)"]
    SP --> DA["Default Apps (Browser / Files / Phone / Messages)"]

    R0 --> TL["Daily System Tools"]
    TL --> ST["Screen Time (limits): Drag Row to Set Daily Limit"]
    TL --> SV["Keep Memory Free (saver): Drag Level -> Free it now"]
    TL --> CL["Clipboard History (clip): Pin / Clear Unpinned"]
    TL --> BT["Battery: Curve + Per-App + Battery Saver Toggle"]
```

### 4.3 Alur Backup, System Update, Factory Reset (`holdBtn`) & Degraded Paths

```mermaid
flowchart TD
    A0["Settings -> System & About"] --> BK["Backup (to microSD)"]
    BK --> BK1{"microSD Ready?"}
    BK1 -- "No" --> BK2["stateView: Insert microSD card"]
    BK1 -- "Yes" --> BK3["Select Categories -> Back up now"]
    BK3 --> BK4["Full-Screen Kadar Level (0-100%)"]
    BK4 --> BK5["Done + inline header status: Backup saved"]

    A0 --> UP["System Update"]
    UP --> UP1["Check Server -> Available Version + Size"]
    UP1 --> UP2{"Network OK?"}
    UP2 -- "No" --> UP3["stateView: Offline (Check connection)"]
    UP2 -- "Yes" --> UP4["Download (track %) -> Verify SHA256"]
    UP4 --> UP5{"SHA256 Valid?"}
    UP5 -- "No" --> UP6["Inline error banner / stateView: Download corrupted, retry"]
    UP5 -- "Yes" --> UP7["Restart and install (Auto-Rollback on fail)"]

    A0 --> AB["About"]
    AB --> SU["Run first setup again -> 5-Step Wizard"]
    AB --> FR["Factory Reset"]
    FR --> FR1["Confirm Sheet: Erase all data?"]
    FR1 --> FR2["holdBtn (800ms) Red Fill"]
    FR2 -- "Released Early" --> FR3["Cancel Reset (Safe)"]
    FR2 -- "Held Full 800ms" --> FR4["Wipe User Data & Reboot"]

    A0 --> L1["Android Apps Hub (android-apps.md)"]
    A0 --> L2["Developer & Hardware Hub (dev-hardware.md)"]
```

---

## 5. Matriks Keadaan Layar (State Matrix)

| Keadaan | Halaman Terdampak | Tampilan `stateView` / UI (Bahasa Inggris) | Aksi Pemulihan di Dek |
|---|---|---|---|
| **Normal** | Semua halaman | Data asli perangkat, kadar sesuai nilai nyata | Aksi utama sesuai konteks halaman |
| **Empty** | `sfind`, `Clipboard`, `Wi-Fi` scan | `No setting has that name` / `Nothing copied` / `No networks found` | `Clear search` / `Scan again` |
| **Loading** | `Wi-Fi`, `Bluetooth`, `System Update`, `Backup` | Petak berkedip (`1100 ms`) atau label `Scanning…` / `Checking for updates…` | `Cancel` (bila operasi panjang) |
| **Error** | `PIN` mismatch, `SHA256` gagal, `Wi-Fi` wrong password | Bingkai merah + kalimat jelas tanpa kode galat | `Try again` / `Retry` |
| **Degraded / Hardware-Gap** | `SIM & Mobile`, `Location/GPS`, `Backup` tanpa microSD, `USB RNDIS` tanpa kabel | `No SIM or modem available` / `GPS unavailable` / `Insert microSD card` / `Connect USB cable` | Tombol terkait dimatikan secara jujur atau `Retry` |
| **Offline** | `System Update`, `NTP Date & Time` | `Offline` — `Connect to Wi-Fi to check for updates` | `Open Wi-Fi` / `Retry` |

---

## 6. Keterkaitan Lintas-App (Cross-App Flows)

- **Entry Points:**
  - **Live Tile Start:** `1×1` (ikon roda gigi), `2×1` (nama + status ringkas mis. Wi-Fi/baterai), `2×2` (dua slider cepat Brightness/Volume + status), `4×2` (slider cepat + status Wi-Fi/Battery/Storage/Memory).
  - **Quick Panel:** ketuk ikon gear atau tahan tombol konektivitas untuk melompat ke sub-halaman terkait.
  - **Search Everything:** kata kunci dari `SETS` membuka langsung sub-halaman tanpa melewati root.
  - **App lain:** `Browser` (`Open Settings -> Android Apps`), `Files` (`Open With -> Always use this` sinkron ke `Default Apps`), `Memory` (tautan ke `Keep memory free`), `Battery` (tautan ke `Screen Time`).
- **Outgoing Links:** `Storage` -> `Files`, `Memory` -> `Memory` app, `Battery` -> `Screen Time`, `Android Apps` -> `android-apps.md`, `Developer & Hardware` -> `dev-hardware.md`, `About` -> `First Setup` (5 langkah).

---

## 7. Model Data & Kebutuhan Backend Rust

- **Penyimpanan:** konfigurasi sistem di `/etc/minios/settings.toml` (atau JSON atomik tulis-temp-rename), riwayat clipboard hanya di memori (RAM) dan dihapus saat reboot/kunci opsional, catatan `Screen Time` di SQLite/JSONL harian.
- **Trait `os-hal`:** `DisplayHal`, `AudioHal`, `NetWifiHal`, `NetBtHal`, `ModemHal`, `TetherHal`, `PowerHal`, `GpsHal`, `RtcHal` — **dilarang** melakukan I/O `/sys` atau `/proc` di dalam fungsi render (`gambar()`); semua bacaan memakai cache/background thread.
- **Batas 2 GB RAM & 60 FPS GPU:** Settings ringan (tanpa rasterisasi CPU besar); pembaruan slider langsung mengirim perubahan ke compositor `DrawList` dengan target `0` baris `LAMBAT` di `/run/os-gpu.log`.
