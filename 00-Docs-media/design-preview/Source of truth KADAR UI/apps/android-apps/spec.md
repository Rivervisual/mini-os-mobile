# Android Apps (DockDroid) — Daily-Driver Feature & UX Flow Spec (KADAR UI)

Spesifikasi lengkap **Settings -> Android Apps Hub (DockDroid)** untuk Mini OS Daily-Driver v1 berbasis bahasa desain KADAR. Narasi berbahasa Indonesia, label UI berbahasa Inggris.

---

## 1. Tujuan & Filosofi KADAR

**Android Apps** ditempatkan di dalam **Settings -> Android Apps** (bukan membanjiri All Apps) agar antarmuka utama Mini OS tetap bersih, sementara seluruh siklus hidup container **DockDroid** dan aplikasi APK tetap mudah dikendalikan.

- **Komponen KADAR utama:** saklar hidup/mati container `DockDroid` dengan catatan biaya RAM jujur, `track` pemakaian RAM container, **splash 15 kotak KADAR** saat membuka aplikasi Android, surface fullscreen Wayland dengan pita padat `base` di atas (status bar) dan bawah (gestur pill), serta lembar aksi tekan lama (`sheet`) dan **`holdBtn` 800 ms** untuk Uninstall.
- **Upgrade dari MVP ke Daily-Driver:** menambahkan **Search & Sort** daftar APK, status **Freeze / Thaw**, halaman **App Info** lengkap (Storage, Cache Clear, RAM, Permissions, status **AOT speed compile**), jembatan keyboard **Mini OS Rust IME**, serta alur **APK Sideload** mulus dari `Files`.

---

## 2. Daftar Fitur Lengkap (Daily-Driver v1)

| Fitur | Status | Komponen & Gestur KADAR | Kebutuhan OS / HAL |
|---|---|---|---|
| **DockDroid Container Toggle** | Core KADAR | `toggle` (`Running` / `Stopped`) + catatan `Uses X MB while it runs` | `dockdroid` CLI / `/run/dockdroid/ctl` |
| **Container RAM Track** | Core KADAR | `track` pemakaian RAM DockDroid terhadap total 2 GB | `/run/dockdroid/` + PSS proses Android |
| **Freeze / Thaw Status** | Upgrade Daily-Driver | Badge status (`Active` / `Frozen`) pada daftar & App Info | `cgroup.freeze` via `dockdroid` |
| **Installed APK List + Search/Sort** | Upgrade Daily-Driver | Daftar `track`/baris ringkas + filter cari & urut (`Name`/`RAM`/`Recent`) | Daftar paket terpasang dari `dockdroid` |
| **Empty State (No APKs)** | Core KADAR | `stateView` ikon 192 px + CTA `Browse APK in Files` / `Open Aurora Store` | Deteksi jumlah paket = 0 |
| **15-Square KADAR Splash** | Core KADAR | Animasi gelombang 3×5 kotak (`Starting DockDroid`) sebelum surface tampil | Event readiness Wayland surface |
| **Fullscreen Android Surface + Bands** | Core KADAR | Surface penuh dengan pita padat `base` di status bar & pill gestur | `compositor` Wayland bridge |
| **Mini OS Rust Keyboard IME Bridge** | Upgrade Daily-Driver | `kbd()` muncul dari bawah di atas app Android saat kolom teks fokus | Protokol IME bridge `compositor` <-> `dockdroid` |
| **Long-Press Action Sheet** | Core KADAR | `sheet`: `Open`, `Pin/Unpin Start`, `App Info`, `Force Stop`, `Uninstall` | Handler intent & pin Start grid |
| **App Info Sub-page** | Upgrade Daily-Driver | Storage, `Clear cache`, RAM, Permissions, status `AOT speed compile`, `Force Stop`, `holdBtn` Uninstall | `pm` / `dumpsys` via `dockdroid` |
| **APK Sideload from Files** | Upgrade Daily-Driver | Ketuk `.apk` di `Files` -> sheet konfirmasi -> install -> status inline & `Open` | `dockdroid install <path>` |

---

## 3. Peta Halaman, Sub-Halaman, Sheet & Dek

| Halaman / Sub-halaman | Chevron `<` | Isi Utama | Aksi Dek (Bawah) | Sheet / Modal |
|---|---|---|---|---|
| **Settings -> Android Apps** | Ya | Toggle `DockDroid`, `track` RAM, status Freeze/Thaw, Search/Sort, daftar APK | `Browse APK in Files` (saat kosong) / `Freeze idle` (saat penuh) | Action Sheet (tekan lama baris APK) |
| **15-Square Splash** | Tidak | Animasi 15 kotak + `Starting DockDroid` | — | Otomatis menutup saat surface siap atau error |
| **Fullscreen Android Surface** | Tidak | Pita status bar atas + konten APK + pita pill bawah | — (gestur pill & tepi tetap milik Mini OS) | `kbd()` IME bridge saat mengetik |
| **App Info Sub-page** | Ya | Ikon, nama, versi, package, Storage, `Clear cache`, RAM, Permissions, AOT status | `Open` / `Force Stop` | Sheet Uninstall (`holdBtn` 800 ms) |

---

## 4. Flow Antar-Halaman & Menu

### 4.1 Siklus Hidup Container & Peluncuran APK

```mermaid
flowchart TD
    A0["Entry: Settings -> Android Apps"] --> A1["Toggle DockDroid (Running / Stopped)"]
    A1 --> A2["RAM Track + Freeze/Thaw Status"]
    A1 --> A3{"Container Running?"}
    A3 -- "No" --> A4["Helper Note: Android apps closed until turned on"]
    A3 -- "Yes" --> A5{"Installed APKs > 0?"}
    A5 -- "No" --> A6["stateView: No Android apps installed"]
    A6 --> A6A["Deck: Browse APK in Files / Aurora Store"]
    A5 -- "Yes" --> A7["Search / Sort APK List"]
    A7 --> A8["Tap App -> 15-Square KADAR Splash"]
    A8 --> A9{"Surface Ready?"}
    A9 -- "Yes" --> A10["Fullscreen Android Surface + Solid Bands"]
    A10 --> A11["Tap Text Input -> Mini OS Rust Keyboard IME"]
    A10 --> A12["Edge Swipe / Home Pill -> Return to Mini OS"]
    A9 -- "Timeout / Crash" --> A13["stateView error + Retry / View Log"]
```

### 4.2 Action Sheet, App Info & Hold-to-Uninstall

```mermaid
flowchart TD
    L0["Long Press APK Row"] --> L1["Action Sheet"]
    L1 --> L2["Open -> 15-Square Splash"]
    L1 --> L3["Pin / Unpin Start -> Inline row status Updated"]
    L1 --> L4["Force Stop -> Refresh Status + inline badge Stopped"]
    L1 --> L5["App Info Sub-page"]
    L5 --> L5A["View Storage / RAM / Permissions / AOT Status"]
    L5 --> L5B["Tap Clear Cache -> Inline row status Freed MB"]
    L5 --> L5C["Tap Force Stop"]
    L5 --> L5D["Tap Uninstall -> Confirm Sheet"]
    L1 --> L6["Uninstall -> Confirm Sheet"]
    L5D & L6 --> U1["holdBtn (800ms) Red Fill"]
    U1 -- "Released Early" --> U2["Cancel Uninstall"]
    U1 -- "Completed 800ms" --> U3["Uninstall APK + inline header status Removed"]
```

### 4.3 Sideload APK dari Files

```mermaid
flowchart TD
    F0["Files App -> Tap .apk File"] --> F1{"DockDroid Running?"}
    F1 -- "No" --> F2["Sheet: Start DockDroid to install?"]
    F2 -- "Cancel" --> F9["Back to Files"]
    F2 -- "Start" --> F3["15-Square Splash: Starting DockDroid"]
    F1 -- "Yes" --> F4["Install Sheet: App Name + Size + Install"]
    F3 --> F4
    F4 --> F5{"Install Success?"}
    F5 -- "Yes" --> F6["Inline header status: Installed + Open Action"]
    F5 -- "No" --> F7["Inline error banner / stateView: Incompatible or corrupted APK"]
```

---

## 5. Matriks Keadaan Layar (State Matrix)

| Keadaan | Tampilan `stateView` / UI (Bahasa Inggris) | Aksi di Dek |
|---|---|---|
| **Normal** | Toggle `Running`, `track` RAM, daftar APK aktif/frozen | `Search` / `Sort` |
| **Empty** | `No Android apps installed` — `Install an APK from Files to get started` | `Browse APK in Files` |
| **Loading** | Splash 15 kotak (`Starting DockDroid`) atau petak berkedip saat membaca daftar | `Cancel` |
| **Error** | `Could not start DockDroid` atau `App crashed` (tanpa kode rumit) | `Retry` / `View Log` |
| **Degraded (Stopped)** | `DockDroid is off` — `Android apps are closed until you turn it on` | Toggle `On` |
| **Offline** | Aplikasi terpasang tetap berjalan lokal; unduhan Aurora Store menampilkan offline | — |

---

## 6. Keterkaitan Lintas-App (Cross-App Flows)

- **Entry Points:** `Settings -> Android Apps`, `Browser` (saat belum ada browser atau container mati), `Files` (saat mengetuk `.apk`), `Memory` (tautan `App Info`).
- **Outgoing Links:** `Pin to Start` menambah **Live Tile** (`1×1`/`2×1`) ke layar Start, `Browse APK in Files` membuka `Files`, `Open` menampilkan surface fullscreen Wayland.

---

## 7. Model Data & Kebutuhan Backend Rust

- **Layout Runtime (1 Pintu):** `/run/dockdroid/` (`ctl`, `notif.sock`, `guest.pid`) dan `/var/lib/dockdroid/` (`dockdroid`, `images/{system.img, vendor.img}`, `data/`).
- **Aturan 64-bit-only:** aplikasi berjalan dengan `init.zygote64_only.rc` (`abilist=arm64-v8a`), tanpa menghapus `/system/lib` 32-bit yang masih dipakai daemon ROM bawaan.
- **2 GB RAM & 60 FPS GPU:** gunakan mode **Freeze** untuk app Android latar belakang agar RAM bebas cepat tanpa cold-boot ulang. Surface app selalu di bawah kontrol pita gestur compositor.
