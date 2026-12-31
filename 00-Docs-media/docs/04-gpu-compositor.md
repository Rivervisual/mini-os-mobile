# Perombakan: compositor GPU berlapis

> Catatan sejarah. Susunan yang berlaku sekarang: [architecture.md](architecture.md).

Ditulis 23 Desember 2026. Menggantikan cara "rekam ulang seluruh layar tiap frame".

## Masalah

`os-ui` masih berpikir seperti penggambar CPU: tiap perubahan, seluruh layar disusun ulang, dikirim,
lalu thread UI diam menunggu GPU dan refresh layar. GPU hanya mewarnai piksel.
Diukur di Redmi 3S: GPU menggambar Home saja 13,1 ms; frame saat dipakai 21–27 ms; sentakan 150–185 ms.
Batas 60 fps adalah 16,7 ms.

## Arsitektur tujuan

```
os-ui (logika, tata letak)          mini-compositor (proses GPU)
  lapisan: Home, bar, tirai  ──►      menyimpan isi tiap lapisan sebagai tekstur
  kirim HANYA isi yang berubah        menyusun lapisan tiap vsync
  dan perintah gerak          ──►      menjalankan animasi sendiri
                                      bidang app Android di bawah (panel mencampur)
```

- **Lapisan tetap.** Isi digambar sekali; geser, zoom, turnstile, dan pudar hanya mengubah posisi.
- **Animasi di compositor.** `os-ui` mengirim "dari, ke, lama, kurva"; gerak tetap 60 fps walau
  thread UI sibuk. Saat jari menempel, yang dikirim hanya posisi.
- **Tidak saling menunggu.** CPU menyiapkan frame berikutnya selagi GPU menggambar.
- **Satu atlas** untuk huruf dan ikon, sehingga gambar digabung.
- Ukuran layar dan jalur panel berada di backend yang bisa diganti per HP.

## Tahapan

Tiap tahap diukur di HP. Gagal mencapai target berarti berhenti dan dilaporkan.

| Tahap | Isi | Lulus bila |
|---|---|---|
| 0 | Catat waktu susun, gambar GPU, dan tunggu panel secara terpisah | angka tiap bagian ada di log |
| 1 | Perbaiki backend: bersihkan buffer di awal frame, atlas huruf, latar aurora di-cache, dua frame berjalan bersamaan | Home diam < 8 ms GPU |
| 2 | Protokol lapisan; Home dan All apps jadi lapisan tetap | gulir 60 fps, tanpa frame > 33 ms |
| 3 | Animasi (geser, turnstile, buka-tutup app) pindah ke compositor | animasi 60 fps |
| 4 | Tirai, Task View, keyboard | tirai di atas app 60 fps |
| 5 | Buang kode mati (`gpu_client.rs`, `render_backend.rs`, `os-gpu-helper`), `probe.c` menjadi `mini-compositor`, ukuran layar tidak ditulis mati | build dan tes lulus |

Tampilan tidak berubah. Cadangan CPU tetap ada hanya untuk keadaan GPU mati.
Flash sesudah tahap yang lulus dan dicoba langsung oleh pemakai.

## Hasil terukur (24 Des, stress test, Redmi 3S)

| | Rata-rata frame | Terburuk yang umum |
|---|---|---|
| Sebelum tahap 1 | 22–27 ms | 33–40 ms |
| Sesudah tahap 1 (bersihkan buffer, cache aurora, tiga buffer) | 15–19 ms | 21–24 ms |
| Sesudah layar dasar jadi lapisan tetap (tahap 2) | 14,8–15,7 ms | 16,3–18 ms, sekali 53 ms |

CPU menyusun frame 0,5–0,8 ms. Karena itu memindahkan animasi ke compositor (tahap 3) tidak
menambah fps; gunanya hanya menjaga gerak bila thread UI tersendat.

Belum dikerjakan: isi gulir sebagai lapisan tinggi (bagian tahap 2), atlas huruf.
