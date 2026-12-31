# Rencana lengkap: Rust OS + DockDroid di Redmi 3S

OS tetap berbasis Alpine Linux. APK berjalan lewat DockDroid. Perbaikan arsitektur, bukan tambalan.

## 0. Target (diukur, bukan perasaan)

| Ukuran | Target |
|---|---|
| Scroll halaman ringan | jeda antar frame maksimum < 50 ms |
| Sentuhan ke OS | < 30 ms |
| Video H.264 720p | dekoder hardware, tanpa freeze 10 menit |
| Suara | keluar dari speaker dan sinkron |
| Buka app (sudah berjalan) | < 1 detik |
| Pemakaian 1 jam | tanpa crash, hang, atau app terbunuh tiba-tiba |

Halaman web yang sangat berat bisa tetap tersendat di 8x Cortex-A53; itu batas chip.

## 1. Keadaan sekarang (2026-12-23)

| Bagian | Keadaan |
|---|---|
| Boot, UI shell, Wi-Fi, container | jalan |
| GPU Adreno untuk app | aktif |
| Codec video hardware | terpasang; dekoder terbuka; belum dibuktikan saat video diputar |
| Zero-copy | kode ada, tidak pernah terpakai |
| Audio | tidak ada (kernel tanpa driver suara) |
| Freeze scroll/video/app | masih ada, penyebab belum diketahui |
| Kode | perubahan hari ini belum di-commit; image "rata kanan" sudah di-flash |

## 2. Arsitektur tujuan

```
APP        Brave / APK
ANDROID    SurfaceFlinger, HWC, MediaCodec, AudioFlinger      (dalam DockDroid)
DOCKDROID  namespace, device, lapisan HAL perangkat, jaringan, daya
---------- socket Wayland (buffer), socket audio, socket kontrol ----------
OS         os-init (supervisor) | input | compositor | UI shell | audio
KERNEL     4.19: MDSS, KGSL, venus, ASoC, binder, ION
HARDWARE   MSM8937: layar, sentuh, GPU, dekoder, speaker, Wi-Fi
```

## 3. Rencana per lapisan

### 3.1 Kernel
- Simpan sumber di git (sekarang hanya di WSL + `backup-kernel/`), build yang bisa diulang.
- Driver audio msm8937: cari sumber yang dipakai kernel ROM asli, lalu aktifkan.
- Buat node `/dev` (video, snd) secara otomatis saat boot.
- Muat firmware (`venus`, `adsp`) dari partisi perangkat, hanya-baca.

### 3.2 OS dasar (os-init)
- PID 1 hanya menjadi pengawas. Input, compositor, UI, jaringan, dan audio dipisah supaya
  satu bagian yang macet atau crash tidak membekukan semuanya, dan bisa dijalankan ulang.
- Pekerjaan lambat (perintah shell, baca `/proc`, daftar app) keluar dari loop tampilan.
- Log tersimpan di `userdata`, supaya freeze bisa diperiksa sesudah reboot.
- Berhenti menimpa `/root/dockdroid` dengan salinan boot image bila versinya lebih lama.

### 3.3 Layar
- Compositor tidak menyentuh piksel app: buffer Android jadi layer hardware MDSS.
- Chrome OS di layer sendiri; digambar ulang hanya saat berubah.
- Irama dari vsync; balas Android berdasarkan fence.
- Antarmuka `DisplayBackend` (MDSS sekarang, DRM untuk perangkat lain nanti).
- Cadangan komposisi GPU untuk kasus yang tidak muat di pipe hardware.
- Hapus jalur salin CPU dan `os-gpu-helper` setelah penggantinya lulus.

### 3.4 Sentuhan
- Thread sendiri dengan prioritas tinggi; event tidak menunggu gambar.
- Multi-touch diteruskan utuh ke Android (perlu diverifikasi: pinch zoom).
- Gesture OS diputuskan di satu tempat.

### 3.5 DockDroid
- Satu supervisor untuk start, stop, restart, dan status siap; ganti skrip shell di `os-init`.
- Profil perangkat dalam satu file: device node, lapisan GPU dan codec, properti.
- Properti mengikuti RAM perangkat; diputuskan dari pengukuran.
- Freezer cgroup diperbaiki (`thaw warning: Permission denied` sekarang).
- Lapisan HAL dibangun oleh skrip, bukan disalin manual ke HP.

### 3.6 Android dan Brave
- Buang layanan dan app yang tidak dipakai, satu per satu dengan pengukuran RAM.
- GPU raster aktif; periksa di `brave://gpu`.
- Dekoder `OMX.qcom` untuk H.264, HEVC, VP8. VP9/AV1 tidak punya dekoder hardware.
- Periksa ANR `media.module` yang pernah muncul di log.

### 3.7 Audio
Kernel (3.1) → DSP dan mixer ALSA → layanan audio di OS → socket ke AudioFlinger.
Lalu volume, headset, dan speaker.

### 3.8 Daya, panas, memori
- Ganti "semua clock dikunci maksimum" dengan: maksimum saat disentuh atau video, turun saat diam.
  Penguncian sekarang adalah permintaan pengguna; dinilai ulang setelah suhu dan baterai diukur.
- zram dan swappiness ditetapkan dari pengukuran; penanganan RAM habis yang terencana.
- Layar mati dan suspend.

### 3.9 Kamera, sensor, GPS, telepon
Sesudah semua di atas. Masing-masing rencana sendiri.

### 3.10 Build, uji, rilis
- Satu perintah: build OS + DockDroid + lapisan HAL menjadi satu image.
- Uji mandiri di HP: layar, codec, audio, jaringan, sentuh, dengan hasil lulus/gagal.
- `fastboot boot` dulu; flash hanya setelah lulus dan disetujui; image sebelumnya disimpan.
- Koordinasi dengan sesi yang mengerjakan `os-ui`.

## 4. Urutan

| Fase | Isi | Lulus jika |
|---|---|---|
| A | Commit, log tahan reboot, pengukur jeda | Freeze bisa ditunjuk terjadi di lapisan mana |
| B | Perbaiki penyebab freeze dari hasil A | Target scroll tercapai atau penyebab sisa diketahui |
| C | Pisah proses/thread, input sendiri (3.2, 3.4) | Sentuhan tetap jalan saat app macet |
| D | Layar baru (3.3) | Zero-copy aktif, semua transisi benar |
| E | DockDroid dan Android (3.5, 3.6) | Restart container otomatis; video pakai hardware |
| F | Audio (3.1, 3.7) | Suara keluar dan sinkron |
| G | Daya dan stabilitas (3.8, 3.10) | Lulus uji 1 jam |
| H | Kamera dan lainnya (3.9) | per fitur |

A dan B didahulukan karena freeze adalah keluhan utama dan penyebabnya belum diketahui.
Menulis ulang tanpa tahu penyebabnya bisa menghasilkan sistem baru yang tetap freeze.

## 5. Risiko

- Sumber driver audio mungkin tidak ditemukan.
- Library codec dan audio perangkat berasal dari Android 11, container Android 13.
- Kernel hanya mendukung jalur layar MDSS lama; perilaku campuran overlay dan framebuffer
  belum teruji.
- Pindah ke Redmi Note 8 Pro (MediaTek) akan mengganti 3.1, 3.3, 3.6, dan 3.7.
