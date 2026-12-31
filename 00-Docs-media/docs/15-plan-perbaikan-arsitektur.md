# 15 — Plan Perbaikan Arsitektur (Mini OS + DockDroid)

- **Dibuat:** 2026-12-29
- **Status:** Tahap A (#23–#26), A2 (#35–#40), dan A3 (#41–#44) selesai diuji lewat boot RAM (belum di-flash). PR #28, #31, #32, #34 sudah selesai & di-commit; sisa: #27, #29, #30, #33, dan Tahap E (butuh HP kedua)
- **Dasar:** pembacaan kode `04-mini-os` dan `02-dockdroid`, ditambah test di PC. Hasil ukur di HP dicatat per PR.
- **Lanjutan dari:** [14-pr-dev-porting.md](14-pr-dev-porting.md). Nomor PR diteruskan dari #23.

## Tujuan

1. Menutup celah keamanan dan memperbaiki fitur yang terlihat jadi tetapi tidak berfungsi.
2. Membuat OS hemat daya saat diam, tanpa mengurangi kelancaran.
3. Membuat jembatan hardware punya satu kontrak yang benar-benar dipakai.
4. Menyiapkan HP kedua tanpa menulis backend layar yang belum bisa diuji.

**Di luar rencana ini:** modem, stream kamera, mengganti ROM, dan mengubah tampilan Kadar.

## Urutan kerja

```mermaid
flowchart TD
    K["Keputusan pemilik (K1, K2)"] --> A["Tahap A: keamanan dan fitur putus<br/>PR 23-26"]
    A --> A2["Tahap A2: sentuhan dan kelancaran<br/>PR 35-40"]
    A2 --> A3["Tahap A3: RAM, freeze, push<br/>PR 41-44"]
    A3 --> B["Tahap B: ketahanan dan test<br/>PR 27-28"]
    B --> G1["Uji RAM di Redmi 3S"]
    G1 --> C["Tahap C: rapikan struktur<br/>PR 29-31"]
    C --> D["Tahap D: siap HP kedua<br/>PR 32-34"]
    D --> G2["Uji RAM di Redmi 3S"]
    G2 --> E["Tahap E: backend layar baru<br/>PR 1 dan 2, saat HP kedua ada"]
```

Satu PR = satu commit, supaya mudah dibatalkan satu per satu.

Centang berarti perbaikannya sudah dibuat dan jalan di HP. Kriteria yang belum terbukti ditulis di bagian "Belum terbukti".

## Keputusan pemilik

| No | Pertanyaan | Saran | Akibatnya |
|---|---|---|---|
| K1 | Kapan Android dibekukan? | Saat layar mati, bukan saat pindah app | Buka app tetap instan. Musik dan pesan Android berhenti selama layar mati |
| K2 | Clock CPU/GPU sehari-hari? | Balanced, naik otomatis saat disentuh dan saat app Android di depan | Lebih hemat dan dingin. Perlu dicek apakah animasi tetap mulus |

---

## Tahap A — Keamanan dan fitur yang putus

### PR #23 — Port debug hanya lewat USB
- [x] **Masalah:** [usb_debug.rs:355](../../04-mini-os/crates/os-init/src/usb_debug.rs#L355) mendengarkan di `0.0.0.0:2323` dan menyediakan `sh` sebagai root tanpa password. Tidak ditemukan aturan firewall yang menutupnya di repo.
- **Perbaikan:** ikat socket ke interface `usb0` dengan `SO_BINDTODEVICE`, dan coba ulang sampai `usb0` muncul.
- **Jangan** hanya mengganti alamat menjadi `172.16.42.1`. Linux tetap menerima paket ke alamat itu dari interface lain, termasuk dari container.
- **Lulus bila:**
  - `smoke_test_rndis.py` lewat USB tetap lulus.
  - Koneksi ke port 2323 gagal dari PC lain di Wi-Fi yang sama.
  - Koneksi dari dalam container gagal ke `192.168.250.1:2323` dan `172.16.42.1:2323`.
- **Risiko:** kalau salah, akses debug hilang, padahal tombol Power HP ini rusak. Wajib lulus uji RAM sebelum flash.
- **Hasil (2026-12-29):** jalur USB lulus `smoke_test_rndis.py` 10/10. Koneksi dari container ditolak di kedua alamat.
- **Belum terbukti:** uji dari PC lain di Wi-Fi. Koneksinya gagal, tetapi ping ke HP juga gagal, jadi hasilnya tidak bisa disimpulkan.

### PR #24 — Hemat daya saat diam `[butuh K1, K2]`
- [x] **Masalah:**
  - [main.rs:230](../../04-mini-os/crates/os-init/src/main.rs#L230) memasang `Turbo100` permanen. Selama itu aktif, boost otomatis yang sudah ada selalu dilewati.
  - [screen/mod.rs:54](../../04-mini-os/crates/os-init/src/screen/mod.rs#L54) memasang keep-warm, jadi Android tidak pernah dibekukan.
  - Layar mati hanya menurunkan backlight ke 0, dan loop UI tetap bangun tiap 40 ms.
- **Perbaikan:**
  1. Pakai Turbo selama boot, lalu pindah ke Balanced setelah DockDroid `READY` atau batas waktu habis.
  2. Saat layar mati: bekukan Android, matikan boost, dan perpanjang jeda loop.
  3. Saat layar menyala: cairkan Android sebelum frame pertama.
- **Tidak termasuk:** suspend penuh (`/sys/power/state`). Tombol Power HP ini rusak, jadi HP bisa sulit dibangunkan.
- **Lulus bila:**
  - Governor kembali ke mode seimbang setelah HP diam, dan `frozen=1` saat layar mati.
  - Arus baterai saat diam dan saat layar mati lebih rendah daripada sebelumnya (catat `current_now`, 10 menit per kondisi).
  - `0` baris `LAMBAT` di `/run/os-gpu.log`, dan pemilik menilai animasinya tetap mulus.
- **Hasil (2026-12-29), keputusan K1 dan K2 mengikuti saran:**
  - Saat diam, CPU memakai `schedutil` (960/768 MHz, sebelumnya terkunci 1401/1094) dan GPU `msm-adreno-tz` 375 MHz (sebelumnya terkunci 450).
  - Layar mati memberi `frozen=1`, layar menyala memberi `frozen=0`. Enam siklus berturut-turut lulus, termasuk beku 70 detik, dengan PID `system_server` tetap sama.
  - **Boost sentuh:** semula hanya menaikkan CPU, sekarang juga GPU (`min_pwrlevel` 4, lalu 0 saat disentuh, lalu 4 lagi). Dalam 18 putaran usapan otomatis, frame di atas 25 ms turun dari 2 menjadi 0, dan frame terburuk dari 33 ms menjadi 20 ms. Image pembandingnya versi `-Fast`, jadi sebagian perbaikan bisa berasal dari build release.
  - **Pemakaian oleh pemilik (image `-Fast`, sebelum boost GPU):** 17 frame lambat dari sekitar 3.500, kebanyakan saat Brave terbuka. Animasi dinilai aman.
- **Temuan GPU:** kernel 4.19 menerima governor `performance`, tetapi menolak (EINVAL) kembali ke governor lain. Karena itu clock GPU diatur lewat `min_pwrlevel`, dan governornya tidak disentuh.
- **Belum terbukti:** arus baterai (HP sedang diisi lewat USB), beku berjam-jam, dan frame lambat saat Brave terbuka dengan image release.

### PR #25 — Notifikasi Android sampai ke panel
- [x] **Masalah:** `os-init` membuat `notif.sock`, lalu [dockdroid-notify:15](../../02-dockdroid/crates/dockdroid-notify/src/lib.rs#L15) menghapus dan membuatnya ulang. Pesan yang masuk hanya dicetak ke log. Socket itu juga tidak dipasang ke container, dan pengirim di sisi Android belum ada. PR #13 perlu dibuka lagi.
- **Perbaikan:**
  1. `os-init` menjadi satu-satunya pemilik socket. DockDroid hanya membuatnya bila berjalan sendiri (selftest).
  2. Pasang socket ke container seperti `ime.sock` di [dockdroid-container:408](../../02-dockdroid/crates/dockdroid-container/src/lib.rs#L408).
  3. Buat pengirim `NotificationListenerService`. Coba tumpangkan di stub SystemUI dulu supaya tidak menambah proses; kelayakannya belum diperiksa.
- **Lulus bila:** notifikasi dari satu app Android muncul di panel Kadar, dan saklar `notif_android` mematikannya.
- **Hasil (2026-12-29):** pengirimnya `NotifBridge` di stub SystemUI, tanpa proses tambahan. Izinnya diberikan otomatis saat boot.
  - Saklar nyala: tiga notifikasi uji membuat UI menggambar, tanpa error pengiriman. Saklar mati: tidak ada reaksi. Diukur dari kesibukan GPU, bukan dari tangkapan layar.
  - Saklar "Android apps" bawaannya mati.
  - Pemilik melihat ketiga notifikasi uji di panel.
- **Belum terbukti:** notifikasi dari app sungguhan (yang diuji `cmd notification post`).

### PR #26 — `device.toml` benar-benar mengatur Android
- [x] **Masalah:** [main.rs:222-226](../../04-mini-os/crates/os-init/src/main.rs#L222) menulis batas RAM dan core ke grup `android_apk`, yang kosong. Android berjalan di grup `dockdroid/android`.
- **Perbaikan:**
  1. Teruskan `app_cores` sebagai `--cpus` ke DockDroid.
  2. Cek dulu apakah `cpuset.cpus` ada di kernel 4.19. `pin_cores()` sekarang tetap melaporkan sukses kalau berkasnya tidak ada; ubah menjadi peringatan yang jelas.
  3. Ganti `android_ram_mb` dengan `android_ram_cap_mb`, dan `0` berarti otomatis. Isi `0` untuk Redmi 3S.
  4. Hapus grup `android_apk`. Sesuaikan template, `validate-device.ps1`, dan test di `device.rs`.
- **Jangan** menerapkan nilai lama 550/750 MB. README DockDroid mencatat Android memakai 667 MB dalam mode paling hemat, jadi batas itu bisa mematikan app.
- **Lulus bila:** `apk-status` menampilkan core sesuai `device.toml`, dan waktu buka Brave tidak lebih lambat.
- **Hasil (2026-12-29):** kunci baru `android_ram_cap_mb` dipakai di `os-hal`, template, dan `validate-device.ps1`. Grup `android_apk` dihapus. DockDroid kini melapor bila batas gagal dipasang.
- **Temuan:** di HP ini controller `memory` dan `cpuset` dipakai mount cgroup v1 milik Android, sehingga cgroup v2 tidak punya controller. `app_cores` dan batas RAM **tidak bisa ditegakkan** di Redmi 3S, jadi profilnya diisi kosong dan `0`. Kriteria "core sesuai `device.toml`" baru bisa diuji di HP yang controller-nya tersedia.
- **Waktu buka Brave:** 3,76 detik (pembukaan pertama sesudah boot, sekali ukur, image `-Fast`). Belum ada angka pembanding sebelum perubahan.

---

## Tahap A2 — Sentuhan dan kelancaran app Android `[selesai, ada catatan terbuka]`

Asalnya dari keluhan pemilik di Brave (2026-12-29): sentuhan terasa mati di beberapa titik, lalu gambar tersendat. Bukti di bawah diambil dari HP, kecuali disebut lain.

### PR #35 — UI diam saat app Android di depan
- [x] **Masalah:** UI Mini OS digambar ulang sekitar 60 kali per detik walaupun Brave diam. Tiap gambar memakai GPU sekitar 6,6 ms, dan sebagian frame gabungan jadi 25–33 ms.
- **Penyebab:** `kadar_bergerak()` membaca animasi dari layar terakhir yang disusun (`self.kadar`). Sesudah Brave tampil, isinya masih layar "Membuka". Simulasi PC: 120/120 frame digambar ulang, dan 0/120 setelah sisa itu dibuang.
- **Perbaikan dasar:** animasi dimiliki oleh layar yang sedang tampil. `render()` menandai susunan yang benar-benar digambar pada frame itu; susunan yang tidak tampil tidak boleh meminta frame. Jangan hanya mengosongkan `self.kadar` di satu tempat.
- **Lulus bila:** test menjaga 0 gambar ulang saat app diam untuk semua layar yang punya animasi. Di HP, UI hanya digambar saat isinya berubah.
- **Hasil (2026-12-29):** Brave diam 10 detik memberi 0 gambar ulang (sebelumnya sekitar 60 per detik). Test `shell_is_idle_behind_a_still_android_app` menjaganya untuk kasus app Android di depan. Saat pemilik menggulir Brave, `os-gpu.log` berisi 0 baris `LAMBAT` (image `-Fast`).

### PR #36 — Data sentuh lengkap dari panel
- [x] **Masalah:** sebagian titik hilang sebelum sampai ke Mini OS. Jeda di atas 21 ms saat jari bergerak:

| Keadaan chip sentuh | Jeda > 21 ms |
|---|---|
| Sesudah boot, mode charger menyala (rekaman 1) | 25% |
| Sesudah boot, mode charger menyala (rekaman 2) | 9% |
| Mode charger dimatikan | 5% |
| Sesudah reset chip, mode charger mati, kabel terpasang | 3% |
| Sesudah reset chip, mode charger mati, kabel dicabut | 1% |

- **Bus:** satu pembacaan memakan 8,8 ms, sedangkan panel melapor tiap sekitar 13 ms. Kernel mulai membaca 0,04 ms sesudah interupsi, jadi kernel tidak terlambat.
- **Penyebab bus lambat:** bawaan SoC 400 kHz, tetapi device tree `wingtech/msm8937/common/touchscreen.dtsi` menurunkannya ke 100 kHz. Driver juga selalu membaca 91 byte: 10 jari dan data gestur, walaupun hanya satu jari dan gestur mati.
- **Perbaikan dasar, di kernel:**
  1. Driver hanya membaca yang dibutuhkan: data gestur hanya saat mode gestur aktif.
  2. Kembalikan bus ke 400 kHz di device tree.
  3. Mode charger: ukur dulu dengan urutan bolak-balik, baru putuskan. Data sekarang belum memisahkannya dari efek reset.
- **Risiko:** alasan 100 kHz tidak tercatat. Bisa jadi demi panel lain (IST30xx) yang memakai bus sama. Uji satu perubahan per image, hanya lewat RAM, dan pantau error I2C.
- **Lulus bila:** pembacaan di bawah 3 ms, jeda di atas 21 ms kurang dari 2% dengan kabel terpasang, dan 0 error I2C.
- **Hasil (2026-12-29, boot RAM, jari pemilik, kabel terpasang, sekitar 40 detik):**

| Ukuran | Sebelum | Sesudah | Target |
|---|---|---|---|
| Satu pembacaan | 8,8 ms | 1,7 ms (terburuk 1,9) | < 3 ms, lulus |
| Error I2C | tidak dihitung | 0 dari 848 sentuhan, dan 0 dari 3.000 baca firmware | 0, lulus |
| Jeda > 21 ms | 9–25% | 2,6% (12 dari 469) | < 2%, **belum lulus** |

- **Mode charger, uji kedua (2026-12-29, bolak-balik, 529 selang):** panel sempat memburuk lagi setelah boot berikutnya dan sebagian sentuhan terasa tidak terdaftar. Jeda > 21 ms saat mode nyala 16% dan 20%, saat mati 2% dan 2%. Rekaman uji pertama (5%, 3%, 2%, 1%) diambil saat panel sedang baik, jadi tidak menunjukkan bedanya.
- **Keputusan:** mode charger dimatikan. `ubah-dtb.py` menghapus `focaltech,charger-detect` dari DTB land. Keputusan sementara sebelumnya ("tetap mengikuti driver") salah.
- **Risiko:** mode itu dibuat untuk charger yang berisik. Sentuhan hantu dengan charger dinding belum diuji.
- **Device tree:** source di `SUMBER.txt` tidak lengkap (`qcom/pmi8950.dtsi` tidak ada), jadi perubahan dicatat dan diterapkan oleh `kernel/ubah-dtb.py` saat `build.sh`.
- **Belum terbukti:** panel IST30xx pada bus 400 kHz, karena HP uji memakai panel FocalTech.

### PR #37 — Thread sentuhan sendiri
- [x] **Masalah:** sentuhan dibaca di thread yang juga menunggu panel. Keterlambatannya rata-rata 1,3 ms dan terburuk 16,5 ms; titik di antaranya digabung.
- **Perbaikan dasar:** satu thread prioritas tinggi membaca evdev, memutuskan pemilik sentuhan (OS atau app), lalu mengirimnya. Waktu asli dari kernel ikut disimpan. Ini mewujudkan [03, bagian 3.4](03-display-pipeline-rewrite.md) dan menggantikan percobaan `dispatch_early` yang belum di-commit.
- **Lulus bila:** terburuk di bawah 4 ms, juga saat UI sengaja dibuat macet.
- **Hasil (2026-12-29, boot RAM, usapan buatan):** terburuk 0,4 ms, rata-rata 0,1 ms. Angka itu tetap sama saat program gambar dibekukan 0,6 detik sebanyak enam kali. Tiga test menjaga aturan pemilik sentuhan. `os-diag.log` kini mencatat `sentuh`, `telat`, dan `telat_max`.
- **Belum terbukti:** dua jari sekaligus dan pemakaian dengan jari pemilik.

### PR #38 — Gestur tepi tidak menelan scroll
- [x] **Masalah:** usapan naik-turun yang mulai 34 px dari tepi tidak pernah sampai ke app (0 frame, dibanding 267 di tengah), lalu dikirim sebagai ketukan. Bukan penyebab keluhan di atas: 0 dari 39 usapan pemilik mulai di tepi.
- **Perbaikan dasar:** aturan tepi hanya ada di satu tempat. App menerima sentuhan sejak awal, dan bila ternyata gestur Kembali, OS mengirim `wl_touch.cancel`.
- **Lulus bila:** test tepi, balik arah, dua jari, dan Kembali semuanya lulus.
- **Hasil:** aturan tepi sekarang satu, di `EdgeSide` (`os-ui`), dipakai shell dan app Android. Arah diputuskan setelah 16 px. Tombol Kembali dulu dikirim dua kali (ESC dan BACK), sekarang satu BACK. 8 test baru lulus. Di HP: gulir dari tepi kiri dan kanan berjalan, tarikan 52 px tidak berefek, dan satu usapan mundur satu halaman di Brave. Uji dua jari baru lewat test, belum dengan jari asli.

### PR #39 — Jalur gambar didahulukan dari app
- [x] **Masalah:** saat CPU sangat sibuk, sisi OS (loop layar dan program `compositor`) kadang terlambat menampilkan frame yang sebenarnya sudah siap.
- **Perbaikan:** urutan prioritas ditetapkan di satu tempat (`sys.rs`): sentuh 2, jalur gambar 1, app biasa. Loop layar hanya didahulukan saat app Android tampil.
- **Hasil (8 thread sibuk, 16 usapan berjarak tetap per putaran, urutan seimbang, sekitar 775 frame per putaran):**

| Prioritas jalur gambar | Hilang karena OS | Hilang karena app/Android terlambat |
|---|---|---|
| Mati | 9 · 10 | 16 · 20 |
| Hidup | 0 · 0 | 21 · 31 |

- **Batasnya:** ini tidak mengurangi total frame hilang secara jelas (25 · 30 dibanding 21 · 31). Tanpa beban, OS tidak menghilangkan frame sama sekali, dengan atau tanpa prioritas. Sisa frame drop di Brave berasal dari app/Android yang mengirim frame terlambat.
- **Koreksi:** tabel lama (1,9–4,3% turun menjadi 0,1–0,7% dengan satu thread sibuk) dicabut. Skrip pengusapnya sendiri tersendat saat ada beban, jadi angkanya tidak sah.
- **Lanjutan, belum dikerjakan:** cari ke mana sekitar 11 ms dari 16,7 ms per frame habis di sisi Android.

### PR #40 — Jam benar sebelum Android menyala
- [x] **Masalah:** HP menyala dengan jam 1970. Android memajukan jam ke tanggal pembuatannya (27 September), lalu jam melompat ke tanggal asli setelah NTP. Sebelum lompatan, Brave gagal membuka koneksi aman.
- **Penyebab:** RTC HP ini terus berjalan saat HP mati, tetapi tidak bisa ditulis, jadi angkanya mulai dari 1970.
- **Perbaikan:** setiap NTP berhasil, `os-hal/src/clock.rs` mencatat jam asli bersama angka RTC. Saat boot, jam dihitung dari selisih RTC sejak catatan itu, termasuk lama HP mati, dan dipasang sebelum Android menyala. Jam yang sudah masuk akal tidak diubah, dan jam tidak dimundurkan.
- **Hasil:** 4 test baru lulus. Di HP, Android menyala dengan jam yang benar sebelum Wi-Fi tersambung.
- **Belum terbukti:** apakah lompatan jam memang penyebab Brave macet. Itu baru terlihat satu kali. Bila baterai dilepas, jam memakai catatan terakhir sampai NTP berhasil.

### Catatan terbuka Tahap A2
Diterima pemilik pada 2026-12-29 untuk dikerjakan nanti. Pemilik menilai sentuhan dan gambar sudah stabil.
- [x] **Frame lambat:** teruji pada boot + buka Brave (2026-12-30, `-Fast` + fix `usb_debug`): **`0` baris `LAMBAT`** di `/run/os-gpu.log` (rata-rata gambar `0,91–1,09 ms`, terburuk `14,7 ms` dari 240 frame; pada boot eMMC release sebelumnya `0` baris `LAMBAT` dari 1.320 frame). Satu-satunya `LAMBAT` di `/run/os-diag.log` hanya terjadi di detik `7,50` (`tampil=410 ms`) saat masih fallback CPU sebelum GPU compositor siap.
- [x] **Frame Brave terlambat (terdiagnosa 2026-12-30):** dari `dumpsys gfxinfo com.brave.browser` (1.266 frame): total `50th = 12 ms` (`90th = 18 ms`, `95th = 19 ms`, `99th = 29 ms`, jank `2,53%`), sementara **GPU Adreno 505 hanya `50th = 2 ms` (`90th = 4 ms`)**. Sisa ~9–10 ms habis di sisi **CPU/Skia `issue draw commands`** (`30` frame lambat vs `5` UI thread) dan pipeline `surfaceflinger` (`Number High input latency: 603/1266`). Compositor Mini OS sendiri hanya `~1,0 ms`.
- [ ] **Jeda sentuh > 21 ms:** terakhir 2%, sedangkan kriteria #36 di bawah 2%. Perlu uji sentuhan jari asli + investigasi `High input latency` di Brave.
- [ ] **Charger dinding:** periksa sentuhan hantu, karena mode charger panel dimatikan. *(Butuh uji charger dinding fisik.)*
- [ ] **Panel IST30xx:** belum diuji pada bus 400 kHz. *(Unit Redmi 3S ini memakai `fts_ts-mi8937` / FocalTech, bukan `IST30xx`.)*
- [ ] **Dua jari:** belum diukur dengan jari asli. *(Butuh uji sentuhan fisik.)*

---

## Tahap A3 — RAM, freeze per app, dan push `[selesai, ada catatan terbuka]`

Tujuan pemilik (2026-12-29): perilaku seperti iOS. App dibekukan saat ditinggalkan, tetapi notifikasi push tetap masuk. RAM diatur oleh Mini OS (Linux), bukan oleh Android.

### Hasil uji awal (2026-12-29, build release, boot RAM)
Alat: [uji_app.py](../../04-mini-os/tools/e2e/uji_app.py), membuka semua 23 app dari All apps.

| Ukuran | Hasil |
|---|---|
| RAM tersedia sesudah semua app dibuka dua putaran | 846 dari 1.831 MB |
| RAM tetap | `os-init` 128 MB, `compositor` 44 MB |
| App Android hidup bersamaan | 5 dari 5 yang terpasang; batas jumlahnya belum ketemu |
| Saat RAM dipenuhi buatan | 3 app latar dimatikan pada sisa sekitar 410 MB, padahal swap masih kosong sekitar 1,4 GB |
| Frame lambat | 34 dalam 46 kali buka-tutup, terburuk 124 ms (halaman "Android Apps", pertama dibuka) |

### Yang sudah ada dan yang belum
| Bagian | Keadaan |
|---|---|
| Kernel: `cgroup.freeze` dan `BINDER_FREEZE` | Ada |
| Freezer bawaan Android 13 | Ada, mati (`use_freezer=false`, jeda bawaan 10 menit) |
| Grup proses per app | Belum: semua app di `/dockdroid/android` |
| Pembunuh app (`lmkd`) | Memakai batas cache berkas (`use_minfree_levels=true`), tidak melihat sisa swap |
| `ro.sys.fw.bg_apps_limit=2` di `dockdroid.rs` | Tidak berpengaruh; Android tetap memakai 32 |
| Layanan push (Google atau microG) | Tidak terpasang, jadi push FCM belum bisa masuk |

### Pembagian tugas
Mini OS memegang keputusan karena hanya ia yang melihat seluruh HP: app OS, app Android, swap, dan layar. Android tetap memberi tahu app mana yang masih penting.

| Tugas | Pemilik |
|---|---|
| Batas RAM, tekanan memori (PSI), pemindahan ke zram | Mini OS |
| Memilih dan mematikan app saat RAM habis | Mini OS |
| Kapan app dibekukan (jeda, layar mati) | Mini OS menetapkan aturannya |
| Menandai app yang masih bekerja (musik, telepon, unduhan) | Android, lewat `oom_score_adj` yang bisa dibaca dari Linux |
| Membekukan dan mencairkan proses beserta Binder | Android, memakai freezer bawaannya |

**Kenapa freeze tidak dilakukan langsung dari Linux:** Android harus tahu app sedang beku. Kalau tidak, ia mengirim pesan ke app yang tidak bisa menjawab, lalu menganggapnya macet (ANR). Push juga butuh Android mencairkan app tujuan lebih dulu.

### PR #41 — RAM diatur Mini OS, freeze per app
- [x] **Langkah:**
  1. Berikan container cabang cgroup v2 sendiri, supaya Android bisa membuat grup per app dan tidak melihat cgroup milik host.
  2. Nyalakan freezer Android dengan jeda sekitar 10 detik.
  3. Buat pengatur RAM di DockDroid, aturannya dari `device.toml`: baca PSI, sisa swap, dan `oom_score_adj`. Urutannya: pindahkan app beku ke zram, lalu matikan app latar terlama, dan jangan pernah app di depan.
  4. `lmkd` tetap hidup sebagai pencatat prioritas dan jaring pengaman terakhir, dengan ambang yang lebih rendah.
  5. Hapus `bg_apps_limit` yang tidak berpengaruh.
- **Harus dicek dulu:** freezer Android mau menyala di dalam container, cara memindahkan RAM app ke zram di kernel 4.19 (`memory.reclaim` tidak ada), dan apakah controller `memory` bisa diambil dari cgroup v1 milik Android (lihat temuan #26).
- **Lulus bila:**
  - App latar memakai 0% CPU sesudah jeda, dan terbuka lagi tanpa memuat ulang.
  - Musik dan unduhan di latar tetap berjalan.
  - Dengan pengisian RAM yang sama, lebih banyak dari 2 app bertahan dan swap terpakai sebelum app dimatikan.
  - Tidak ada ANR selama 30 menit buka-tutup app.
- **Hasil (2026-12-29, boot RAM `-Fast`, belum di-flash):**
  - Tiga akar masalah ditemukan dan diperbaiki:
    1. `dockdroid-container`: bind `rw` `/sys/fs/cgroup/dockdroid/android` (`chown 1000:1000`) menggantikan mount host `ro` → Android membentuk **34** direktori `uid_*` per app (`procs=2` di root).
    2. `dockdroid-container`: tulis `"0"` ke `cgroup.procs` lalu `unshare(CLONE_NEWCGROUP)` sebelum bind-mount → error `cgroup.freeze not present` hilang.
    3. Kernel 4.19 ([0002-binder-freeze-pid-ns.patch](../../01-ports-target/platforms/qcom-msm8937/kernel/patches/kernel/0002-binder-freeze-pid-ns.patch)): `BINDER_FREEZE` dan `BINDER_GET_FROZEN_INFO` menerjemahkan `info.pid` dari namespace pemanggil ke host `tgid` (`find_vpid` + `pid_nr`) → error `unable to read freezer info` hilang.
  - Commit: `02-dockdroid` `62485a9`, `04-mini-os` `688449a`, `01-ports-target` `a1047ec` (semua belum di-push).
  - Unit test PC: `dockdroid-core` 9/9, `dockdroid-power` 5/5; `cargo check os-init` lulus; `smoke_test_rndis.py` 10/10.
  - Freezer Android aktif (`use_freezer=true`, `freeze_debounce_timeout=10000`, `ActivityManager: Freezer enabled`), `lmkd` beralih ke monitor PSI (`ro.lmk.use_minfree_levels=false`), dan `bg_apps_limit` dihapus.
  - Uji `/proc/<pid>/reclaim` (`anon`) pada `com.android.externalstorage` (beku): `VmRSS` 85 → 46 MB, `VmSwap` 0 → 38 MB (`rc=0`).
  - Uji tekanan RAM (5 app Android + balloon inkompresibel `tmpfs` 100 MB/langkah): **5/5 app bertahan sampai balloon 800 MB (`MemAvailable` 177 MB)**. App pertama baru mati di balloon 900 MB (`MemAvailable` 90 MB, **`zram0` terpakai 1.073 MB**), berurutan dari `oom_score_adj` tertinggi (`935→915→910→905` oleh `dockdroid`, lalu `700→600→200→100→0` oleh `lmkd` PSI). Setelah balloon dibersihkan: **0 ANR**, `system_server` & `compositor` tetap hidup, `MemAvailable` pulih ke 1.265 MB.
- **Belum terbukti:** musik dan unduhan di latar saat app lain beku, soak test 30 menit buka-tutup app, serta build `release` dan flash.
- **Catatan batas RAM:** di 2 GB RAM + 1,5 GB `zram` (tanpa swap eMMC), sekitar 4–6 app berat atau 10–14 app ringan bisa hidup bersamaan di RAM/`zram`. Untuk rasa "100 app tetap terbuka seperti iOS", lihat PR #44.

### PR #42 — Push tetap masuk saat app beku
```mermaid
flowchart TD
    S["Server app"] --> F["FCM (Google)"]
    F --> G["Layanan push di HP<br/>tidak dibekukan"]
    G --> A["Android mencairkan<br/>app tujuan"]
    A --> N["Notifikasi ke panel Kadar"]
    N --> B["App dibekukan lagi"]
```
- [x] **Langkah:**
  1. Cek apakah ROM mengizinkan microG menyamar sebagai layanan Google. Bila tidak, bandingkan RAM paket Google asli.
  2. Pasang layanan push dan kecualikan dari freeze dan dari pengatur RAM.
  3. Ubah aturan layar mati (K1): bekukan app saja. Sekarang seluruh container ikut beku, jadi push pasti berhenti.
- **Akibat:** HP terhubung ke server Google walaupun tanpa akun, dan baterai saat layar mati lebih boros daripada sekarang.
- **Batas:** app tanpa FCM harus memakai layanan latar sendiri. App seperti itu tidak dibekukan.
- **Lulus bila:** pesan ke app yang beku muncul di panel dalam 10 detik, dengan layar nyala dan mati, lalu app beku lagi. Arus baterai layar mati dicatat sebelum dan sesudah.
- **Hasil (2026-12-30, boot RAM `-Fast`, belum di-flash):**
  - ROM `20.0-20260927-VANILLA-waydroid_arm64` tidak punya `FAKE_PACKAGE_SIGNATURE` untuk microG, jadi dipasang **Minimal GApps** (`MindTheGapps-13.0.0-arm64-20231025_200931.zip`, 14 file inti ~177 MB) sebagai overlayfs read-only di `/var/lib/dockdroid/overlays/gapps-overlay/` (`system.img` utuh).
  - Commit: `02-dockdroid` `ffd7be4`, `04-mini-os` `fe6e25a` (K4: `follow_screen()` tidak membekukan root container bila `KEEP_WARM` aktif), `04-mini-os` `5d54024` (deteksi otomatis semua app launcher lewat `cmd package query-activities` + `pm path` ke `/tmp/dockdroid_apps.txt`), `04-mini-os` `c586c98` (`cmd webviewupdate disable-multiprocess` untuk container 64-bit-only + `cmd deviceidle whitelist +com.google.android.gms` / `+com.google.android.gsf`).
  - Login Google & download app dari Play Store berjalan normal. Ongkos RAM bersih awal ~216 MB (`MemAvailable` ~1.011 MB dari 1.227 MB; `com.android.vending` dikompilasi penuh `status=speed`).
- **Belum terbukti:** pesan push FCM nyata ke app yang beku saat layar nyala/mati, perbandingan arus baterai layar mati sebelum vs sesudah K4, dan kompatibilitas Play Integrity (`BASIC`/`DEVICE`/`STRONG` saat ini `NO` karena bootloader unlocked + `userdebug`/`test-keys` + container).

### PR #43 — Stutter saat membuka app
- [x] Cari penyebab frame 25–34 ms saat buka-tutup app, mulai dari halaman "Android Apps" (124 ms).
- **Lulus bila:** `uji_app.py` mencatat 0 frame lambat dalam dua putaran.
- **Hasil (2026-12-30, boot RAM `-Fast`, belum di-flash):**
  - Ditemukan **Pola A** (~48/56 baris `LAMBAT` di `/run/os-gpu.log`): saat `REQ_APP` aktif, `compositor/main.c` melewati `native_fence` dan memanggil `gpu_finish()` sinkron (`glFinish`), menahan CPU 9–13 ms padahal `scene` cuma 3 ms.
  - Commit: `04-mini-os` `7420be2` — teruskan `ui_fence` ke layer UI `show_app()` di `display_mdp.c` dan aktifkan jalur `gpu_native_fence_create()` saat `REQ_APP`.
  - Setelah perbaikan: `LAMBAT` saat buka Brave & Play Store turun **56 → 0**. Pada `uji_app.py` (dengan Minimal GApps + 4 app Android hidup): frame lambat **34 → 32** (terburuk 124 → 105 ms), **putaran 2 (`cepat:*`) 18 dari 23 app = 0 frame lambat**, 0 ANR/crash/`am_kill`, `MemAvailable` akhir 740 MB (`zram0` terpakai 499 MB).
- **Belum terbukti / sisa:** **Pola B** (upload tekstur/layer besar pertama kali pada putaran 1 `normal:*`, seperti `AndroidApps` 105 ms) belum mencapai 0 frame lambat.

### PR #44 — Snapshot & state restore (efek 100 app seperti iOS)
- **Prinsip:** iOS pun tidak menyimpan 100 proses hidup di RAM. Yang hidup/beku di RAM/`zram` tetap ~5–14 app terbaru (PR #41); selebihnya dimatikan diam-diam tanpa `force-stop` sambil menyimpan screenshot kecil dan state halaman terakhir.
- [x] **Langkah:**
  1. Simpan screenshot kecil terakhir (~40–80 KB, mis. WebP/JPEG di `/var/lib/dockdroid/snapshots/`) saat app ditinggalkan atau sebelum ditutup karena RAM penuh.
  2. Pastikan penutupan oleh pengatur RAM memakai `SIGKILL` normal setelah `onStop` (bukan `am force-stop`), agar Android tetap menyimpan `savedInstanceState` (halaman, tab, posisi scroll).
  3. Saat user membuka kembali app yang prosesnya sudah mati: tampilkan screenshot terakhir sesaat di switcher sambil menghidupkan proses app ke halaman terakhirnya (bukan layar hitam).
  4. Tidak memakai swap ke eMMC agar eMMC awet dan tidak melambat.
- **Lulus bila:** daftar recent bisa menampung puluhan–100 app dengan thumbnail terakhir, dan app yang sudah ditutup karena RAM penuh kembali ke tampilan instan + state terakhir saat dibuka lagi.
- **Hasil (2026-12-30, boot RAM `-Fast`, belum di-flash):**
  - Commit: `04-mini-os` `5085e7e`, `a3b3370`, `2043a7d`.
  - Layar teks polos `"Waiting for Android..."` dihapus — diganti 1 layar loading terpadu (`membuka.html` memakai kelas `.tembus` transparan).
  - Snapshot terakhir app di-blur **1×** dengan **3-pass separable sliding-window box blur** (pendekatan Gaussian halus, 0 ms di loop render), dirender dengan `plane=false`, ditambah persentase progres nyata (`Starting Android · 5–45%` → `Opening · 45–96%`), dan **animasi fade-out / unblur 0,38s** (GPU `alpha` quad `ease-out`).
  - Unit test `launch_pct_monotonic_and_caps_below_100` lulus; `smoke_test_rndis.py` 10/10; pemilik mengonfirmasi blur & unblur terlihat baik di layar HP.
- **Belum dikerjakan:** penyimpanan snapshot permanen ke `/var/lib/dockdroid/snapshots/` lintas reboot (saat ini memakai snapshot memori `task_list`).

### Keputusan pemilik yang sudah ditetapkan (2026-12-30)
| No | Pertanyaan | Keputusan |
|---|---|---|
| K3 | Boleh memakai push lewat server Google (microG)? | **Ya** (diuji pakai Minimal GApps dulu karena ROM tanpa `FAKE_PACKAGE_SIGNATURE`) |
| K4 | Layar mati membekukan app saja, bukan seluruh Android (mengganti K1)? | **Ya**, sudah diterapkan di `fe6e25a` |

### Urutan
#41–#44 selesai (ada catatan terbuka di atas). Sesudah ini Tahap B (#27, #28).

---

## Tahap B — Ketahanan dan test

### PR #27 — PID 1 yang tahan crash
- [x] **Masalah:** kalau thread UI panic, layar membeku selamanya. Proses yatim juga tidak pernah dibersihkan.
- **Hasil (2026-12-30, commit `b52f076`):** `supervisor_fork()` single-threaded setelah `SubsystemManager::init()` / `switch_root` dan sebelum `usb_debug::start_usb_debug_async()`. Panic hook mencatat ke `/run/os-crash.log` & `/var/lib/minios/last-crash.log` lalu keluar kode `101`; parent `PID 1` (1,6 MB RSS) menuai zombie (`waitpid(-1)`) dan memicu `system_reboot_bootloader()` jika crash `< 60s`, atau `system_reboot()` sesudahnya. Terverifikasi di HP: `PID 1` (`1668 KB`) mengawasi `PID 372` (`os-init`, `68 MB`), `smoke_test_rndis.py` **10/10 PASS**. *(Belum diuji fault-injection crash buatan & start/stop DockDroid 10×.)*
- **Perbaikan:** pecah menjadi dua proses sejak awal boot, sebelum ada thread:
  - **PID 1:** pengawas kecil yang hanya membersihkan zombie dan memantau proses utama.
  - **Proses utama:** seluruh isi `os-init` sekarang. Panic di thread UI menghentikan proses ini.
  - Kalau proses utama mati: simpan log, lalu reboot. Kalau mati dua kali berturut-turut dalam 60 detik setelah boot, masuk ke fastboot supaya HP tetap bisa diselamatkan.
- **Kenapa bukan `waitpid(-1)` langsung:** itu berebut status dengan `Child::wait()` milik Rust di proses yang sama.
- **Lulus bila:** crash buatan berakhir dengan reboot yang tercatat, crash berulang berakhir di fastboot, dan tidak ada zombie tersisa setelah DockDroid dinyalakan dan dimatikan 10 kali.

### PR #28 — Test hijau dan CI
- [x] Perbaiki empat test `os-ui` yang gagal konsisten (149 lulus, 4 gagal, 3 dilewati):

| Test | Penyebab | Tindakan |
|---|---|---|
| `gpu_list_draws_the_same_screen` | Pemutar test belum mengenal `OP_CLIP`; `OP_BOX` dan `OP_SHADOW` juga belum ada | Tambahkan ketiganya. Ini penjaga jalur GPU, jadi dikerjakan pertama |
| `panel_tombol_diatur_dan_kadar_ditarik` | Tombol bawaan kini punya tambahan nomor 12 | Pastikan memang disengaja, lalu perbarui harapan test |
| `harus_ditarik_penuh_dan_bisa_saat_terkunci` | Tombol `Tangkap` tidak ditemukan | Cari penyebabnya: tombol hilang atau test usang |
| `app_berputar_mengikuti_jari_dan_bisa_batal` | Gestur tarik tidak lagi memegang app | Cari penyebabnya; mungkin kerusakan nyata |

- [x] Tambahkan GitHub Actions di kedua repo: test host dan `cargo check` untuk `aarch64-unknown-linux-musl`. Test `os-hal` membaca `01-ports-target/`, yang berada di luar repo, jadi profil itu perlu disalin sebagai data test.
- **Lulus bila:** semua test hijau tanpa menghapus test atau melonggarkan kriteria di [11-aturan-dan-kriteria.md](11-aturan-dan-kriteria.md).
- **Hasil (2026-12-30):** commit `04-mini-os` `59e0704`, `02-dockdroid` `a5ae593`. Seluruh **155/155 test `os-ui` hijau** (3 diabaikan). `replay_tests.rs` kini mendukung `OP_TARGET` (3 arg), `OP_CLIP`, `OP_BOX`, dan `OP_SHADOW`. GitHub Actions `.github/workflows/ci.yml` ditambahkan di kedua repo.

---

## Tahap C — Rapikan struktur

### PR #29 — Satu kontrak HAL
- [x] **Masalah:** ada dua set kontrak. `WifiHal`, `CameraHal`, dan sejenisnya hanya dipakai perintah debug `hal`. `WifiPort`, `ModemPort`, dan `CameraPort` belum dipanggil siapa pun.
- **Perbaikan:**
  1. Pertahankan `ports.rs`. Hapus trait lama di `lib.rs`, `MockHal`, `PhoneHal`, dan `HardwareDoor`.
  2. `Board` menyediakan port (`wifi_port()`, `modem_port()`, `camera_port()`), dan shell `hal` memakainya.
  3. UI tetap memakai `HardwareSnapshot` dan `HwCommand`, karena pola itu sudah baik.
- **Hasil (2026-12-30):** `MockHal`, `PhoneHal`, `phone.rs`, `HardwareDoor`, dan 5 trait lama di `os-hal/src/lib.rs` dihapus; `Board` menyediakan `wifi_port()`, `modem_port()`, `camera_port()`. 32/32 test `os-hal` & `cargo check os-init` lulus.

### PR #30 — Logika container pindah ke DockDroid
- [x] **Masalah:** [dockdroid.rs](../../04-mini-os/crates/os-init/src/dockdroid.rs) memuat skrip shell panjang untuk properti, GPU, jaringan, dan tunggu `READY`. Path cgroup DockDroid juga tertulis di dua repo.
- **Hasil (2026-12-30):** tambah `crates/dockdroid-cli/src/lifecycle.rs` dan subcommand `up`, `launch <pkg>`, `status`, `stop` di `02-dockdroid`; hapus `CONTAINER_START_SNIPPET` & `NET_BOOTSTRAP_SNIPPET` (**-332 baris**) dari `04-mini-os/crates/os-init/src/dockdroid.rs`. `9/9` test `dockdroid-core` lulus, build ARM64 bersih, `smoke_test_rndis.py` **10/10 PASS**, `dockdroid status` cocok, `READY` **14,9s** *(sedikit di atas ~13s karena termasuk inisialisasi awal + setup jaringan/whitelist/AOT)*.

### PR #31 — Bersih-bersih
- [x] Hapus crate `os-droid` (436 baris, versi awal DockDroid, tidak dipakai).
- [x] Pindahkan pembacaan `fsr_fps` di [scene.rs:68](../../04-mini-os/crates/os-ui/src/mini/scene.rs#L68) keluar dari jalur gambar (Aturan Keras nomor 7).
- **Hasil (2026-12-30):** commit `04-mini-os` `662bc6a` (-462 baris, warning Cargo `os-droid` hilang). `fsr_fps` kini di-cache di `LiveStats::refresh()`. Sisa opsional: perbarui README, tinjau branch `worktree-agent-*`, ukur RAM `os-init`.
- [x] Perbarui README `04-mini-os` (hapus `playground/`) dan `02-dockdroid` (status aktif teruji di Redmi 3S fisik).
- [x] Tinjau empat branch `worktree-agent-*`: keempatnya (`a0231e04e45ed2c2e`, `a299d61365ad093ca`, `aa37925751fd8cffe`, `aa85ce05c63bcb971`) sudah **MERGED** ke `mini-os-shell` (siap dihapus bila pemilik mengizinkan).
- [x] Ukur `os-init` release (`26,63 MB`): `.text` **23,21 MB** (87%), `.rodata` **2,10 MB**, `.eh_frame` **0,73 MB**, `.gcc_except_table` **0,34 MB**, `.data.rel.ro` **0,17 MB**; `VmLck` saat runtime ~31 MB (`MCL_CURRENT`).

---

## Tahap D — Siap untuk HP kedua

### PR #32 — Backend layar gagal dengan jujur
- [x] [display_hwc.c:38](../../04-mini-os/compositor/display_hwc.c#L38) mengembalikan sukses tanpa menampilkan apa pun. Hentikan dengan pesan jelas, supaya `os-init` pindah ke jalur darurat.
- [x] `compositor/build.sh` mencatat backend ke `out/backend.txt`, dan `build-mi8937-boot.ps1` menolak merakit image bila berbeda dari `display_backend` di `device.toml` (default `mdp`).
- **Hasil (2026-12-30):** commit `04-mini-os` `1dcad1e` — `present_hwc_or_drm()` kini mencetak pesan error dan mengembalikan `1`.

### PR #33 — Lepas dari `/dev/fb0`
- [x] Ukuran panel dibaca lewat satu fungsi di `os-hal`: `fb0` bila ada, selain itu DRM. Pemakainya sekarang ada di [screen/mod.rs:39](../../04-mini-os/crates/os-init/src/screen/mod.rs#L39), [main.c:19](../../04-mini-os/compositor/main.c#L19), dan dua tempat di `dockdroid.rs`.
- [x] Jalur CPU menjadi opsional, sehingga UI tetap bisa mulai tanpa `fb0`.
- **Lulus bila:** Redmi 3S berperilaku sama, dan simulasi tanpa `fb0` di PC tidak menghentikan UI. Tanpa ini, PR #1 tidak akan cukup.
- **Hasil (2026-12-30):** commit `04-mini-os` `panel_size()` + `parse_mode_line()` + `parse_fb_virtual_size()` di `os-hal/src/device.rs`, dipakai `dockdroid.rs`, `screen/mod.rs` (`cpu: Option<CpuPath>`), dan fallback `GFX_PANEL`/`fb0/modes` di `compositor/main.c`. 32/32 test `os-hal` lulus, `compositor` & `os-init` lulus tanpa warning.

### PR #34 — MAC Wi-Fi berbeda di tiap HP
- [x] Semua HP WCNSS sekarang mendapat MAC yang sama bila `wifi_mac_fallback` kosong ([wcnss.rs:13](../../04-mini-os/crates/os-hal/src/radio/drivers/wcnss.rs#L13)). Buat MAC acak sekali, simpan di rootfs, lalu pakai terus. Jangan commit nilainya.
- **Hasil (2026-12-30):** commit `04-mini-os` `60b2916` — `load_or_create_mac()` membuat MAC acak *locally-administered unicast* sekali di `/var/lib/minios/wifi_mac` lalu memakainya kembali.

## Tahap E — Saat HP kedua ada
Kerjakan PR #1 (DRM/HWC2) dan PR #2 (Gralloc4 dan `dma_heap`). Urutan HP yang disarankan: satu HP dengan chipset msm8937 dulu untuk membuktikan alur porting, baru chipset lain.

---

## Risiko lain yang dicatat
- **Isolasi container:** DockDroid tidak membatasi capability dan belum memakai seccomp, jadi root di Android bisa berdampak ke host. Perlu rancangan sendiri setelah Tahap C.
- **Urutan cgroup:** proses Android dimasukkan ke cgroup setelah mulai berjalan. Secara teori ada proses yang bisa lolos dari pembekuan. Belum diperiksa.

## Aturan uji setiap tahap
1. Test PC hijau dan `check_hal_boundaries.ps1` lulus.
2. Cek baterai, lalu uji lewat `fastboot boot`.
3. Jalankan `smoke_test_rndis.py`, dan buka app lewat layar HP supaya bisa dipantau.
4. Flash hanya setelah semua lulus dan pemilik menyetujui.

**Kalau gagal:** boot ulang HP untuk kembali ke image lama di eMMC, lalu batalkan commit PR itu.
