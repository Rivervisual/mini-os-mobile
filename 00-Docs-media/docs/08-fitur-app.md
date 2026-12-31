# 08. Fitur dan alur tiap app

Acuan sebelum dipindah ke Rust. Semua sudah bisa dicoba di `design-preview/kadar.html`. Angka dan namanya data contoh.

## Aturan alur, berlaku di semua app

| Pola | Kapan dipakai | Di HTML |
|---|---|---|
| Layar isian | apa pun yang harus diketik; Save mati sampai kolom pertama terisi | `edit_()`, layar `editor` |
| Lembar pilihan | menu tahan lama, memilih dari daftar, konfirmasi | `ask()` |
| Tahan lama | ubah atau hapus satu benda di daftar | `data-l="hold:jenis.nomor"` |
| Undo | semua hapus yang bisa dikembalikan | `undo_()` |
| Tahan tombol sampai penuh | hapus yang dipastikan dulu | `holdBtn()` |
| Kembali | ke halaman sebelumnya, lalu ke app pemanggil, terakhir Start | `back()`, `stack` |

Gerak pindah layar mengikuti [07-design-system-kadar.md](07-design-system-kadar.md).

## Telepon dan Kontak

| Alur | Langkah | Perlu di OS |
|---|---|---|
| Panggil nomor | Dialpad → ketik (saran nama T9) → tombol hijau → layar panggilan → akhiri | modem |
| Dari riwayat | ketuk baris → kartu kontak; nomor tak dikenal masuk ke Dialpad | penyimpanan riwayat |
| Atur riwayat | tahan baris: telepon, pesan, buang (Undo) | |
| Orang | petak makin besar makin sering bicara → ketuk → kartu kontak | penyimpanan kontak |
| Kontak baru | tombol tambah di tab orang, atau "Add to contacts" saat nomor tak cocok | |
| Ubah, hapus | kartu → pensil → layar isian; hapus ditahan, lalu Undo | |
| Panggilan masuk | geser naik untuk menjawab; Decline; tolak sambil membalas pesan | modem |

**App Contacts** (sama dengan tab orang di Phone): daftar A sampai Z dengan favorit di atas, atau petak menurut lama bicara; cari nama atau nomor; tambah; tahan untuk telepon, pesan, favorit, hapus. Kartu kontak punya tombol favorit. Isian kontak: nama (wajib), nomor, email, alamat, catatan.

## Messages

| Alur | Langkah | Perlu di OS |
|---|---|---|
| Baca dan balas | daftar → percakapan → ketik → kirim | modem |
| Pesan baru | New message → pilih orang → percakapan; kalau tidak jadi diisi, tidak disimpan | |
| Telepon dari percakapan | tombol telepon di kanan atas | |
| Salin atau hapus pesan | tahan gelembung | clipboard |
| Hapus percakapan | tahan baris daftar (Undo) | |

## Clock

| Alur | Langkah | Perlu di OS |
|---|---|---|
| Timer | tarik naik turun, atau preset 1, 5, 10, 25 menit → mulai → habis: geser naik | suara |
| Stopwatch | mulai, lap, ulang | |
| Alarm | ketuk untuk nyala/mati, geser untuk ubah jam, tahan untuk edit; paling banyak empat | alarm saat layar mati, suara |
| Alarm baru | tombol tambah → jam, menit, nama, hari, getar, nada → Save | |

## Tasks, Calendar, Notes

| App | Alur |
|---|---|
| Tasks | tambah (layar isian, paling banyak enam); ketuk untuk selesai; geser untuk kemajuan; tahan: ganti nama, hapus; tombol buang yang sudah selesai |
| Calendar | ketuk tanggal; panah bawah ganti bulan; Add an event → geser balok jam → judul; ketuk acara: ubah jam, ganti nama, hapus |
| Notes | petak makin besar makin panjang; ketuk untuk menulis; catatan kosong dibuang; tahan: bagikan, salin, hapus; cari lewat Cari semua |

## Files, Photos, Camera

| App | Alur | Perlu di OS |
|---|---|---|
| Files | petak atau daftar, path yang bisa diketuk; ketuk untuk membuka, tekan lama untuk memilih banyak; pindah atau salin lewat "Paste here"; folder baru, urutkan, detail, jadikan zip, Trash (pulihkan, kosongkan), daftar file terbesar. Penampil: PDF, teks, gambar, video, suara, zip; di penampil bisa Open with, bagikan, hapus | operasi file asli; pembaca PDF dan zip |
| Photos | geser sisir untuk hari; buka foto: favorit, bagikan, potong (disimpan sebagai salinan), hapus | galeri asli |
| Camera | terang gelap, zoom, ganti kamera, Photo atau Video, miniatur membuka Photos | driver kamera |

## Music, Recorder

| App | Alur | Perlu di OS |
|---|---|---|
| Music | putar, geser posisi, sebelum/sesudah, antrean, acak, ulang; tahan lagu: putar, putar berikutnya, bagikan | suara |
| Recorder | rekam, putar ulang; tahan: bagikan, ganti nama, hapus | mikrofon |

**Cari semua:** keyboard langsung terbuka. Sebelum mengetik tampil app terakhir, orang, dan pencarian sebelumnya. Kembali pertama menutup keyboard, kembali kedua keluar.

**Panel cepat dan notifikasi:** satu halaman. Tarik sekali: empat tombol cepat dan notifikasi. Tarik lagi atau ketuk "All controls": kecerahan, suara, semua tombol. Edit (atau tahan tombol): seret untuk memindah, lepas, tambah; empat pertama tampil di atas; paling sedikit 4, paling banyak 12.

**Tile di Start:** bergerak sendiri, satu tile tiap giliran (sekitar 3 detik), bergantian antara dua sisi. **Tumpukan:** di mode edit, jatuhkan tile ke tengah tile lain yang seukuran; geser naik turun untuk berganti, berganti sendiri juga; titik di kanan menunjukkan posisi; "Unstack" memisahkan.

## Weather, Water, Calculator, Compass, Memory

| App | Alur | Perlu di OS |
|---|---|---|
| Weather | geser sepanjang hari; pilih atau tambah kota; muat ulang (ada keadaan memuat) | jaringan |
| Water | tarik permukaan atau tambah gelas; target 6, 8, 10, 12 gelas | penyimpanan harian |
| Calculator | hitung sambil mengetik; hitungan lama bisa dipakai lagi | |
| Compass | pita arah dan waterpas | sensor |
| Memory | peta RAM 2 GB; ketuk pemilik untuk menyorot | |

## Settings

| Halaman | Isi |
|---|---|
| Cari | tombol kaca pembesar di kanan atas; ketik, lalu ketuk hasil untuk membuka halamannya. Daftar yang sama dipakai Cari semua |
| Halaman utama | kecerahan dan volume langsung ditarik; Wi-Fi, baterai, penyimpanan, memori; warna dan tema |
| Wi-Fi | nyala/mati, pindai, sambung, sandi untuk jaringan baru, lupakan jaringan |
| Bluetooth | nyala/mati, sambung dan putus, pasangkan baru |
| Display | kecerahan, tema, aksen, waktu layar mati, kunci rotasi |
| Sound | volume, getar, nada dering, nada alarm |
| Notifications | Focus, jam tenang, layar kunci, izin per app |
| Lock and PIN | pakai PIN, ganti PIN (ketik dua kali), jeda kunci, kunci sekarang |
| Gestures | penjelasan semua gerakan |
| Date and time | otomatis, 12/24 jam, zona waktu |
| Android apps | nyala/mati DockDroid, buka app |
| About | perangkat, update, backup, daya, ulangi setup |
| Lainnya | batas waktu layar, hemat RAM, clipboard |

## Yang belum ada

- Browser, mail, maps dan toko app tidak dibuat: lewat app Android di DockDroid.
- Mengubah isi file teks dari penampil.
- Lebih dari satu akun atau pengguna.

Pemetaan ke kode Rust: [09-peta-porting.md](09-peta-porting.md).
