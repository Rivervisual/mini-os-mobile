# 10. UI: ditulis HTML/CSS, dijalankan Rust

Catatan serah terima, 2026-12-25. Mulai sesi baru dari sini.

## Keputusan pemilik

- Developer (pemilik dan AI agent) menulis tampilan dalam HTML + CSS, tanpa JavaScript.
- Penerjemah mengubahnya jadi Rust saat build, di PC. HP tidak membaca HTML/CSS.
- Tanpa browser dan tanpa Blitz. Harus kokoh.
- Kemiripan dengan yang terlihat di browser adalah tujuan utama.
- Sudah dibahas: `taffy` (pustaka Rust) menghitung flex/grid di HP. Pemilik tidak perlu menulis kodenya.

## Sudah dibuktikan: `experiments/html2rust/`

Kartu dengan angka dan tombol (lihat README-nya). Posisi kotak sama dengan Edge (0,00 px),
perubahan CSS ikut terbawa, CSS tak didukung menghentikan build. Huruf beda tipis (<= 1 px).

Belum dibuktikan: animasi, GPU, sentuhan, daftar yang isinya berubah, ukuran layar lain, HP.

## Arsitektur usulan (belum dibuat)

```
crates/
  mini-view/         di HP: pohon kotak, taffy, gambar lewat UiPainter, sentuhan, animasi
  mini-view-build/   saat build: baca, periksa, hasilkan Rust
  os-ui/ui/          token.css + satu .html per layar
  os-ui/src/apps/    satu .rs logika per layar
experiments/         uji coba, boleh dibuang
```

Aturan:

1. Satu layar, satu pasang file (`timer.html` + `timer.rs`).
2. HTML hanya tampilan, Rust hanya logika. `data-text`, `data-tap`, `data-if`, `data-for`;
   gambar khas lewat tag sendiri, mis. `<kadar-level value>`.
3. Data dan aksi bertipe (`TimerData`, `TimerAksi`): lupa mengisi atau menangani = build gagal.
4. Warna, sudut, jarak hanya dari `token.css`.
5. CSS yang didukung ada daftarnya; tiap aturan punya uji benar dan salah. Di luar itu build gagal.
6. Logika tidak menggambar.
7. Tiap layar punya uji banding dengan browser.
8. Fitur CSS ditambah hanya bila sebuah layar memerlukan.

CSS tahap 1: pemilih tag/kelas/turunan/`:active`; flex, grid, absolute, ukuran, margin, padding,
gap; warna, `var()`, gradasi dua warna, border, border-radius, opacity; teks satu baris dengan
titik-titik. Animasi: `transition` dan `@keyframes` untuk opacity, translate, scale, warna.

## Animasi

Animasi di desain Kadar dibuat dengan JavaScript, jadi tidak ikut diterjemahkan: tulis ulang
sebagai CSS, atau di Rust (ikut jari, baris merapat). Turnstile sudah ada di
`crates/os-ui/src/mini/turnstile.rs`. Ide yang belum diuji: merekam gerak dari browser
(`getAnimations()`) menjadi data.

## Toolchain (beres, 2026-12-25)

Toolchain tetap `x86_64-pc-windows-gnu`, sekarang dengan linker bawaannya.
Sekali per PC: `sh tools/siapkan-toolchain.sh` (menyediakan `dlltool`).

- Penyebab lama: `.cargo/config.toml` menimpa linker (proc macro gagal di-link), dan
  `dlltool` bawaan butuh `as.exe` yang tidak ikut dikirim.
- `html5ever`, `cssparser`, dan proc macro kini bisa dibangun. Uji di `experiments/html2rust`
  masih memakai `roxmltree` dan pembaca CSS sendiri.
- Uji di PC: `cargo test -p mini-gfx -p mini-ui-kit -p os-ui`. `--workspace` gagal di Windows
  karena ada kode khusus Linux.

## Urutan kerja berikutnya

1. ~~Toolchain.~~ Selesai.
2. ~~Satu animasi pada kartu uji.~~ Selesai: bidang kadar, lihat bagian di bawah dan `11-aturan-dan-kriteria.md`.
3. ~~`mini-view` + `mini-view-build`.~~ Selesai, di `crates/`.
4. ~~Layar Timer lengkap~~ Selesai 2026-12-25, menunggu penilaian pemilik (desain: `design-preview/kadar.src.html`, aturan: `07-design-system-kadar.md`).
5. Pemilik menilai; baru layar lain (`09-peta-porting.md`).

## Temuan dari uji bidang kadar (2026-12-25), wajib dibawa ke `mini-view`

- Inter adalah font variabel. Browser mengatur sumbu `opsz` mengikuti ukuran huruf; `fontdue`
  tidak bisa. Uji memakai `swash`. OS yang sekarang masih `fontdue`.
- `letter-spacing` bukan nol mematikan `calt` dan `liga` di browser; Rust harus sama.
- Teks absolut tanpa lebar harus diukur (taffy `measure`), kalau tidak lebarnya 0.
- Belum ada: `font-variant-numeric: tabular-nums` (dipakai angka besar di mockup).

## Status Timer di OS (2026-12-25)

Kode: `os-ui/ui/timer.html` + `ui/token.css`, logika `os-ui/src/apps/timer.rs`,
sambungan ke OS `os-ui/src/mini/kadar.rs`. Uji: `cargo test -p os-ui` (sentuhan ujung ke ujung)
dan `python tools/uji_kadar.py` (K2 0,87% terhadap `kadar.html`, K6 1,1 ms di PC).

Belum: layar "Time is up" (masih notifikasi lama), tab Stopwatch dan Alarm masih tampilan lama,
warna mengikuti `UiTokens`, belum diuji di HP maupun jalur gambar GPU.

## Batasan yang tetap berlaku

- HP tidak disentuh tanpa izin baru. Nanti hanya `fastboot boot`, kabari sebelum restart;
  flash permanen butuh izin terpisah; `persist`, `aboot`, `sbl1`, `tz`, `rpm` tidak ditulis.
- Sesi lain juga bekerja di repo ini: cek `git status`, commit hanya file sendiri.
