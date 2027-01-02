# Source of Truth — KADAR UI (Mini OS)

Satu sumber kebenaran (*Single Source of Truth*) untuk bahasa desain **KADAR UI**, komponen, seluruh layar prototype, panduan developer, dan Live OS Simulator.

## File Utama di Root

| File | Fungsi | Catatan |
|---|---|---|
| `kadar.html` | Galeri interaktif seluruh 52 layar KADAR + katalog komponen | **Hasil build** (`tools/build.py`), dipakai langsung oleh `04-mini-os/tools/uji_kadar.py` |
| `kadar.src.html` | Sumber rakitan tunggal KADAR | **Hasil build** (`tools/build.py`), dipakai oleh `04-mini-os/tools/galeri_kadar.py` |
| `panduan.html` | Panduan Developer lengkap (token, kontras, notasi jarak, 40 animasi gerak, komponen) | **Hasil build** (`tools/build.py`) |
| `panduan.src.html` | Template sumber Panduan Developer | Edit di sini, lalu jalankan `tools/build.py` |
| `simulator.html` | **Live OS Simulator 1 HP (360×640)** | Memakai engine `Phone` **ASLI** KADAR langsung dari `core/`, `shell/`, dan `apps/` |

## Struktur Folder (1 Folder = 1 App)

```text
Source of truth KADAR UI/
├── core/                  # Engine & Design System inti KADAR
│   ├── tokens.css         # Token warna, tema gelap/terang, 5 aksen, radius, spasi
│   ├── kadar.css          # Gaya 360x640, komponen, animasi, grid guides
│   ├── icons.js           # Ikon resmi dari 04-mini-os/crates/mini-ui-kit/src/icon_art.rs
│   ├── data.js            # Helper & data contoh
│   ├── components.js      # Primitif komponen KADAR (btn, holdBtn, toggle, track, level, dll.)
│   ├── phone.js           # Engine Phone ASLI (Turnstile WP7, grip, fling, tween, kbd, HUD)
│   ├── specimens.js       # Indeks galeri (CAP), switcher tema, spesimen katalog
│   └── extensions.js      # Registry hook bersih untuk ekstensi simulator
│
├── shell/                 # Permukaan OS Shell (9 modul)
│   ├── start/             # Start screen, Live Tiles, tile stacks, Edit Start
│   ├── lock/              # Boot, Lock screen, PIN pad, Change PIN, First Setup
│   ├── quick-panel/       # Quick Panel & Notifications
│   ├── task-view/         # Task View, RAM bar, Android splash
│   ├── all-apps/          # All Apps & long-press context menu
│   ├── search/            # Search Everything
│   ├── system-moments/    # Volume HUD, Alarm, Timeup, Power, Incoming Call (+ Emergency/USB/ScreenRec)
│   ├── system-tools/      # Screen Time, RAM Saver, Clipboard, Screenshot Crop, Backup, Update
│   └── dialogs/           # Dialog, Sheet, Permissions, Toast, Form, Picker, States, Share, Open With
│
├── apps/                  # 22 Aplikasi — 1 Folder = 1 App (app.js + spec.md)
│   ├── calculator/        # Bawaan KADAR
│   ├── calendar/          # Bawaan KADAR
│   ├── camera/            # Bawaan KADAR (+ qr.js untuk mode QR)
│   ├── clock/             # Bawaan KADAR (Timer, Stopwatch, Alarms)
│   ├── compass/           # Bawaan KADAR
│   ├── contacts/          # Bawaan KADAR
│   ├── files/             # Bawaan KADAR (Blocks/List, Trash, Large files, Viewer)
│   ├── memory/            # Bawaan KADAR (RAM 2 GB cell map)
│   ├── messages/          # Bawaan KADAR
│   ├── music/             # Bawaan KADAR
│   ├── notes/             # Bawaan KADAR
│   ├── phone/             # Bawaan KADAR (T9 Dialer, Contacts, Call log, Active call)
│   ├── photos/            # Bawaan KADAR (Comb, Grid, Viewer)
│   ├── recorder/          # Bawaan KADAR
│   ├── settings/          # Bawaan KADAR (+ aosp.js untuk Privacy/A11y/Lang/Defaults/Storage/Hotspot/SIM/Reset)
│   ├── tasks/             # Bawaan KADAR
│   ├── water/             # Bawaan KADAR
│   ├── weather/           # Bawaan KADAR
│   ├── android-apps/      # Ekstensi Mini OS (DockDroid Hub)
│   ├── browser/           # Ekstensi Mini OS (Browser Launcher)
│   ├── terminal/          # Ekstensi Mini OS (Native Shell)
│   └── dev-hardware/      # Ekstensi Mini OS (Diagnostics, Gyro, Speed Test, 3D Benchmark, Degraded states)
│
├── docs/                  # Indeks Alur UX & 6 dokumen flows (00..05)
└── tools/                 # build.py & verify.py
```

## Cara Edit, Build & Verifikasi

1. Edit kode app di `apps/<nama-app>/app.js` (atau `shell/<modul>/shell.js`, `core/*.css`, `panduan.src.html`).
2. Refresh `simulator.html` di browser untuk langsung melihat perubahan (tanpa build step).
3. Rakit ulang `kadar.src.html`, `kadar.html`, `panduan.html`, dan `core/icons.js`:
   ```powershell
   python "00-Docs-media\design-preview\Source of truth KADAR UI\tools\build.py"
   ```
4. Jalankan verifikasi headless penuh (grid 360×640, interaksi 52 layar, panduan dev, dan simulator):
   ```powershell
   python "00-Docs-media\design-preview\Source of truth KADAR UI\tools\verify.py"
   ```
   *(Wrapper `00-Docs-media\design-preview\build-kadar.py` dan `cek-kadar.py` juga otomatis memanggil skrip di atas.)*
