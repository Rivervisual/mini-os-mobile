# Rencana: Android Native di Rust OS (Redmi 3S)

Status 2026-12-23: tahap 0 (pemeriksaan) selesai. Uji 1a dan 2a sudah dijalankan (lihat di bawah). HAL vendor belum dicoba di container.

## Tujuan

Rust OS berbasis Alpine Linux tetap menjadi OS; APK berjalan lewat DockDroid. Hardware digerakkan oleh driver/HAL resmi perangkat, dan frame
tidak lagi disalin oleh CPU.

## Hasil pemeriksaan

| Hal | Temuan |
|---|---|
| Vendor ROM (`lineage-18.1-...zip`) | SDK 30, `msm8937`, 291 MB. Ada `hwcomposer`, `gralloc`, `audio.primary`, `libOmxVdec`/`libOmxVenc`, camera provider, sensor, GNSS, RIL |
| Android di container | Android 13, memuat VNDK v28/v29/v30, jadi vendor SDK 30 secara versi didukung |
| Vendor di container sekarang | Vendor bawaan image DockDroid (SDK 33), ditambah overlay GPU Adreno |
| `/dev` container | Hanya `ion` dari daftar yang dicek; tidak ada `video*`, `snd`, `fb0` |
| Dekoder video | Kernel memuat `msm_vidc` (`video32`/`video33` di sysfs), node `/dev/video*` tidak dibuat di host |
| Layar | fbdev MDSS (`/dev/fb0`), tidak ada DRM/KMS |
| Kernel ROM (`kernel-Image.gz-dtb.orig`) | Berisi driver audio `msm8952-asoc` / `msm-pcm-q6` |
| Kernel yang dipakai (build sendiri) | Tidak berisi driver audio tersebut |
| Sumber kernel | WSL `os-project`: `/root/mi8937-kernel-build/kernel_msm-4.19` (Mi-Thorium, `b22b61aa0`) |
| Penyimpanan | `userdata` 10 GB, sekitar 6 GB kosong |

Penyebab audio hilang: `techpack/audio` di clone lokal hanya membangun `stub.o` untuk
MSM8937, dan tidak memuat machine driver `msm8952`. Kernel ROM berasal dari commit yang sama,
jadi build ROM memakai sumber audio tambahan yang tidak ada di clone ini.

## Hasil uji 1a dan 2a (2026-12-23)

- **Layar:** ioctl overlay lama (`MSMFB_OVERLAY_SET/PLAY`) ditolak kernel. Jalur yang dipakai
  `MSMFB_ATOMIC_COMMIT` (`0xC0085380`), pipe RGB `ndx 16`, buffer ION RGBA 640x360 diterima
  (commit 0,18 ms). Tampil di panel, dikonfirmasi pengguna (1a lulus). Program: `tools/overlay-test`.
- **Video:** dengan `venus.b0*`/`venus.mdt` dari partisi `modem` disalin ke `/lib/firmware`,
  `msm_vdec` (`video32`) dan `msm_venc` (`video33`) bisa dibuka.
- Node `/dev/video32`/`33` dibuat manual dengan `mknod` (81:0, 81:1) dan hilang saat reboot;
  `os-init` perlu membuatnya sendiri. Tanpa firmware, membukanya menggantung sekitar 60 detik.
- DockDroid belum memakai dekoder ini: library codec perangkat belum ada di container (tahap 2b).

## Hasil uji 2b (2026-12-23, sebagian)

- DockDroid dengan `codec-overlay` (8 library OMX 32-bit dari vendor perangkat) dan node
  `video32`/`33`: container boot, `OMX.qcom.video.decoder.avc` bisa diinstansiasi. Belum
  dibuktikan saat memutar video.
- `os-init` menimpa `/root/dockdroid` dengan salinan di boot image setiap boot
  (`subsystem.rs`), jadi versi baru hanya permanen lewat boot image baru
  (`build-mi8937-boot.ps1`). Sampai itu dilakukan, reboot mengembalikan DockDroid lama.
- Cadangan versi lama di HP: `/root/dockdroid.bak`.
- Dekoder hardware chip ini yang terdaftar: H.264, HEVC, VP8. Tidak ada VP9/AV1.

- Temuan freeze: kernel memuat `venus.mdt` dari mount namespace proses pembuka decoder. Firmware
  yang hanya ada di `/lib/firmware` host membuat tiap pembukaan menggantung 60 detik lalu jatuh ke
  decoder software. Perbaikan: `codec-overlay/firmware/venus.*`. Dari container, `video32`/`33`
  sekarang terbuka dalam 0 detik; decode saat memutar video belum diverifikasi.

## Syarat sebelum flash

1. Video H.264 memakai `OMX.qcom` tanpa error, gambar benar.
2. Tidak ada freeze pada uji putar dan scroll berulang.
3. Tetap benar setelah restart container.

## Desain

```
Rust OS (PID 1, UI, daya)
  compositor Rust ── MDSS overlay ioctl (msm_mdp.h) ── layar
        ▲ dmabuf/ION, tanpa salin
  container Android
    system : Android 13
    vendor : vendor perangkat (SDK 30) + HWC DockDroid di atasnya
  kernel 4.19 Mi8937 (dengan audio)
```

- **Satu pemilik layar:** compositor Rust. HWC di container hanya mengirim buffer lewat Wayland.
- **Layar:** buffer Android dan UI OS dipasang sebagai layer overlay hardware.
- **Vendor:** vendor perangkat dijadikan dasar, komponen DockDroid yang perlu (composer)
  dilapiskan. Cadangannya kebalikannya: vendor DockDroid sekarang ditambah HAL perangkat per bagian
  (cara overlay GPU sekarang).

## Tahapan

| # | Pekerjaan | Lulus jika |
|---|---|---|
| 1a | Program uji Rust: tampilkan satu buffer ION lewat overlay MDSS | Gambar tampil tanpa menulis ke `fb0` |
| 1b | Compositor memakai overlay untuk buffer Android | Video fullscreen tanpa salin CPU; jika overlay tidak bisa, komposisi lewat `os-gpu-helper` |
| 2a | Buat node `/dev/video*` di host dan bind ke container | Node terlihat di guest |
| 2b | Boot container dengan vendor perangkat (salinan terpisah, vendor lama disimpan) | `sys.boot_completed=1`, codec OMX Qualcomm terdaftar, video memakai `OMX.qcom.*` |
| 3 | Dapatkan sumber audio msm8937, build kernel; mount `dsp`, `modem`, `persist` read-only | `/proc/asound/cards` berisi kartu, suara keluar |
| 4 | RAM (hapus `drop_caches`, penanganan OOM), suhu, suspend, pemulihan crash | Tahan uji pemakaian panjang |
| 5 | Kamera, sensor, GPS, modem | Per fitur |

1a dan 2a paling murah dan paling menentukan, jadi dikerjakan lebih dulu.

## Risiko

- Vendor perangkat dibuat untuk HP asli, bukan container. Skrip `init` vendor bisa gagal
  atau membuat boot berulang. Ini risiko terbesar.
- Buffer dari gralloc bisa berformat tiled/UBWC; overlay harus diberi format yang cocok.
- Sumber audio yang persis dipakai ROM belum ditemukan.
- Sumber kernel hanya ada di dalam WSL, dengan perubahan yang belum di-commit. Perlu dicadangkan.

## Aturan uji

- Kernel atau boot image baru diuji dengan `fastboot boot` (RAM saja).
- Flash permanen hanya setelah tahap lulus dan disetujui.
- `aboot`, `sbl1`, `tz`, `rpm`, `persist` tidak ditulis.
- HP juga dipakai sesi lain: koordinasi sebelum reboot.
