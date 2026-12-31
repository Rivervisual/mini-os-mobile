# Template Perangkat Baru (`devices/_template/`)

> **ATURAN UNTUK AI AGENT & DEVELOPER:**
> Saat mem-porting HP baru, **salin folder ini** menjadi `01-ports-target/devices/<merek>-<codename>/` (contoh: `xiaomi-land`, `xiaomi-begonia`).
> **JANGAN** membuat layout folder sendiri, **JANGAN** taruh skrip umum di folder HP (gunakan `../../tools/`), dan **JANGAN** menebak nilai hardware (pakai `TODO` sampai terbaca dari HP asli / `check-device.ps1`).

## Arsitektur Wajib Per Perangkat

```text
01-ports-target/devices/<merek>-<codename>/
├── README.md            ← Identitas HP, platform SoC, status port, cara masuk fastboot
├── device.toml          ← Profil hardware (wajib bebas TODO sebelum build)
├── boot-meta.json       ← Metadata boot.img asli HP
├── vendor-blobs/        ← Blob khusus HP ini (jangan commit file biner besar)
│   ├── gpu-overlay/     ← Overlay GPU read-only ke /var/lib/dockdroid/overlays/gpu-overlay/
│   ├── codec-overlay/   ← Opsional: decoder video HW + firmware-nya
│   ├── firmware/        ← Firmware panel/modem/Wi-Fi untuk initramfs /lib/firmware
│   ├── wifi/            ← Config Wi-Fi khusus HP (bila perlu)
│   ├── audio/           ← Mixer/policy audio khusus HP (bila perlu)
│   └── modules/         ← Modul kernel .ko khusus HP (bila perlu)
├── scripts/             ← Skrip KHUSUS HP ini saja (mis. build-<hp>-boot.ps1, push-gpu-overlay.py)
├── images/              ← Output build & image aktif (git-ignored: rootfs.img, boot.img, kernel)
└── archive/             ← Cadangan lama (git-ignored: kernel .orig, boot lama, stock-ramdisk)
```

## Checklist Cepat untuk AI Agent
1. Jalankan `04-mini-os\tools\check-device.ps1` (read-only) untuk mengumpulkan fakta HP tanpa serial/IMEI.
2. Pastikan folder chipset ada di `../../platforms/<vendor>-<soc>/kernel/` (kalau sudah ada, pakai bersama — jangan diduplikasi!).
3. Salin `_template/` → `devices/<merek>-<codename>/`.
4. Isi `device.toml`, `boot-meta.json`, dan `README.md` berdasarkan data nyata.
5. Taruh blob GPU/codec/firmware di `vendor-blobs/`.
6. Build memakai `04-mini-os\tools\build-device.ps1 -Device <merek>-<codename> -Platform <vendor>-<soc>`.
7. **Wajib** cek baterai + cadangkan `stock-boot.img` + uji RAM (`fastboot boot`) dulu sebelum `fastboot flash boot`.
