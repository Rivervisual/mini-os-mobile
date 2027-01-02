# 05. DockDroid, Developer Tools & Degraded States

Spesifikasi alur UX untuk integrasi container **Android Apps (DockDroid)** di dalam Settings, dua aplikasi mandiri (**Browser** dan **Terminal**), hub **Developer & Hardware** (`3D Benchmark`, `Hardware Diagnostics`, `Gyro Live`, `Speed Test`), serta pola **Degraded / Hardware-Gap States** terpadu berbasis `stateView` KADAR.

- Acuan visual & komponen: `kadar.src.html` (`set_android()`, `splash()` / `opening()`, `droid()`, `stateView()`, `holdBtn()`, `ask()`, `kbd()`)
- Prinsip bahasa: narasi Indonesia, label UI berbahasa Inggris.
- Semua diagram menggunakan `flowchart TD` vertikal tanpa tag HTML.

---

## 1. Settings -> Android Apps Hub (DockDroid)

`Android Apps` dipindahkan dari All Apps ke dalam **Settings -> Android Apps** agar daftar aplikasi utama tetap bersih dan fokus. Halaman ini mengontrol siklus hidup container DockDroid, batas/pemakaian RAM, daftar APK terpasang, peluncuran dengan **splash 15 kotak KADAR**, dan aksi tekan lama.

```mermaid
flowchart TD
    A0["Entry: Settings -> Android Apps"] --> A1["Toggle: DockDroid (Running / Stopped + RAM usage note)"]
    A1 --> A2["RAM Track Bar (DockDroid MB / Total RAM)"]
    A1 --> A3{"Container Running?"}
    A3 -- "No" --> A4["Helper Note: Android apps are closed until you turn it on"]
    A3 -- "Yes" --> A5{"Installed APKs Found?"}

    A5 -- "No" --> A6["stateView: No Android apps installed"]
    A6 --> A6A["Deck CTA: Browse APK in Files"]

    A5 -- "Yes" --> A7["Installed APK List (Icon, Name, RAM / Package)"]
    A7 --> A8["Tap App"]
    A8 --> A9["15-Square KADAR Splash (Starting DockDroid)"]
    A9 --> A10{"Launch Success?"}
    A10 -- "Yes" --> A11["Fullscreen Android Surface (Solid Status & Pill Bands)"]
    A11 --> A12["Edge Swipe / Home Pill -> Return to Mini OS"]
    A10 -- "Timeout / Crash" --> A13["stateView / degradedBanner + Retry / View Log"]

    A7 --> A14["Long Press App / Action Button -> Action Sheet"]
    A14 --> A15["Pin to Start (Add Live Tile + status inline)"]
    A14 --> A16["App Info Sub-page (Version, Storage, Permissions)"]
    A14 --> A17["Force Stop (Stop Process + Refresh Status)"]
    A14 --> A18["Uninstall -> Sheet with holdBtn (800ms)"]
    A18 -- "Hold Complete" --> A19["Remove APK + status inline di header"]
    A18 -- "Released Early" --> A14
```

| Elemen | Pola KADAR | Detail Perilaku |
|---|---|---|
| Toggle `DockDroid` | `toggle` (`opt.dd`) | Menampilkan biaya RAM jujur saat berjalan (mis. `Uses 618 MB while it runs`) |
| `RAM track` | `track` | Menunjukkan porsi RAM yang sedang dipakai container |
| Empty APK state | `stateView` | Ikon 192px + judul + 1 baris panduan + aksi dek `Browse APK in Files` |
| Splash launch | `splash()` 15 kotak | Animasi gelombang 3×5 kotak dengan label `Starting DockDroid` sebelum surface muncul |
| Surface Android | `droid()` | Pita padat `base` di status bar (atas) dan zona gestur pill (bawah) |
| Menu aksi | `sheet` (`ask()`) | `Pin to Start`, `App Info`, `Force Stop`, dan `Uninstall` (`sheet` konfirmasi + `holdBtn` 800 ms + status inline) |

---

## 2. Browser (Standalone Android Launcher)

`Browser` tetap hadir di All Apps dan dapat di-pin ke Start sebagai peluncur menuju browser Android di dalam DockDroid (mis. `Brave` atau `Firefox`), dengan tiga keadaan jelas: siap, container mati, atau belum ada browser terpasang.

```mermaid
flowchart TD
    B0["Entry: All Apps / Start Tile / URL Tap"] --> B1{"Browser & DockDroid Status?"}

    B1 -- "Ready (Brave / Firefox installed & running)" --> B2["15-Square KADAR Splash"]
    B2 --> B3["Fullscreen Android Browser Surface (Solid Bands)"]
    B3 --> B4["Edge Back / Home Pill -> Return to Mini OS"]

    B1 -- "Container Stopped (Browser Installed)" --> B5["Sheet: Start DockDroid?"]
    B5 -- "Start" --> B6["15-Square Splash: Starting DockDroid"]
    B6 --> B3
    B5 -- "Cancel" --> B9["Return to Previous Screen"]

    B1 -- "No Browser Installed" --> B7["stateView: No browser installed"]
    B7 --> B8A["Deck Action 1: Open Settings -> Android Apps"]
    B7 --> B8B["Deck Action 2: Install APK in Files"]
    B8A & B8B --> B9
```

| Kondisi | Tampilan | Aksi Utama |
|---|---|---|
| **Ready** | Splash 15 kotak -> surface penuh | Navigasi normal di dalam browser Android |
| **Container Stopped** | `sheet` konfirmasi `Start DockDroid?` | `Start` menyalakan container lalu membuka browser; `Cancel` kembali |
| **No Browser** | `stateView` jujur tanpa layar kosong | Buka `Settings -> Android Apps` atau `Install APK in Files` |

---

## 3. Terminal (Standalone)

Aplikasi mandiri untuk akses shell langsung di perangkat dengan scrollback monospace, perintah cepat dari dek, dan keyboard KADAR (`kbd()`).

```mermaid
flowchart TD
    T0["Entry: All Apps / Start Tile / Search"] --> T1["Terminal Output (Monospace Scrollback + Prompt)"]
    T1 --> T2{"Shell Process Alive?"}

    T2 -- "No / Exited" --> T3["stateView: Shell session ended"]
    T3 --> T4["Deck CTA: Restart shell"]
    T4 --> T1

    T2 -- "Yes" --> T5["Deck Bar"]
    T5 --> T6["Input Trigger -> Open KADAR kbd()"]
    T6 --> T7["Send Command -> Stream stdout/stderr Live"]
    T5 --> T8["Quick Commands Sheet (Tab / Ctrl-C / Up / Down / Snippets)"]
    T5 --> T9["Action Buttons: Run / Stop / Clear / Copy"]
    T9 --> T10["Copy -> Save to Clipboard + status inline: Copied"]
    T1 --> T11["Long Press Output -> Copy Selection Sheet"]
    T1 --> T12["Exit: Edge Swipe / Home Pill (Keep Session in Task View)"]
```

| Fitur | Komponen KADAR | Detail |
|---|---|---|
| Area output | Scrollback monospace | Menampilkan stdout/stderr hidup dan prompt aktif |
| Input | `kbd()` KADAR | Muncul dari bawah saat mengetuk area input / dek; geser spasi untuk kursor |
| Quick commands | `sheet` dari dek | `Tab`, `Ctrl-C`, `Up`, `Down`, dan perintah umum cepat |
| Aksi dek | Tombol `Run`, `Stop`, `Clear`, `Copy` | `Copy` mengirim ke riwayat Clipboard (`clip`) dengan status inline konfirmasi di header/baris |
| Shell berakhir | `stateView` | Menampilkan alasan singkat + tombol dek `Restart shell` |

---

## 4. Settings -> Developer & Hardware

Hub baru di dalam **Settings** untuk alat pengujian GPU, diagnostik perangkat keras, sensor langsung, dan jaringan. `3D Benchmark` dipindahkan ke sini dari All Apps.

```mermaid
flowchart TD
    DV0["Entry: Settings -> Developer & Hardware"] --> DV1["Developer & Hardware Hub"]

    DV1 --> BM["3D Benchmark"]
    BM --> BM1["Idle: GPU & Display Specs + Target FPS"]
    BM1 --> BM2["Deck: Start benchmark"]
    BM2 --> BM3["Running: Live FPS + Frametime Comb + Progress Track + Thermal"]
    BM3 --> BM4{"Thermal Warning / Cancel / Done?"}
    BM4 -- "Cancel" --> BM1
    BM4 -- "Thermal Warning" --> BM5["Warning Banner: Device warm (Continue / Abort)"]
    BM5 -- "Abort" --> BM1
    BM5 -- "Continue" --> BM3
    BM4 -- "Done" --> BM6["Result Summary (Avg FPS, 1% Low, P95, Score)"]
    BM6 --> BM7["Deck: Run again"]
    BM7 --> BM3

    DV1 --> HD["Hardware Diagnostics"]
    HD --> HD1["Component Rows (Display, Touch, GPU, Audio, Wi-Fi, BT, Sensors, Modem)"]
    HD1 --> HD2["Status Badge: Ready / Degraded / Absent (word + icon)"]
    HD1 --> HD3["Deck: Test all -> Re-probe & Update Status"]

    DV1 --> GY["Gyro Live"]
    GY --> GY1["3 Horizontal Tracks: X / Y / Z Axis Live Values"]
    GY1 --> GY2["Deck: Zero / Reset Offset"]

    DV1 --> SP["Speed Test"]
    SP --> SP1["Idle -> Deck: Start test"]
    SP1 --> SP2["Live Tracks: Ping / Jitter / Download / Upload"]
    SP2 --> SP3["Result Summary + Retry"]
```

| Alat | Keadaan Awal | Keadaan Aktif / Hasil | Aturan KADAR |
|---|---|---|---|
| **3D Benchmark** | Idle (spesifikasi GPU & resolusi) | Live FPS + sisir frametime (`comb`) + `track` progres + suhu | Render lewat jalur GPU (`DrawList` / `compositor/scene.c`), bukan CPU |
| **Hardware Diagnostics** | Daftar komponen & status | `Ready` / `Degraded` / `Absent` + tombol `Test all` | Warna tidak boleh jadi satu-satunya tanda; wajib pakai kata |
| **Gyro Live** | 3 `track` sumbu X/Y/Z | Bacaan real-time + `Zero / Reset` | Jika sensor tidak ada -> tampil `stateView` jujur |
| **Speed Test** | Idle (`Start test`) | `Ping`, `Jitter`, `Download`, `Upload` | Jika offline -> `stateView: Connect to a network` |

---

## 5. Unified Degraded / Hardware-Gap States

Aturan keras KADAR: **data jujur, tanpa angka contoh saat hardware/layanan belum tersedia**. Semua aplikasi yang bergantung pada hardware atau jaringan memakai satu pola **`stateView`** yang seragam: ikon besar (`192 px` perangkat), judul jelas, satu kalimat apa yang terjadi atau bisa dilakukan, dan aksi utama di dek.

```mermaid
flowchart TD
    G0["App Opened with Missing Hardware / Permission / Offline"] --> G1["Unified KADAR stateView Pattern"]
    G1 --> G2["Phone / Messages: No modem"]
    G1 --> G3["Camera: No sensor or Permission denied"]
    G1 --> G4["Recorder: No microphone"]
    G1 --> G5["Compass: No magnetometer"]
    G1 --> G6["Weather: Offline (cached data + stale timestamp)"]
    G1 --> G7["Music: No audio engine or No tracks"]

    G2 --> G2A["Allow Local History / Drafts + Notice: No modem detected"]
    G3 --> G3A["Permission: Open Settings / Allow CTA; No Sensor: Unavailable card"]
    G4 --> G4A["Allow Playing Saved List + Notice: Microphone unavailable"]
    G5 --> G5A["Static Dial '-- deg' + Notice: Compass sensor not detected"]
    G6 --> G6A["Show Last Cache 'from X hours ago' or Offline Retry"]
    G7 --> G7A["No Tracks: Empty state + Open Files; No Audio: Muted badge"]
```

| Aplikasi | Kondisi Gap | Judul & Pesan Jujur | Aksi di Dek / Fallback |
|---|---|---|---|
| **Phone / Messages** | Tidak ada modem / SIM | `No modem detected` — histori lokal & draf tetap dapat dibuka | Nonaktifkan tombol panggil/kirim secara rapi |
| **Camera** | Izin ditolak / tidak ada sensor | `Camera access needed` atau `No camera detected` | `Allow camera` (lembar 3 opsi) atau `Open Settings` |
| **Recorder** | Tidak ada mikrofon | `Microphone unavailable` — rekaman lama tetap dapat dilihat | Tombol `Record` dimatikan dengan keterangan jujur |
| **Compass** | Tidak ada magnetometer | `Compass sensor not detected` — tampilan arah `--°` | Tanpa animasi palsu |
| **Weather** | Offline / tanpa API | `Offline` — tampilkan cache terakhir beserta umur (`from 3 hours ago`) | Tombol `Retry` di dek |
| **Music** | Tidak ada lagu / tidak ada audio | `No music found` atau `Audio output unavailable` | `Open Files` (jika kosong) atau badge `Muted` jujur |
