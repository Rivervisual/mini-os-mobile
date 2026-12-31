# 09. Peta porting: dari HTML ke Rust

Dipakai saat desain Kadar dipindah ke `crates/os-ui/src/mini/`. Desain: `design-preview/kadar.html`.
Alur: [08-fitur-app.md](08-fitur-app.md). Bahasa desain: [07-design-system-kadar.md](07-design-system-kadar.md).

Status kode di bawah hasil membaca sumber (2026-12-24), bukan uji di HP.

## Singkatan status

| Tanda | Arti |
|---|---|
| **Ada** | logika sudah jalan di Rust; tinggal ganti tampilan |
| **Sebagian** | ada, tetapi data atau alurnya lebih sedikit daripada desain |
| **Belum** | belum ada di Rust |
| **Hardware** | menunggu driver; tombolnya tidak dipasang sebelum jalan |

## 1. Fondasi, dikerjakan sebelum layar apa pun

| Bagian | Di mana | Status |
|---|---|---|
| Turunan aksen 34% | `UiTokens` di `mini-ui-kit/src/tokens.rs` | Belum |
| Potongan dua warna (teks berganti warna di batas isian) | `UiPainter` + `mini/painter_adapter.rs` + `mini-gfx` | Belum |
| Angka besar berjarak rapat | `FontEngine::advance` di `canvas.rs` | Belum |
| Komponen level, track, blocks, cells, comb, curve, numeral, deck | `mini-ui-kit/src/components/` | Belum |
| Layar isian (satu bentuk untuk semua ketikan) | `mini/textinput.rs` + satu `Screen` baru | Belum |
| Lembar pilihan | `mini/modal.rs` | Sebagian (dialog, menu konteks) |
| Snackbar Undo | `mini/modal.rs` | Ada |
| Kembali ke app pemanggil | tumpukan layar di `MiniOs` | Belum |
| Gerak per jenis perpindahan | `mini/turnstile.rs`, `mini/anim.rs` | Sebagian |

`turnstile.rs` membiarkan tile tetap terlihat saat app ditutup; di HTML tile muncul sesuai giliran.
Samakan saat porting.

## 2. Cangkang OS

| Layar (kunci di HTML) | Kode Rust | Status | Butuh |
|---|---|---|---|
| Start `start`, `edit` | `home_start.rs` | Ada | isi tile dari data app |
| Semua app `apps`, menu `ctx` | `all_apps.rs`, `modal.rs` | Ada | |
| Lock `lock`, PIN `pin`, PIN baru `pinset` | `lock_screen.rs`, `pin.rs` | Ada | |
| Quick panel `quick` | `overlays.rs` | Ada | |
| Task View `recent` | `tasks.rs` | Ada | RAM per app |
| Notifikasi `notif`, `banner` | `notify.rs` | Sebagian | dikelompokkan per app; notifikasi Android butuh jembatan DockDroid |
| Keyboard `keyboard` | `keyboard.rs` | Ada | |
| Cari semua `search` | `overlays.rs` | Sebagian | indeks kontak, catatan, file, setting; hitungan |
| Daya `power`, pengisian | `modal.rs` | Sebagian | geser untuk mematikan |
| Volume `volume` | | Belum | tombol fisik lewat input |
| Boot `boot`, layar tunggu `opening` | | Belum | tanda siap dari DockDroid |
| Setup `setup` | `screens.rs` | Ada | |
| Bagikan `share`, Buka dengan `openw`, izin `perm` | `screens.rs` | Sebagian | daftar app penerima |

## 3. App

Tambahan desain 2026-12-25, semuanya **Belum** di Rust:

| Bagian | Yang harus ditambah |
|---|---|
| Panel cepat | menyatu dengan notifikasi; atur tombol (4 sampai 12) |
| Start | tile bertumpuk, tile hidup, tarik turun untuk mencari |
| Semua app | tombol kembali hanya di sub-halaman |
| Contacts | daftar, petak, cari, favorit, menu tekan lama, isian lengkap |
| Files | pilih banyak, salin dan pindah lewat tempel, folder baru, urutkan, zip, Trash, file terbesar |
| Gerak | masuk dan naik folder menggerakkan isinya saja (240 dan 200 ms) |

| App (kunci) | Status | Yang sudah ada di Rust | Yang harus ditambah |
|---|---|---|---|
| Clock `clock`, `form`, `alarm`, `timeup` | Ada | stopwatch, timer, 4 alarm tersimpan, layar berdering, tunda | label alarm, durasi timer tersimpan; bunyi: Hardware |
| Calculator `calc` | Ada | hitungan dan uji | pita riwayat |
| Phone `phone`, `person`, `call`, `ringing` | Sebagian | kontak tersimpan, dialpad, panggilan demo | riwayat, ubah kontak, saran T9; telepon asli: Hardware |
| Messages `sms` | Belum | hanya `MiniAppId::Messages`, tidak tampil di daftar app | penyimpanan percakapan; SMS asli: Hardware |
| Notes `notes` | Sebagian | satu catatan | banyak catatan, cari, bagikan |
| Tasks `tasks` | Sebagian | teks dan selesai/belum, geser, urutkan | kemajuan 0 sampai 100 (ubah format simpan) |
| Calendar `calendar`, `event` | Sebagian | grid bulan, pindah bulan, rentang | acara: simpan, tambah, ubah, hapus |
| Files `files`, penampil `view` | Sebagian | folder asli, pratinjau teks, tempat | peta ukuran per folder, ganti nama, pindah, hapus, PDF, zip |
| Photos `photos`, potong `crop` | Sebagian | daftar gambar, penampil PNG | JPEG, favorit, hapus, potong |
| Camera `camera` | Hardware | dialog izin | |
| Music `music` | Sebagian | tombol putar di layar | antrean, acak, ulang; suara: Hardware |
| Recorder `recorder` | Hardware | | |
| Weather `weather` | Sebagian | ganti kota, satuan | data asli (lihat bagian 5) |
| Water `health` | Ada | hitung gelas | target bisa diubah |
| Compass `compass` | Hardware | sensor dibaca `os-hal` | |
| Memory `system` | Sebagian | info sistem | peta kotak per proses |
| Browser `droid` | Ada | permukaan app Android | |

Terminal dan 3D Benchmark ada di Rust tetapi tidak ada di desain. Putuskan saat porting: ikut gaya
Kadar, atau disembunyikan di balik Settings.

## 4. Settings

`SettingsPage` sudah punya: Root, Wifi, WifiJoin, Bluetooth, Display, Personalize, Sound, Gestures,
DateTime, Battery, Storage, Android, About, Power, Security. `Personalize` dan `Storage` tidak punya
halaman sendiri di desain (masuk Display dan Files).

| Layar | Status | Yang harus ditambah |
|---|---|---|
| Halaman yang sudah ada | Ada | tampilan baru |
| Notifications | Belum | izin per app (jam tenang sudah tersimpan) |
| Cari setting | Belum | satu tabel indeks, dipakai juga oleh pencarian global |
| Screen time `limits` | Belum | catatan pemakaian per app |
| Keep memory free `saver` | Belum | daftar app yang boleh ditutup otomatis |
| Clipboard `clip` | Belum | riwayat salinan |
| Backup `backup`, Update `update` | Belum | format cadangan; update dengan jalan balik |

## 5. Data dan hardware

Pola: `driver kernel -> os-hal -> HardwareService -> UI`. Kemampuan dibaca dari hasil probe, bukan
dari nama HP.

| Data | Sumber | Keadaan |
|---|---|---|
| Kecerahan, Wi-Fi, Bluetooth, pesawat, senter, volume | `HwCommand` | perintah ada; buktikan di HP |
| Baterai, sensor, orientasi | `HardwareSnapshot` | ada; buktikan di HP |
| Cuaca | modul baru, ambil lewat `curl` di thread terpisah | belum |
| Suara, mikrofon | kartu suara belum ada | Hardware |
| Kamera | node kamera belum ada | Hardware |
| Telepon, SMS | modem belum jalan | Hardware |

Data baru yang perlu disimpan (`mini/system.rs`, `encode`/`decode`): catatan jamak, kemajuan tugas,
acara, riwayat panggilan, percakapan, kota cuaca, target air, label alarm, durasi timer, warna dan
pilihan setting baru. Ubah formatnya sekali, dan berkas lama harus tetap terbaca.

## Urutan yang disarankan

1. Fondasi (bagian 1), dengan uji per komponen.
2. Clock sebagai contoh pola: data sudah ada, desainnya memakai hampir semua komponen.
3. Start, Lock, Quick panel, Task View, keyboard.
4. Files dan Settings.
5. App lain menurut kolom status: **Ada** dulu, lalu **Sebagian**, lalu **Belum**.

Tiap langkah: uji PC, render 720x1280 dibandingkan dengan HTML, satu commit.
