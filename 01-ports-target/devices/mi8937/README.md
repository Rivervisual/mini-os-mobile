# Xiaomi Redmi 3S (`land` / `mi8937`)

Perangkat referensi aktif pertama untuk Mini OS + DockDroid.

- **Platform:** `../../platforms/qcom-msm8937/` (Qualcomm Snapdragon 430 / MSM8937, Adreno 505, kernel 4.19.325)
- **Tombol Power rusak:** masuk fastboot dengan lepas USB → tahan **`Vol -`** → colok USB.
- **Debug bridge:** USB RNDIS (`172.16.42.1:2323`), perintah `reboot-bootloader` untuk reload tanpa tombol Power.

## Struktur
- `device.toml`, `boot-meta.json` — konfigurasi hardware aktif.
- `vendor-blobs/` — blob perangkat (`gpu-full/`, `audio/`, `wifi/`, `firmware/`, `modules/`, `e2fs-arm64/`).
- `scripts/` — skrip khusus Redmi 3S (`build-mi8937-boot.ps1`, `test-fastboot-boot.ps1`, `push-gpu-overlay.py`, `build-rootfs.ps1`, `extract_vendor_blobs.py`).
- `images/` — image aktif & hasil build (`rootfs.img`, `rootfs.simg`, `rust-os-mi8937.img`, `kernel-Image.gz-dtb`, `stock-boot.img`, `rootfs-staging/`, `apks/`).
- `archive/` — cadangan lama (kernel `.orig`/`.nowifi`, boot img lama, `stock-ramdisk.cpio.gz`, `gpu-old/`, tarball Alpine).

*(Skrip umum semua HP ada di `../../tools/`.)*
