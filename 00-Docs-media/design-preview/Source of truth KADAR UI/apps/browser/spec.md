# Browser — Daily-Driver Feature & UX Flow Spec (KADAR UI)

Spesifikasi lengkap **Browser** (standalone launcher) untuk Mini OS Daily-Driver v1 berbasis bahasa desain KADAR. Narasi berbahasa Indonesia, label UI berbahasa Inggris.

---

## 1. Tujuan & Filosofi KADAR

Mini OS tidak membuat engine web browser native baru; **Browser** adalah peluncur mandiri di All Apps & Start yang membuka browser Android pilihan pengguna (mis. `Brave`, `Firefox`, atau `Vanadium`) di dalam container **DockDroid** secara mulus.

- **Komponen KADAR utama:** 3 keadaan jujur (**Ready**, **Container Stopped**, **No Browser**), **15-square KADAR splash** saat menyalakan DockDroid, surface fullscreen dengan pita padat `base` (status bar & gestur pill), serta `sheet` pemilihan **Default Browser** bila lebih dari satu browser Android terpasang.
- **Upgrade dari MVP ke Daily-Driver:** menambahkan **selektor Default Browser**, penanganan **URL intent** dari `Notes`/`Messages`/QR scanner, dan **Task View retention** agar tab pengguna tetap terjaga saat kembali ke Mini OS.

---

## 2. Daftar Fitur Lengkap (Daily-Driver v1)

| Fitur | Status | Komponen & Gestur KADAR | Kebutuhan OS / HAL |
|---|---|---|---|
| **Launcher Entry (All Apps / Start / URL)** | Core KADAR | Tile Start (`1×1`/`2×1`) & baris All Apps; mendukung intent `http://`/`https://` | Intent router `os-init` |
| **Ready State -> Splash -> Surface** | Core KADAR | 15-square KADAR splash -> Wayland surface fullscreen | `dockdroid` launch intent |
| **Container Stopped Sheet** | Core KADAR | `sheet`: `Start DockDroid?` (`Start` / `Cancel`) -> auto-launch | `dockdroid` start API |
| **No Browser Honest `stateView`** | Core KADAR | Ikon 192 px + `No browser installed` + 2 CTA di dek | Deteksi paket kategori `BROWSER` |
| **Default Browser Selector** | Upgrade Daily-Driver | `sheet` daftar browser terpasang (sinkron dengan `Settings -> Default Apps`) | Registry default app |
| **Return Gesture & Task View Retention** | Upgrade Daily-Driver | Geser tepi / pill Home kembali ke Mini OS; kartu Browser tetap di Task View | `compositor` Task View surface cache |

---

## 3. Peta Halaman, Sub-Halaman, Sheet & Dek

| Layar / Sheet | Chevron `<` | Isi Utama | Aksi Dek (Bawah) |
|---|---|---|---|
| **Browser Launcher (No Browser)** | Tidak | `stateView`: ikon 192 px, `No browser installed`, 1 baris panduan | `Open Android Apps` / `Install APK in Files` |
| **Start DockDroid Sheet** | — | Pertanyaan `Start DockDroid to open your browser?` | `Start` / `Cancel` |
| **Default Browser Sheet** | — | Daftar pilihan (`Brave`, `Firefox`, `Vanadium`) + `Always use this` | `Cancel` |
| **15-Square Splash** | Tidak | Animasi 15 kotak + `Starting DockDroid` | — |
| **Android Browser Surface** | Tidak | Pita status bar + browser fullscreen + pita pill | — (navigasi gestur Mini OS) |

---

## 4. Flow Antar-Halaman & Menu

### 4.1 Alur 3 Keadaan Utama Browser

```mermaid
flowchart TD
    B0["Entry: All Apps / Start Tile / URL Tap"] --> B1{"Browser & DockDroid Status?"}
    B1 -- "Ready (Running & Browser Installed)" --> B2["15-Square KADAR Splash"]
    B2 --> B3["Fullscreen Android Browser Surface"]
    B3 --> B4["Edge Swipe / Home Pill -> Return (Keep in Task View)"]

    B1 -- "Container Stopped (Browser Installed)" --> B5["Sheet: Start DockDroid?"]
    B5 -- "Start" --> B6["15-Square Splash: Starting DockDroid"]
    B6 --> B3
    B5 -- "Cancel" --> B9["Return to Previous Screen"]

    B1 -- "No Browser Installed" --> B7["stateView: No browser installed"]
    B7 --> B8A["Deck: Open Settings -> Android Apps"]
    B7 --> B8B["Deck: Install APK in Files"]
    B8A & B8B --> B9
```

### 4.2 Pemilihan Default Browser & URL Intent

```mermaid
flowchart TD
    U0["URL Tap (Notes / Messages / QR)"] --> U1{"How Many Browsers Installed?"}
    U1 -- "0" --> U2["stateView: No browser installed"]
    U1 -- "1" --> U3["Launch That Browser (With URL Intent)"]
    U1 -- "2+ (No Default Set)" --> U4["Sheet: Choose Default Browser"]
    U4 --> U5["Select Browser + Optional 'Always use this'"]
    U5 --> U6["Save to Default Apps Registry"]
    U6 --> U3
    U1 -- "2+ (Default Already Set)" --> U3
```

---

## 5. Matriks Keadaan Layar (State Matrix)

| Keadaan | Tampilan `stateView` / UI (Bahasa Inggris) | Aksi di Dek |
|---|---|---|
| **Normal (Ready)** | Langsung membuka browser via splash 15 kotak | — |
| **Empty (No Browser)** | `No browser installed` — `Install a browser APK to open web links` | `Open Android Apps` / `Install APK` |
| **Loading** | Splash 15 kotak (`Starting DockDroid`) | — |
| **Error (Launch Failed)** | `stateView` `Could not open browser` + opsi coba lagi | `Retry` / `Open Android Apps` |
| **Degraded (Container Stopped)** | `sheet`: `Start DockDroid?` (menjelaskan butuh container) | `Start` / `Cancel` |
| **Offline** | Browser tetap terbuka; halaman web menampilkan status offline browser | — |

---

## 6. Keterkaitan Lintas-App (Cross-App Flows)

- **Entry Points:** Start Tile (`1×1` ikon, `2×1` nama + browser aktif), All Apps, tap tautan URL di `Notes`/`Messages`/QR scanner.
- **Outgoing Links:** `Settings -> Android Apps`, `Files` (filter APK), `Settings -> Default Apps`.

---

## 7. Model Data & Kebutuhan Backend Rust

- **Registry:** `default_browser_pkg: Option<String>` disimpan di konfigurasi Mini OS yang sama dengan `Settings -> Default Apps`.
- **2 GB RAM & 60 FPS GPU:** Browser hanya menghidupkan `DockDroid` saat benar-benar dibutuhkan. Saat ditinggalkan ke Start, kartu tetap tersimpan di Task View agar tab tidak hilang (atau di-freeze bila `saver` aktif).
