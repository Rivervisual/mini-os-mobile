# Mendukung banyak HP (diskusi 2026-12-24)

## Arah
Satu OS yang sama, ditambah paket kecil per HP. Satu image untuk semua HP seperti installer Windows
tidak bisa: tiap HP punya kernel dan driver sendiri.

Fondasinya: pinjam driver vendor Android bawaan HP lewat HAL (Treble).

| Lapisan | Sama di semua HP? |
|---|---|
| Tampilan, animasi, aplikasi OS | Sama |
| Layar, suara, Wi-Fi, modem, kamera | Sama, asal lewat HAL Android |
| Kernel, driver vendor, `device.toml` | Per HP |

Penghalang sekarang: tampil ke layar masih langsung ke panel Qualcomm MDP5; suara, modem, dan
kamera belum punya lapisan.

## Urutan
1. Pemeriksa HP (di bawah). Murah, tidak menulis apa pun ke HP, dan datanya menentukan urutan sisanya.
2. Layar lewat `hwcomposer`; jalur MDP5 tetap untuk Redmi 3S.
3. Pakai `vendor` dan kernel yang sudah ada di HP, pemasangan hanya mengganti ramdisk.
4. Penyusun `device.toml` otomatis.
5. Buktikan di HP kedua dengan chipset berbeda.

Syarat HP sasaran: bootloader bisa dibuka, Android 9 ke atas (Treble), 64-bit.

## Pemeriksa HP (skrip PowerShell, hanya membaca)
Masukan: HP dicolok USB, lewat `adb` atau `fastboot`.

Yang diperiksa: tipe, chipset, versi Android, Treble, 64-bit, status bootloader, jenis panel,
driver GPU/gralloc, partisi boot, binder di kernel (bila terbaca).

Keluaran: **cocok**, **perlu kerja**, atau **tidak bisa**, dengan alasan per butir. Yang tidak bisa
dibaca ditulis "tidak diketahui", bukan ditebak. Laporan tidak memuat nomor seri atau IMEI.

## Installer otomatis (sesudah pemeriksa)
Deteksi, cadangkan boot asli, susun `device.toml`, rakit image, **coba dari RAM**, cek layar,
sentuh, GPU, Wi-Fi, lalu tawarkan flash hanya bila lulus.

## Batas
- Bootloader terbuka belum berarti boot asli bisa dibaca: perlu root, recovery, atau firmware resmi.
- Tidak semua HP mendukung `fastboot boot`; Samsung tidak punya fastboot.
- Kernel bawaan belum tentu punya fitur yang dibutuhkan; bila tidak, harus dibangun khusus.
- Janjinya: HP yang didukung terpasang otomatis, HP lain diberi laporan apa yang kurang.
