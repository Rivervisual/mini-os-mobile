# Design system: Kadar

Bahasa desain Mini OS. Acuan visual dan geraknya: [kadar.html](../design-preview/kadar.html) (buka di browser, semua layar interaktif).
Sumbernya `design-preview/kadar.src.html`; setelah mengubahnya jalankan `python design-preview/build-kadar.py`, yang mengambil ikon asli dari `mini-ui-kit`.

Status 2026-12-24: layar dan komponen lengkap di HTML, **belum diport ke Rust**. Katalog komponen ada di bagian bawah halaman itu (tautan "Katalog komponen").

Versi yang enak dibaca: [panduan.html](../design-preview/panduan.html), dirakit dari dokumen ini.

Sesuatu dianggap bagian dari Kadar kalau ada di katalog **dan** di dokumen ini. Kalau butuh komponen baru, tambahkan ke keduanya dulu.

## Aturan

1. **Aksen berarti kadar.** Warna aksen hanya dipakai untuk nilai (seberapa penuh, jauh, sibuk) dan aksi utama. Tidak pernah untuk hiasan.
2. **Satu app, satu alat.** Tiap app punya satu komponen besar yang khas, bukan daftar kartu dan tombol.
3. **Tile adalah app yang sama dalam ukuran kecil.** Tile menggambar data yang sama dengan layarnya.
4. **Tarik nilainya langsung.** Kalau sebuah nilai bisa diubah, bidangnya sendiri yang ditarik.
5. **Penuh berarti bisa ditarik, redup berarti keterangan.** Kepekatan 100 untuk nilai aktif, 34 untuk informasi.
6. **Aksi di bawah, dekat jempol.** Kembali lewat geser tepi, Start lewat pill. Tidak ada tombol Back/Start di dek.
7. **Data jujur.** Tanpa data, tampilkan keadaan kosong. Jangan isi dengan angka contoh.

## Token

Ukuran dalam piksel perangkat (720x1280). Di HTML nilainya setengah.

| Token | Nilai |
|---|---|
| Warna dasar, kartu, teks, aksen | tetap memakai `UiTokens` di `mini-ui-kit/src/tokens.rs` |
| Kepekatan aksen (campuran aksen ke `base_bg`) | 8, 14 kosong; 34 keterangan; 58, 82 bertingkat; 100 aktif |
| Warna teks di atas aksen | lihat [Warna dan kontras](#warna-dan-kontras) |
| Radius | petak dan lintasan 14, tombol dek dan panel 28, sel 1/5 sisi |
| Celah | petak dan lintasan 8, tile dan dek 12, sel 6 |
| Tepi | isi 20, judul 40 |
| Dek | tinggi 112, jarak dari bawah 60 |
| Huruf | Inter Regular saja |
| Angka utama | 176 sampai 456, rapat (sekitar -5%) |
| Judul / isi / keterangan | 40 / 32 / 24 |

Warna di luar tema hanya ada di foto dan pilihan aksen.

## Komponen

| Nama | Arti | Dipakai di |
|---|---|---|
| Kadar (`level`) | bidang setinggi nilai, teks terbalik warna di garis isi | Timer, Water, Lock, Panel cepat |
| Lintasan (`track`) | baris terisi mendatar | Tasks, All apps, Wi-Fi, Files daftar, antrean Music |
| Petak (`blocks`) | luas = ukuran | Files, Notes, People, Photos |
| Sel (`cells`) | satu kotak = satu satuan tetap | Memory |
| Sisir (`comb`) | batang menurut waktu | Photos, Stopwatch, gelombang Music dan panggilan, cahaya Camera |
| Lengkung (`curve`) | nilai halus sepanjang waktu | Weather, Battery |
| Angka (`numeral`) | satu angka raksasa per layar | hampir semua |
| Dek (`deck`) | aksi dan tab di bawah | semua |

## Komponen dasar

Ukuran dalam piksel perangkat. Semua ada di katalog HTML dengan keadaannya.

| Komponen | Ukuran | Keadaan dan aturan |
|---|---|---|
| Tombol | tinggi 112, radius 28 | utama (aksen), biasa (kartu), terpilih (warna teks), mati (alas kartu, tulisan `fg_ter`), ditekan (lebih terang) |
| Tahan untuk hapus | sama dengan tombol | teks merah; terisi selama 800 ms, lepas sebelum penuh = batal. Dipakai untuk semua yang tidak bisa dibatalkan |
| Saklar | baris 112 | hidup = terisi penuh; selalu dengan kata On/Off |
| Pilihan satu | baris 112 | terpilih = terisi penuh dan centang |
| Pilihan banyak | baris 112 | kotak 40 di kanan |
| Slider | baris 112 | pekat penuh, ditarik mendatar, nilai tertulis |
| Kolom teks | tinggi 128 | label, isi, garis bawah = panjang tulisan; galat: bingkai merah dan kalimat menggantikan label |
| Baris daftar | tinggi 112 | untuk hal tanpa kadar |
| Lembar dan dialog | dari bawah, radius atas 40, latar gelap 50% | paling banyak dua tombol sejajar; ketuk latar = batal |
| Permintaan izin | lembar | ikon di atas judul; tiga tombol: selama dibuka, sekali ini, tolak |
| Menu tekan lama | lebar 416, baris 96 | menempel di baris yang ditahan, baris itu tetap terang |
| Toast | tinggi 96, di atas dek | 5 detik; isinya surut; boleh satu aksi (Undo) |
| Keadaan layar | ikon 192 atau petak berkedip | judul, satu kalimat apa yang bisa dilakukan, aksi di dek; ikon dan teks rata tengah |

Alas: baris kontrol dan menu (saklar, pilihan satu dan banyak, slider, kolom teks, baris daftar) selalu beralas `card`, supaya kelihatan bisa diketuk dan sampai mana. Lintasan data (Tasks, All apps, Wi-Fi) tanpa alas, karena isiannya adalah nilainya. Menu tekan lama sudah berada di kartu, jadi barisnya polos. Toast dan kartu melayang wajib beralas, karena melayang di atas isi lain.

Setiap tile harus bisa dibaca, bukan hanya digambar: menjawab satu pertanyaan dengan kata atau angka (berapa memori kosong, acara berikutnya, siapa yang tidak terjawab). Grafik tanpa nama atau angka tidak dipakai; ukuran lebih besar menambah baris bernama.

Jarak dalam tile: teks berjarak 12 dari tepi (1×1: 8), nama app 10 dari bawah. Baris berisi nama di dalam tile: kotaknya 8 dari tepi atas dan samping, teksnya sejajar 12 dengan nama app. Teks panjang dipotong dengan titik-titik, tidak boleh melewati tile.

Ukuran tile: 1×1 ikon atau satu angka; 2×1 angka dan nama; 2×2 alatnya; 4×2 alat dan rincian. Sama dengan `TileSize` di `mini/state.rs`. Mode edit memakai tile dan posisi yang sama dengan Start; hanya tile terpilih diberi garis, tombol lepas, dan tombol ukuran.

## Tata letak

Semua angka dalam piksel perangkat pada lebar 720.

| Zona | Dari y | Sampai y | Isi |
|---|---|---|---|
| Status bar | 0 | 48 | jam dan indikator |
| Judul | 48 | 192 | judul di y 76, keterangan di bawahnya |
| Isi | 192 | 1084 | daftar, petak, atau alat app; boleh digulir. Dengan kepala angka besar mulai di 304 |
| Celah | 1084 | 1108 | selalu kosong |
| Dek | 1108 | 1220 | aksi |
| Gestur | 1220 | 1280 | pill; tidak diisi apa pun |

| Garis | Posisi x | Untuk |
|---|---|---|
| Margin | 24 dan 696 | tepi semua wadah: baris, petak, tombol, lembar, toast, kartu melayang |
| Garis teks | 48 dan 672 | judul, keterangan, angka besar, dan tulisan di dalam wadah |

| Jarak | Dipakai untuk |
|---|---|
| 8 | antar baris daftar, petak, sel, dan kolom teks |
| 12 | antar tile, antar tombol, antar dua tingkat dek |
| 16 | isi di dalam kotak kecil (lebar di bawah 180); atas dan bawah label kelompok |
| 24 | margin layar, isi di dalam wadah, ikon ke tulisan, angka besar ke teksnya, angka ke daftar, toast ke dek, isi ke dek |
| 48 | garis teks dari tepi layar |

| Tinggi | Benda |
|---|---|
| 80 | bilah putaran (lap) Stopwatch, tidak bisa diketuk |
| 88 | sasaran sentuh terkecil: tombol pasang dan ubah ukuran di Edit Start, tombol keyboard |
| 96 | baris ringkas (All apps), baris menu tekan lama, toast |
| 112 | baris baku, tombol, dek, tab |
| 128 | baris dua tulisan yang padat isi, kolom teks, kartu melayang |
| 192 | baris yang ditarik sampai penuh (Power) |
| 224 | baris satu hari di Alarm |

| Ikon | Dipakai untuk |
|---|---|
| 32 | status bar, penanda kecil |
| 40 | di dalam petak dan tile sempit |
| 48 | baku: baris dan tombol |
| 64 | tile besar, aksi panggilan |
| 80 | ikon di atas pertanyaan izin |
| 144 | cuaca |
| 192 | keadaan layar |

| Turunan | Nilai | Asalnya |
|---|---|---|
| Status bar ke judul, keterangan ke isi | 28 | blok judul diletakkan di tengah zona judul setinggi 144 |
| Isi di bawah kepala angka besar | y 304 | angka 208 mulai di y 72, lalu 24 |

- Teks lepas (tanpa wadah) menempel di garis teks. Teks di dalam wadah berjarak 24 dari tepi wadahnya, sehingga jatuh di garis yang sama.
- Angka besar digeser 0,05 dari ukuran hurufnya ke kiri, supaya tintanya, bukan kotaknya, jatuh di garis teks.
- Angka besar berketerangan memakai satu susunan: angka, jarak 24, lalu dua baris teks. Posisinya tidak dihitung per layar.
- Kepala berangka besar lebih tinggi daripada judul biasa: isi mulai di y 304, bukan 192.
- Daftar yang digulir berhenti 24 di atas dek. Tanpa dek, ia berhenti di atas zona gestur.
- Dua tingkat dek berjarak 12.
- Sasaran sentuh minimal 88 × 88. Aksi utama selalu di dek. Tidak ada tombol Back atau Start di dek.
- Di atas app Android, status bar dan zona gestur berupa pita padat `base`; isi app di antaranya.

| Pengecualian | Alasan |
|---|---|
| Visual memenuhi lebar: grafik, gelombang, sisir, papan angka, foto, bidang kadar, baris hari di alarm | lebarnya sendiri adalah nilainya, atau butuh sasaran selebar mungkin |
| Keyboard memakai margin 10 dan celah 10 | sepuluh tombol harus muat sebaris |
| Tombol keyboard (sekitar 60 × 88) dan saran kata (tinggi 76) | sama |
| Menu tekan lama menempel ke baris asalnya, bukan ke margin | menunjukkan asalnya |
| Tombol Back di setup awal | pengguna baru belum tahu geser tepi |

## Gestur

Angka dalam piksel perangkat.

| Gestur | Hasil |
|---|---|
| Tarik turun dari status bar, > 60 | Panel cepat |
| Pill: ketuk atau geser naik > 36 | Start |
| Pill: tahan 340 ms | Task View |
| Pill: geser kiri > 42 | Panel cepat |
| Pill: geser kanan > 42 | Cari semua |
| Pill: tarik turun > 24 | Jangkauan satu tangan |
| Tepi kiri atau kanan (lebar 34), tarik > 54 | Kembali |
| Chevron di kiri atas | Kembali. Hanya di sub-halaman, halaman detail, atau app yang dibuka dari app lain. Tidak di halaman pertama app, dan tidak di layar yang sudah punya Cancel, Done, atau tutup |
| Lock: geser naik > 110 | Buka |
| Start: geser kiri > 86 | All apps |
| Start di posisi teratas: tarik turun > 70: ikon cari turun mengikuti jari, penuh lalu lepas | Cari semua |
| Tahan tile 520 ms | Edit Start |
| Geser naik atau turun di tile bertumpuk | Ganti isi tumpukan |
| Tahan file atau folder | Mulai memilih |
| Tahan baris app 550 ms | Menu |
| Tahan tombol hapus 800 ms | Jalankan |

Kalau bentrok, yang menang: status bar, pill, tepi, lembar yang terbuka, baru isi app. Karena itu lintasan yang bisa ditarik tidak boleh mulai di zona tepi. Alarm berdering, Timer habis, dan PIN tidak bisa ditutup lewat tepi atau pill.

## Warna dan kontras

Warna teks di atas campuran aksen, menurut kepekatan:

| Kepekatan | Tema gelap | Tema terang |
|---|---|---|
| sampai 70 | `fg` | `fg` |
| di atas 70 sampai 90 | `on_accent` | `fg` |
| di atas 90 | `on_accent` | `on_accent` |

Di HTML ini dijalankan oleh `tint()`. Untuk rona aksen pilihan sendiri, pilih `fg` atau `on_accent` yang kontrasnya lebih tinggi.

Kontras terukur (WCAG, lima aksen): tema terang kepekatan 58 dengan teks putih hanya 2,3 sampai 2,6, sedangkan dengan `fg` 6,6 sampai 7,4. Aksen penuh tema terang dengan teks putih 4,5 sampai 5,4.

- Teks minimal 4,5 terhadap latarnya. Ikon dan garis minimal 3.
- Tema terang: teks di atas aksen **tidak boleh dipudarkan**. Pada 72% sampai 75% kontrasnya turun ke 3,1 sampai 3,7. Tema gelap boleh (4,9 ke atas).
- Teks yang melintasi garis isi digambar dua kali, masing-masing dengan warna untuk latarnya sendiri.
- Dua pasangan masih sedikit di bawah batas: aksen biru tema gelap pada kepekatan 58 (4,3) dan aksen Forest tema terang pada kepekatan 82 (4,4), keduanya dengan teks `fg`. Jangan taruh teks kecil di situ.
- `fg_ter` hanya untuk petunjuk dan hiasan (3,6 sampai 4,5), bukan untuk informasi.
- Warna tidak boleh jadi satu-satunya tanda: sertakan kata, centang, atau bentuk.
- Merah hanya untuk hapus dan galat (`#ff8a80` gelap, `#b3261e` terang).

## Teks

- UI berbahasa Inggris (diputuskan 2026-12-24). Dokumen dan keterangan desain boleh Indonesia.
- Huruf kapital hanya di awal kalimat. Judul dan tombol tanpa titik.
- Tombol memakai kata kerja ("Save", "Allow camera"), bukan "OK" kalau ada kata yang lebih jelas.
- Judul dialog berupa pertanyaan ("Delete this note?"), isinya akibat.
- Galat: apa yang terjadi, lalu apa yang bisa dilakukan. Tanpa kode galat.
- Jam mengikuti pilihan 24 atau 12 jam. Tanggal "Thursday, December 24". Satuan dipisah spasi ("184 MB").
- Data lama selalu disebut umurnya ("from 3 hours ago").

## Kapan tidak memakai kadar

Kalau tidak ada nilai yang bisa diukur, jangan mengarang isi: pakai baris daftar, tombol, atau angka saja. Aksen tetap boleh untuk satu aksi utama. Nilai yang tidak diketahui tampil tanpa isi dengan tanda "—".

## Ukuran layar lain

Belum diuji; HTML hanya 720 × 1280. Aturannya:

- Semua ukuran dikalikan `lebar / 720`; jangan memakai koordinat tetap.
- Judul menempel di atas, dek menempel di bawah, isi di tengah yang meregang atau digulir.
- Grid tile tetap 4 kolom. Angka raksasa mengikuti lebar.

## Checklist layar baru

1. Aksen hanya untuk nilai dan satu aksi utama.
2. Hanya memakai komponen dari katalog.
3. Ada keadaan kosong, memuat, dan gagal (kalau datanya bisa begitu).
4. Aksi di dek; sasaran sentuh minimal 88.
5. Tidak bentrok dengan zona tepi, status bar, dan pill.
6. Yang menghapus: tahan, atau bisa di-Undo.
7. Terbaca di tema gelap dan terang, minimal dengan dua aksen.
8. Data asli atau keadaan jujur; tidak ada angka contoh di OS.

## Belum diputuskan

- **Wallpaper dan gaya tile Mica/Solid:** ada di OS sekarang, tidak dipakai Kadar. Dibuang atau dipertahankan?
- **Aksen rona sendiri dan High contrast:** ada di OS, belum digambar di Kadar.

## Beda dengan perilaku OS sekarang

Perlu diubah saat port: dialog hapus memakai tombol biasa (desain: tahan), izin dua pilihan (desain: tiga, "Only this time" butuh logika baru), tekan lama belum untuk hapus.

## Pola di dalam app

Berlaku untuk semua app. App baru memakai pola ini, tidak membuat caranya sendiri.

| Keperluan | Pola |
|---|---|
| Membuka sesuatu | ketuk sekali |
| Memilih | tekan lama, lalu ketuk untuk menambah. Judul menjadi jumlah yang dipilih, tombol bawah menjadi tindakannya, dan ada tombol tutup |
| Memindah atau menyalin | pilih, pergi ke tujuan, lalu "Paste here". Tombol Cancel tetap ada sampai selesai |
| Menghapus | masuk Trash kalau bisa dipulihkan, dengan Urungkan. Yang tidak bisa dipulihkan harus ditahan |
| Tahu posisi di dalam folder | deretan path di bawah judul, tiap bagiannya bisa diketuk |
| Daftar orang atau benda | daftar atau petak, cari di atas daftar, tekan lama untuk menu, favorit di halaman detail |
| Mengisi data | satu layar isian dengan keyboard, tombol selesai menyebut tindakannya |

## Start, tile, dan panel

| Bagian | Aturan |
|---|---|
| Tile | menjawab satu pertanyaan dengan kata atau angka, di semua ukuran |
| Tile hidup | isinya berganti bergiliran, satu tile tiap 2,8 detik |
| Ukuran 1×1 | ikon atau satu angka, tanpa nama kalau angkanya sudah jelas |
| Ukuran 2×1 | satu angka atau baris utama, dengan nama atau keterangan |
| Ukuran 2×2 | alatnya dalam bentuk kecil |
| Ukuran 4×2 | alat dan rinciannya |
| Jarak dalam tile | teks 12 dari tepi (1×1: 8), nama app 10 dari bawah, dalam piksel desain |
| Bentuk khas | tiap app punya gambarnya sendiri: Memory kotak 16 MB; Weather tirai hujan per jam; Phone gelembung sebesar lama bicara, tak terjawab bercincin putus-putus; Contacts mosaik kotak seperti People di Windows Phone, makin terang makin sering; Camera jendela bidik dengan tombol rana, bukan foto; Photos foto penuh yang bergantian seperti di Windows Phone |
| Gerak di dalam tile | tetes hujan jatuh terus (1,4 detik), hanya saat hujan; mati saat "Kurangi animasi". Foto di tile Photos membesar pelan lalu terdorong foto berikutnya tiap 4 detik. Di HP perlu diukur pengaruhnya ke baterai |
| Tumpukan | di mode edit, lepas tile di tengah tile berukuran sama. Geser naik atau turun untuk berganti; Unstack untuk memisah |
| Mode edit | tile dan posisinya sama dengan Start |
| Cari dari Start | tarik turun di posisi teratas |
| Panel cepat | satu layar bersama notifikasi; tarik lagi untuk semua tombol |
| Atur panel | tambah, buang, dan pindahkan tombol; paling sedikit 4, paling banyak 12 |

## Gerak

**Aturan pertama: tanya dulu apa yang berubah, baru pilih gerak.** Halaman hanya berputar kalau pengguna benar-benar pindah tempat.

| Yang berubah | Contoh | Gerak | Judul dan tombol bawah |
|---|---|---|---|
| Tempat: layar jenis lain | buka app, penampil file, editor, halaman setting | turnstile | ikut berputar |
| Isi: layar yang sama, data lain | masuk atau naik folder, Trash, Large files | hanya isinya: tumbuh dari yang diketuk (240), naik dari 108% (200) | diam, judul pudar masuk |
| Tab yang bersebelahan | Dial, Favorit, Riwayat | isi bergeser 40 ke arah tab (200) | diam |
| Keadaan: layar yang sama, mode lain | memilih, menempel, mengurutkan, menambah, menghapus | yang berubah bergeser ke tempat barunya; tidak ada gerak halaman | diam |
| Sesuatu di atas layar | lembar, menu, toast, keyboard | datang dari arah jari, pergi ke arah yang sama | diam |

Cara cepat memutuskan: **kalau judul dan tombol bawah masih dari jenis yang sama, jangan putar halamannya.**

### Interaksi mikro

Tiap sentuhan harus dijawab. Ini yang wajib ada di semua app:

| Saat | Jawaban | Status di HTML |
|---|---|---|
| Tombol ditekan | lebih terang | ada |
| Tile ditekan | miring ke arah jari, 120 ms | ada |
| Tombol keyboard ditekan | terisi aksen, huruf membesar di atasnya | ada |
| Tindakan yang tidak bisa dibatalkan | tahan, terisi penuh dalam 800 ms | ada |
| Nilai berubah | bidang dan angka bergerak, 240 ms | ada |
| Sesuatu dihapus atau dipindah | toast dengan Urungkan | ada |
| Tindakan ditolak | toast menyebut alasannya; PIN salah bergoyang | ada |
| Getar | saat tekan lama berhasil, tahan penuh, dan PIN salah | belum, menunggu motor getar di OS |

Gerak mikro paling lama 260 ms (kecuali tahan 800 ms), tidak pernah menahan sentuhan berikutnya, dan mati saat "Kurangi animasi" aktif.

Kurva semua gerak, kecuali yang disebut lain: `cubic-bezier(.1,.9,.2,1)`.

Empat aturan menentukan gerak apa pun yang dipakai:

1. **Berputar** berarti pindah halaman. Maju berputar ke kiri, mundur ke kanan (turnstile).
2. **Kartu** hanya untuk Task View: layar mengecil jadi kartu, kartu membesar jadi app.
3. **Geser** berarti tujuannya bersebelahan.
4. **Lapisan** datang dari arah jari dan pergi ke arah yang sama.

| Dari → ke | Gerak | Durasi |
|---|---|---|
| Start → app (ketuk tile) | tile berputar keluar, app berayun masuk | tile 260 (jeda sampai 140, yang diketuk 160); app 280 mulai di 230 |
| App → Start | app berayun keluar, tile berputar masuk | 210; tile 300 mulai di 60, berselang 18 |
| Daftar, pencarian, notifikasi → halaman | halaman lama berputar keluar, yang baru menyusul | 150; baru 280 mulai di 60 |
| Mundur di dalam app | putaran terbalik | 210; baru 280 mulai di 60 |
| App → Task View | layar mengecil ke tempat kartunya | 300 |
| Task View → app | kartu membesar memenuhi layar | 300 |
| Start → Task View | muncul dari 112% | 280 |
| Start ↔ All apps | geser penuh | 320 |
| Ganti tab | isi bergeser 40 ke arah tab | 200 |
| Langkah setup | geser penuh | 320 |
| Lock → Start, PIN benar, setup selesai | layar kunci terangkat | 360 |
| Panel cepat | turun utuh dari atas seperti tirai; tutup naik | 320; 240 |
| Panel: semua tombol ↔ notifikasi | tombol yang sama bergeser tanpa diskalakan; kecerahan dan suara tumbuh dari atas; sisanya muncul berurutan, selang 30 | 320 |
| Cari | turun dari atas; tutup naik | 300; 200 |
| Alarm berdering, timer habis | naik dari bawah | 360 |
| Alarm atau timer dimatikan | terlempar ke atas | 260 |
| Mati, mulai ulang, nyala | meredup ke hitam lalu muncul | 600 |
| Start ↔ mode edit | mundur sedikit sambil pudar | 220 |
| Membuka app Android yang belum berjalan | layar tunggu DockDroid, lalu app | 1800 (contoh; aslinya selama app siap) |
| Menyala | kotak mengisi, lalu layar kunci | 2400 (contoh) |

| Di atas layar | Durasi | Catatan |
|---|---|---|
| Task View: geser kartu | 340 ms | |
| Task View: tutup kartu | 260 ms | terbang ke atas, berselang 40; kartu lain merapat 380; ruas RAM mengempis 520 |
| Notifikasi: Clear all | 240 ms | baris surut berselang 40, lalu pudar 160 |
| Kartu melayang | masuk 320, tampil 5 s, keluar 200 | isinya surut lurus selama tampil |
| Toast | masuk 260, tampil 5 s, pudar 200 | sama |
| Keyboard, lembar | masuk 300, keluar 200 | keluar meluncur ke bawah, latar gelap ikut pudar |
| Menu tekan lama | masuk 300, keluar 140 | mengecil sambil pudar |
| Volume | masuk 220, tampil 2 s | di sisi tombol fisik, bisa ditarik |
| Baris dibuang atau masuk | 180 pergi, 260 merapat | berlaku juga untuk tile yang disusun |
| Nilai diubah dengan ketuk | 240 ms | bidang dan angka |
| Tile ditekan | 120 ms | miring ke arah sentuhan, paling jauh 6 derajat |
| Tahan untuk hapus | 800 ms | lurus |
| PIN salah | 260 ms | goyang mendatar |
| Kilatan rana Camera | 260 ms | |

- Saat app ditutup, tile tidak diam di belakang app. Ini berbeda dari `turnstile.rs`, yang perlu disamakan saat dipindah ke Rust.
- Selama ditarik, isi mengikuti jari tanpa jeda. Ini berlaku juga untuk pindah layar: geser tepi, pill, tarik dari atas, geser Start, dan angkat layar kunci.
- Geseran pindah layar diteruskan kalau sudah lewat 30% atau dilepas dengan cepat; selain itu kembali dalam 220 ms dan tidak ada yang berubah.
- Gulir meneruskan lajunya setelah dilepas, melar 35% di ujung, lalu kembali.
- Gerak berulang hanya untuk cairan (Water, Lock saat mengisi daya), alarm berdering (500 ms), dan petak memuat (1100 ms). Selain itu layar diam supaya hemat baterai.
- Buka dan tutup app memakai **turnstile WP7, diputuskan pengguna 2026-12-24.** Tile tidak membesar menjadi app.
- Gerak dimatikan kalau pengguna memilih kurangi animasi.

## Permukaan harian

| Layar | Kadarnya | Yang perlu diketahui saat port |
|---|---|---|
| Keyboard | tinggi isi tombol = peluang huruf itu berikutnya; lebar saran = peluang kata; garis di spasi = letak kursor | tata letak sama dengan `mini/keyboard.rs`. Baru: daftar kata, baris saran, geser spasi, tarik turun untuk menutup. Daftar kata di HTML hanya contoh; kolom sandi tidak boleh memberi saran atau menyimpan kata |
| Task View | genangan kartu = RAM app, penuh = 1 GB; bilah = seluruh RAM 2 GB | RAM hanya bisa diukur untuk app Android (proses sendiri). App bawaan hidup di proses Mini OS, jadi ditulis "Built in" |
| Notifikasi | panjang isi = seberapa baru, kosong setelah 12 jam | tidak ada yang terhapus sendiri; tarik ke kiri untuk membuang. Notifikasi app Android masih butuh jembatan di container |
| Kartu melayang | isi = sisa waktu tampil | kode sekarang 4 detik (`HEADS_UP`), desain 5 detik |

## Momen sistem

| Layar | Kadarnya | Saat port |
|---|---|---|
| Alarm berdering, Timer habis | geser naik mengisi layar; 95% lalu lepas = berhenti | tepi dan pill tidak boleh mematikan |
| PIN | tiap angka menaikkan isi | PIN contoh di HTML bukan PIN perangkat |
| Menu daya | baris ditarik sampai penuh | ketuk saja tidak menjalankan apa pun |
| Setup pertama | lima ruas kemajuan | bahasa, warna, Wi-Fi, PIN |

## Alat sistem

Cari semua, Batas waktu layar, Hemat RAM, Riwayat clipboard, Screenshot, Backup, Update OS.
Semuanya butuh logika baru di OS; data di HTML hanya contoh (termasuk nomor versi update).

## Menunggu hardware

Messages (modem), Recorder (audio), Compass (sensor). Desain sudah ada; di OS tidak ditampilkan sebelum hardware-nya jalan.

## Memetakan ke Rust

| Kebutuhan | Yang sudah ada | Yang perlu dibuat |
|---|---|---|
| Kotak, radius, transparansi, ikon | `UiPainter` | - |
| Kadar dan lintasan (teks terpotong di garis isi) | GPU: `DrawList::layer` + `quad` dengan `part` sebagian. CPU: `composite_region_clipped` (potong vertikal) | satu operasi potong di `UiPainter`, termasuk potong mendatar |
| Garis gelombang dan lengkung | kolom `fill_rect` selebar 2 sampai 4 px | fungsi `draw_columns` |
| Angka raksasa rapat | `draw_text` | jarak huruf (tracking). Atlas aman: glyph di atas 128 px memakai tekstur sendiri (`pack()` di `compositor/scene.c`) |
| Petak | - | fungsi tata letak `treemap` (murni hitungan, mudah dites) |
| Campuran aksen | - | `UiTokens::tint(persen)` |

Acuan di kode: gestur di `mini/gestures.rs`; turnstile di `mini/turnstile.rs`; lembar dan menu memakai `Spring::snappy`; tahan untuk hapus belum ada di OS.

## Urutan port

1. `tint`, potong, tracking, `level`: port **Timer** dan ukur frame di HP. Ini penentu apakah gaya ini mulus.
2. `track`: Tasks, Settings, All apps.
3. `treemap`: Files, Notes.
4. `cells`, `columns`: Memory, Calendar, Water.
5. Start dengan tile hidup, Lock, Panel cepat.

Menunggu hardware: Weather (layanan cuaca), Music (audio), Camera (kamera), Phone dan panggilan (modem). Desainnya siap, tapi di OS tetap tampil keadaan kosong sampai datanya nyata.
