# 11. Aturan kerja dan kriteria lulus

Berlaku untuk semua porting `design-preview/kadar.html` ke Rust. Ditetapkan 2026-12-25.

## Aturan

1. `kadar.html` dan panduannya final. Kalau Rust berbeda, Rust yang salah.
2. Satu layar: `nama.html` (tampilan, tanpa JavaScript) + `nama.rs` (logika). Logika tidak menggambar.
3. CSS atau tag yang tidak didukung menghentikan build.
4. Tidak ada data contoh di OS. Data contoh hanya boleh ada di uji.
5. Semua tombol di prototype dipasang, juga yang belum berfungsi (keputusan pengguna, 2026-12-26). Backend menyusul.
   Tombol tanpa backend memanggil `MiniOs::belum(nama)`, jadi sisa pekerjaan bisa dicari dengan `grep 'belum('`.
6. Semua diuji di PC tanpa jendela (headless). HP tidak disentuh tanpa izin baru.
7. Angka kriteria tidak diubah supaya uji lulus. Kalau gagal, ditulis gagal.

## Kriteria lulus per layar

Ukuran dalam piksel logis (layar 360x640).

| No | Yang diuji | Lulus bila |
|---|---|---|
| K1 | Posisi dan ukuran kotak, dibanding Edge | selisih <= 0,5 px |
| K2 | Gambar, dibanding Edge | piksel yang beda jauh (> 64 dari 255 di salah satu warna) <= 1% |
| K3 | Sentuhan dan logika, dibanding `kadar.html` asli | tarikan yang sama menghasilkan nilai yang sama |
| K4 | Animasi, dibanding Edge | garis isi pada 0, 25, 50, 75, 100% waktu selisih <= 1 px |
| K5 | Data | tersimpan dan terbaca lagi setelah proses dimatikan |
| K6 | Kecepatan di PC | satu frame 720x1280 <= 16 ms (build release) |
| K7 | Build | CSS tak didukung menghentikan build, dengan nama berkas dan baris |

K6 di PC bukan bukti mulus di HP. Itu baru diukur di HP, setelah ada izin.
K5 tidak berlaku untuk layar tanpa data.

Sebuah layar **selesai** bila semua kriteria yang berlaku lulus dan pemilik sudah menilainya.
