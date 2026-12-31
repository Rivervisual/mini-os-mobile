# Checklist UI Library MINI OS

Status: ✅ ada di `mini-ui-kit` · 🟡 ada, tapi sengaja di shell (`os-ui`), alasannya ditulis per baris · ❌ belum ada
Prioritas: **P1** wajib untuk dipakai harian · **P2** dibutuhkan app bawaan · **P3** pelengkap

## 1. Fondasi
| Item | Status | Prioritas |
|---|---|---|
| Token warna, tema gelap/terang, accent | ✅ | |
| Tipografi, spacing, radius | ✅ | |
| Ikon | ✅ | |
| Spring dan animasi dasar | ✅ | |
| Turnstile dan transisi layar | 🟡 tetap di shell: bekerja pada piksel layar penuh di 8 core | P3 |
| State komponen: ditekan, nonaktif, fokus | ✅ | P1 |
| Ripple/umpan balik sentuh yang seragam | ✅ lapisan tekan | P2 |
| Skala ukuran teks (aksesibilitas) | ✅ Settings > Display | P2 |
| Layout otomatis (baris/kolom/grid) | ✅ | P2 |
| Teks multi-baris dan elipsis | ✅ | P2 |

## 2. Aksi
| Item | Status | Prioritas |
|---|---|---|
| Tombol biasa dan accent, swatch | ✅ | |
| Tombol ikon | ✅ | P1 |
| Tombol teks (tanpa bingkai) | ✅ | P2 |
| Floating action button | ✅ (dipakai di fase 7) | P3 |

## 3. Input teks
| Item | Status | Prioritas |
|---|---|---|
| Kotak input, kotak pencarian | ✅ | |
| Keyboard layar, keypad | 🟡 keyboard tetap di shell (tata letak dan state OS) · ✅ keypad | P2 |
| Kursor yang bisa dipindah, pilih teks | ✅ ketuk, seret, tahan untuk pilih kata | P1 |
| Salin / potong / tempel (clipboard) | ✅ di dalam shell; belum tersambung ke app Android | P1 |
| Input sandi dengan tombol tampilkan | ✅ | P2 |
| Pesan salah di bawah input | ✅ | P2 |
| Area teks multi-baris | ✅ dipakai app Notes | P2 |
| Saran kata / autocorrect | ✅ saran sederhana di Notes; tanpa koreksi otomatis | P3 |

## 4. Pemilihan
| Item | Status | Prioritas |
|---|---|---|
| Switch, slider, checkbox, radio | ✅ | |
| Segmented, chips, stepper | ✅ | |
| Wheel picker, kalender satu bulan | ✅ | |
| Dropdown / select | ✅ | P2 |
| Range slider | ✅ Settings > Sound > Quiet hours | P3 |
| Pemilih rentang tanggal | ✅ Calendar (dalam satu bulan) | P3 |
| Pemilih warna | ✅ rona aksen sendiri di Personalization | P3 |

## 5. Navigasi
| Item | Status | Prioritas |
|---|---|---|
| Top bar, bottom nav, pivot, judul bagian | ✅ | |
| Pill gestur dan gestur kembali | ✅ gambar · 🟡 logika tetap di shell (mengatur navigasi OS) | |
| Daftar geser dengan momentum | ✅ | P1 |
| Drawer samping | ✅ Files > Places | P3 |
| Jump list huruf | 🟡 tetap di shell: hanya dipakai All Apps | P3 |

## 6. Menampilkan konten
| Item | Status | Prioritas |
|---|---|---|
| Kartu, list row, pemisah, badge, avatar | ✅ | |
| Layar kosong, titik halaman, scrollbar | ✅ | |
| Live tile dan ubah ukuran/urutan | 🟡 tetap di shell: isinya data OS | P2 |
| Aksi geser pada baris (hapus, arsip) | ✅ Tasks: kiri hapus, kanan tandai | P2 |
| Daftar bisa diurutkan dengan seret | ✅ Tasks: tahan lalu seret | P3 |
| Bagian yang bisa dibuka-tutup | ✅ Settings > About | P3 |
| Grid gambar / thumbnail | ✅ Photos (PNG di folder photos + wallpaper bawaan) | P2 |
| Penampil gambar (cubit untuk zoom) | ✅ ketuk ganda zoom; cubit tidak ada karena input sentuh satu jari | P2 |
| Kontrol pemutar media | ✅ (audio belum ada: HP tanpa sound card) | P2 |
| Grafik sederhana (baterai, penyimpanan) | ✅ riwayat baterai dan bar penyimpanan | P3 |

## 7. Umpan balik
| Item | Status | Prioritas |
|---|---|---|
| Dialog, action sheet, menu, snackbar, toast | ✅ dipakai shell | |
| Spinner, progress bar, progress ring | ✅ | |
| Skeleton loading | ✅ daftar Wi-Fi selagi memindai | P3 |
| Tarik untuk memuat ulang | ✅ Wi-Fi, Files, Photos | P2 |
| Tooltip | ✅ batang grafik baterai | P3 |

## 8. Komponen khas sistem operasi
| Item | Status | Prioritas |
|---|---|---|
| Status bar | 🟡 tetap di shell: isinya status hardware | P3 |
| Lock screen | 🟡 tetap di shell (PIN sudah komponen kit) | P2 |
| Kunci PIN / pola | ✅ PIN 4–6 angka (pola tidak dibuat) | P1 |
| Quick settings | ✅ tile · 🟡 panel tetap di shell (tombol hardware) | |
| Kartu notifikasi | ✅ | |
| Pusat notifikasi (daftar, geser hapus) | ✅ tarik dari status bar (notifikasi OS saja, app Android belum) | P1 |
| Notifikasi melayang (heads-up) | ✅ diam saat Focus | P1 |
| Task View | 🟡 tetap di shell: mengelola task dan thumbnail | |
| Matikan / restart | ✅ Settings dan menu daya, pakai dialog | |
| Menu saat tombol power ditahan | ✅ (belum dicoba di HP) | P1 |
| Dialog izin aplikasi | ✅ app Camera (izin app Android diatur Android sendiri) | P2 |
| Layar panggilan masuk | ✅ tampilan saja dengan pemicu demo; belum ada telephony | P2 |
| Alarm berbunyi (layar penuh) | ✅ tunda/matikan; tanpa suara (HP tanpa sound card) | P2 |
| Layar pengisian saat HP mati | 🟡 di `os-init`: jalan sebelum shell dimuat | |
| Peringatan baterai lemah | ✅ 15% dan 5% | P1 |
| Lembar bagikan (share) | ✅ Notes: salin, jadikan tugas | P2 |
| Pemilih file | ✅ Notes > Insert file | P2 |
| Setup awal (onboarding) | ✅ hanya saat konfigurasi belum ada | P3 |
