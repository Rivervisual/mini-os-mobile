# KADAR UI — Master UX Flow Index & AOSP Scope Matrix

Dokumen indeks utama alur UX untuk **Mini OS (KADAR UI)** yang menghubungkan seluruh sub-dokumen alur di `docs/flows/`, matriks cakupan **AOSP vs KADAR Source of Truth vs Mini OS**, arsitektur navigasi induk, serta checklist keputusan terbuka untuk tim UX.

- Semua diagram Mermaid menggunakan orientasi vertikal (`flowchart TD`) tanpa tag HTML agar nyaman dibaca di layar kecil.
- Narasi menggunakan bahasa Indonesia; seluruh label UI tetap berbahasa Inggris sesuai aturan KADAR.

> **Aturan UI Permanen (Finalized)**
> 1. **No Toast (`.snk` dilarang di seluruh UI):** tidak ada toast/snackbar melayang. Feedback tampil langsung di state layar (header subtitle, list, atau toggle); aksi hapus permanen memakai `holdBtn` / `Trash`.
> 2. **Icon-First (`002 Rounded Thoughtful UI` — 110 SVG):** tombol dek, tab, filter, dan toolbar memakai ikon saja (+ `aria-label` untuk aksesibilitas), bukan teks.

---

## 1. Index Dokumen Alur (`flows/00` – `flows/05`)

| # | Dokumen | Cakupan Utama |
|---|---|---|
| 00 | [flows/00-os-shell-and-index.md](flows/00-os-shell-and-index.md) | Shell OS: Lock Screen, Start (Live Tiles & Edit/Stack), All Apps, Quick Panel & Notifications, Task View, Search Everything, Power Menu, Volume |
| 01 | [flows/01-comms-and-pim.md](flows/01-comms-and-pim.md) | Komunikasi & PIM: Phone, Contacts, Messages, Clock (Timer/Stopwatch/Alarm), Calendar, Tasks, Notes |
| 02 | [flows/02-media-and-files.md](flows/02-media-and-files.md) | Media & Berkas: Files (Blocks/List, Search, Zip, Open With, Trash, Large Files), Photos (Grid/Comb, Viewer, EXIF, Crop), Camera, Music, Recorder |
| 03 | [flows/03-utilities-and-tools.md](flows/03-utilities-and-tools.md) | Utilitas Harian: Weather, Water, Calculator, Compass |
| 04 | [flows/04-settings-and-system.md](flows/04-settings-and-system.md) | Settings Root & `SETS` Search, seluruh sub-halaman AOSP + KADAR (Connectivity, Display/Sound/Notifications/Accessibility, Security/Privacy/Location/Default Apps, Storage/Battery/Memory/Saver/Limits/Clipboard/Date/Language/Backup/Update/About/Factory Reset/First Setup) |
| 05 | [flows/05-dockdroid-and-dev-tools.md](flows/05-dockdroid-and-dev-tools.md) | Android Apps Hub (DockDroid), Browser Launcher, Terminal Standalone, Developer & Hardware (`3D Benchmark`, `Diagnostics`, `Gyro Live`, `Speed Test`), Unified Degraded / Hardware-Gap States |
| — | [../simulator.html](../simulator.html) | Live OS Simulator 1 HP (engine `Phone` asli KADAR + semua app & ekstensi) |

---

## 2. Master Architecture Diagram

```mermaid
flowchart TD
    L0["Lock Screen / PIN Pad"] --> ST["Start Screen (Live Tiles & Stacks)"]
    ST --> AA["Swipe Left: All Apps List"]
    ST --> QP["Swipe Down: Quick Panel & Notifications"]
    ST --> TV["Hold Pill / Swipe Up: Task View"]
    ST --> SR["Pull Down / Pill Right: Search Everything"]

    AA --> CORE["Core Native Mini OS Apps (Phone, Contacts, Messages, Clock, Calendar, Tasks, Notes, Files, Photos, Camera, Music, Recorder, Weather, Water, Calculator, Compass)"]
    AA --> STD["Standalone Prototypes (Terminal, Browser)"]
    AA --> SET["Settings Root + Search Settings (SETS)"]

    SET --> SAOSP["AOSP + KADAR Sub-pages (Connectivity, Display, Sound, Notifications, Accessibility, Lock & PIN, Privacy & Permissions, Location, Default Apps, Date & Time, Language & Keyboard, About & Factory Reset)"]
    SET --> SSYS["System Tools (Storage -> Files, Battery, Memory, Keep Memory Free, Screen Time, Clipboard, Backup, System Update, First Setup)"]
    SET --> SDROID["Android Apps Hub (DockDroid Container & APKs)"]
    SET --> SDEV["Developer & Hardware (3D Benchmark, Diagnostics, Gyro Live, Speed Test)"]

    STD --> BR["Browser -> DockDroid Android Browser"]
    SDROID --> BR

    DROP["Dropped Scope (Mail, Windows .exe, FM Radio)"] -. "Removed" .-> AA
```

---

## 3. AOSP vs KADAR Source of Truth vs Mini OS Scope Matrix

Matriks ini memetakan setiap fitur agar tidak ada duplikasi atau celah antara standar ponsel harian (AOSP), sumber kebenaran visual (`kadar.src.html`), dan cakupan implementasi Mini OS.

| Kategori / Aplikasi | AOSP | KADAR (`kadar.src.html`) | Keputusan Mini OS | Lokasi / Jalur |
|---|---|---|---|---|
| **Shell: Lock, Start, All Apps, Quick Panel, Task View, Search** | Ada | Ada | **Native Mini OS** | OS Shell (`flows/00`) |
| **Phone & Contacts** | Ada | Ada | **Native Mini OS** (Degraded jika no modem) | All Apps / Start (`flows/01`) |
| **Messages (SMS)** | Ada | Ada (sample) | **Native Mini OS** (Degraded jika no modem) | All Apps / Start (`flows/01`) |
| **Clock (Alarm, Timer, Stopwatch)** | Ada | Ada | **Native Mini OS** | All Apps / Start (`flows/01`) |
| **Calendar, Tasks, Notes** | Ada / Opsional | Ada | **Native Mini OS** | All Apps / Start (`flows/01`) |
| **Files & Viewer (PDF, zip, media)** | Ada | Ada | **Native Mini OS** | All Apps / Start (`flows/02`) |
| **Photos / Gallery (+ EXIF, Crop)** | Ada | Ada | **Native Mini OS** | All Apps / Start (`flows/02`) |
| **Camera** | Ada | Ada (sample) | **Native Mini OS** (Degraded jika no sensor) | All Apps / Start (`flows/02`) |
| **Music & Recorder** | Ada | Ada (sample) | **Native Mini OS** (Degraded jika no audio/mic) | All Apps / Start (`flows/02`) |
| **Weather, Water, Calculator, Compass** | Sebagian | Ada | **Native Mini OS** (`Weather`/`Compass` degraded) | All Apps / Start (`flows/03`) |
| **Terminal** | Tidak ada | Tidak ada (draft baru) | **Standalone Prototype** | All Apps / Start (`flows/05`) |
| **Browser** | Ada | Via Android | **Standalone Launcher** -> Browser Android | All Apps / Start (`flows/05`) |
| **Wi-Fi, Bluetooth, Display, Sound, Notifications, Lock & PIN, Date & Time, Gestures, Battery, About** | Ada | Ada | **In Settings** | `Settings` (`flows/04`) |
| **SIM & Mobile Network, Hotspot & Tethering (RNDIS)** | Ada | Belum ada (**AOSP Gap**) | **In Settings** | `Settings -> Connectivity` (`flows/04`) |
| **Accessibility (Text size, Reduce motion, High contrast)** | Ada | Sebagian (**AOSP Gap**) | **In Settings** | `Settings -> Accessibility` (`flows/04`) |
| **Privacy & App Permissions, Location / GPS, Default Apps** | Ada | Belum ada (**AOSP Gap**) | **In Settings** | `Settings -> Security & Privacy` (`flows/04`) |
| **Language & Keyboard, Factory Reset (`holdBtn` 800ms)** | Ada | Belum ada (**AOSP Gap**) | **In Settings** | `Settings -> System / About` (`flows/04`) |
| **Memory (`system`), Keep Memory Free (`saver`), Screen Time (`limits`), Clipboard (`clip`), Backup, Update, First Setup** | Sebagian | Ada | **In Settings** | `Settings -> System Tools` (`flows/04`) |
| **Android Apps Hub (DockDroid)** | Tidak ada | Ada (`set_android`) | **In Settings** (dipindah dari All Apps) | `Settings -> Android Apps` (`flows/05`) |
| **3D Benchmark, Hardware Diagnostics, Gyro Live, Speed Test** | Developer Options | Tidak ada | **In Settings** (dipindah dari All Apps) | `Settings -> Developer & Hardware` (`flows/05`) |
| **Maps, App Store, Chat/Social** | Sebagian | Via Android | **Via DockDroid** (Aurora Store / APK) | `Settings -> Android Apps` (`flows/05`) |
| **Mail** | Ada | Dibuang | **Dropped** (pakai Android app bila perlu) | Dihapus dari All Apps/Start/Search |
| **Windows (`.exe`)** | Tidak ada | Tidak ada | **Dropped** | Dihapus dari All Apps/Start/Search |
| **FM Radio** | Opsional | Tidak ada | **Dropped** | Dihapus dari cakupan Mini OS |

---

## 4. Direktori Spesifikasi Lengkap Per-App (22 App — Daily-Driver v1)

Seluruh 22 aplikasi memiliki kode (`app.js`) dan spesifikasi mendalam (`spec.md`) dalam struktur **1 folder = 1 app** di `../apps/<nama-app>/`.

### A. Komunikasi & Media (`5` App)
| Aplikasi | Spesifikasi | Diagram | Peningkatan Daily-Driver v1 |
|---|---|---:|---|
| Phone | [apps/phone/spec.md](../apps/phone/spec.md) | 3 | Dialer, Recents, Active Call, DTMF, Dual-SIM, Emergency & degraded state no-modem |
| Contacts | [apps/contacts/spec.md](../apps/contacts/spec.md) | 3 | A-Z index, Merge duplicates, Import/Export vCard, Speed dial, Favorites |
| Messages | [apps/messages/spec.md](../apps/messages/spec.md) | 3 | Thread SMS, Drafts, Delivery status, Block/Mute, Quick reply dari Notification |
| Camera | [apps/camera/spec.md](../apps/camera/spec.md) | 3 | Photo/Video modes, Grid, Timer, Flash, Exposure, Gallery quick-preview |
| Photos | [apps/photos/spec.md](../apps/photos/spec.md) | 3 | Grid/Comb view, Viewer zoom, EXIF sheet, Crop/Rotate, Trash, Share to Android |

### B. Berkas & Audio (`3` App)
| Aplikasi | Spesifikasi | Diagram | Peningkatan Daily-Driver v1 |
|---|---|---:|---|
| Files | [apps/files/spec.md](../apps/files/spec.md) | 3 | Blocks/List view, Multi-select, Search, Zip/Unzip, Open With, Trash, Large Files |
| Music | [apps/music/spec.md](../apps/music/spec.md) | 3 | Queue, Now Playing, Sleep timer, Equalizer preset, Background & lockscreen control |
| Recorder | [apps/recorder/spec.md](../apps/recorder/spec.md) | 2 | Waveform live, Pause/Resume, Markers/Bookmarks, Rename, Export/Trim |

### C. Produktivitas & Harian (`8` App)
| Aplikasi | Spesifikasi | Diagram | Peningkatan Daily-Driver v1 |
|---|---|---:|---|
| Clock | [apps/clock/spec.md](../apps/clock/spec.md) | 3 | Alarm (repeat/snooze), World Clock, Timer preset, Stopwatch laps |
| Calendar | [apps/calendar/spec.md](../apps/calendar/spec.md) | 2 | Month/Agenda view, Event repeat & reminder, Quick jump Today |
| Tasks | [apps/tasks/spec.md](../apps/tasks/spec.md) | 3 | Subtasks, Due date, Priority, Filter/Sort, Undo delete |
| Notes | [apps/notes/spec.md](../apps/notes/spec.md) | 3 | Checklist, Pin, Tags/Search, Auto-save, Export TXT/MD |
| Weather | [apps/weather/spec.md](../apps/weather/spec.md) | 2 | Hourly/Weekly forecast, Multi-city, Cache offline & degraded state |
| Water | [apps/water/spec.md](../apps/water/spec.md) | 2 | Daily goal, Quick-add presets, Streak, Reminder schedule |
| Calculator | [apps/calculator/spec.md](../apps/calculator/spec.md) | 3 | Basic/Scientific mode, History tape, Unit converter |
| Compass | [apps/compass/spec.md](../apps/compass/spec.md) | 2 | Bearing azimuth, Calibration sheet, Level bubble, Degraded state no-sensor |

### D. Sistem, DockDroid & Developer (`6` App)
| Aplikasi | Spesifikasi | Diagram | Peningkatan Daily-Driver v1 |
|---|---|---:|---|
| Settings | [apps/settings/spec.md](../apps/settings/spec.md) | 3 | `SETS` Search, Connectivity, Display/Sound/A11y, Security/Privacy/Location, Default Apps, Factory Reset (`holdBtn`) |
| Memory | [apps/memory/spec.md](../apps/memory/spec.md) | 3 | RAM & Storage breakdown, Keep Memory Free (`saver`), Cache cleanup |
| Android Apps | [apps/android-apps/spec.md](../apps/android-apps/spec.md) | 3 | DockDroid Hub, APK install/uninstall, App info, Pin to Start |
| Browser | [apps/browser/spec.md](../apps/browser/spec.md) | 2 | Launcher ke Browser Android (DockDroid), handoff URL dari Notes/Messages |
| Terminal | [apps/terminal/spec.md](../apps/terminal/spec.md) | 2 | Shell interaktif lokal, quick commands, font size, copy/paste buffer |
| Dev & Hardware | [apps/dev-hardware/spec.md](../apps/dev-hardware/spec.md) | 3 | 3D Benchmark, Hardware Diagnostics, Gyro Live, Speed Test |

---

## 5. Katalog Usulan Komponen UI Unik (Selaras KADAR)

Ringkasan pola komponen unik yang muncul di 22 spesifikasi untuk ditinjau tim desain sebelum ditambahkan ke `panduan.src.html`:

| Komponen Usulan | Dipakai Di | Fungsi Singkat (KADAR-aligned) |
|---|---|---|
| **Compact Waveform Strip** | `recorder`, `music`, `messages` | Strip amplitudo monokrom 1-warna untuk scrub audio tanpa grafik berat |
| **Live Calibration Gauge** | `compass`, `dev-hardware` | Indikator sudut & bubble level berbasis garis tipis + angka besar |
| **Hold-to-Confirm Destructive Bar** | `settings` (Factory Reset), `files` | Pengganti modal konfirmasi ganda dengan progres tahan `800 ms` (`holdBtn`) |
| **Inline Storage/RAM Meter Bar** | `memory`, `files`, `settings` | Bar proporsional tipis dengan label nilai & satuan sejajar |
| **Unified Degraded State Banner** | `phone`, `messages`, `camera`, `weather`, `compass` | Satu pola `stateView` tenang saat hardware/sensor tidak tersedia |
| **Quick Preset Chip Row** | `water`, `clock`, `calculator`, `terminal` | Deretan tombol aksi cepat satu baris dengan status aktif tegas |

---

## 6. UX Sign-off Checklist (Open Decisions)

| # | Area | Keputusan UX Terbuka | Pemilik | Status |
|---|---|---|---|---|
| 1 | `Browser` | Ketuk tautan URL di `Notes`/`Messages`: langsung menyalakan DockDroid otomatis atau tanya konfirmasi (`sheet`) dulu? | UX Dev | Open |
| 2 | `Android Apps Hub` | Ukuran default tile saat `Pin to Start`: `2x1` atau `1x1`? | UX Dev | Open |
| 3 | `3D Benchmark` | Durasi uji tetap (`30s` vs `60s`) dan ambang peringatan suhu (°C) untuk thermal abort? | UX Dev | Open |
| 4 | `System Update` | Apakah pemasangan paket OTA/lokal dari microSD mewajibkan verifikasi PIN? | UX Dev | Open |
| 5 | `Factory Reset` | Apakah setelah `holdBtn` 800 ms perlu meminta PIN dulu sebelum menghapus data? | UX Dev | Open |
| 6 | `Screen Time` | Apakah override `+15m` memakai PIN Lock Screen atau PIN terpisah? | UX Dev | Open |
| 7 | `Default Apps` | Konfirmasi sinkronisasi dua arah antara `Files -> Open With ("Always use this")` dan `Settings -> Default Apps`. | UX Dev | Open |
| 8 | `Photos` | Apakah lembar `EXIF` menyertakan baris aksi cepat `Delete` / `Share to Android`? | UX Dev | Open |
| 9 | `Accessibility` | Finalisasi skema warna **High contrast** (karena masih tercantum di bagian "Belum diputuskan" `07-design-system-kadar.md`). | UX Dev | Open |
| 10 | `Degraded States` | Konfirmasi konsistensi satu pola `stateView` untuk semua app tanpa hardware (tanpa strip warna mencolok). | UX Dev | Open |
