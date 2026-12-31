# Menambah HP baru

## Syarat
- Kernel yang boot dengan binder/binderfs, KGSL (atau driver GPU vendornya), dan framebuffer MDSS.
- `system.img` dan `vendor.img` Android yang driver grafisnya cocok dengan kernel itu.
- Panel yang mendukung `MSMFB_ATOMIC_COMMIT` (Qualcomm MDP5). HP lain, termasuk MediaTek dan
  Qualcomm baru, butuh `compositor/display_hwc.c` (lewat hwcomposer) yang belum ada.

## Langkah
1. Salin `device/mi8937/` menjadi `device/<hp>/`.
2. Isi `device.toml` (arti tiap kunci ada di `crates/os-hal/src/device.rs`). Ukuran panel dibaca
   dari kernel.
   - Pengenal: `name`, `compatible` (dari `/proc/device-tree/compatible`; tanpa ini HP dianggap QEMU,
     dan USB debug tidak menyala), `usb_serial`.
   - Layar dan GPU: `ui_width`, `egl`, `gpu_nodes` (node pertama = node GPU), `gpu_props`,
     `ui_pipe`, `app_pipe`, `gpu_sysfs`, `gpu_governors`.
   - Memori dan CPU: `android_ram_cap_mb`, `zram_mb`, `app_cores`.
   - Penyimpanan dan node: `userdata`, `sdcard`, `storage`, `firmware`, `sys_nodes`.
3. Ganti kernel, `boot-meta.json`, firmware, dan blob Wi-Fi.
4. `sh compositor/build.sh`, lalu `cargo build --release --target aarch64-unknown-linux-musl -p os-init`.
5. Jalankan skrip `build-*-boot.ps1` perangkat itu.
6. Coba dari RAM dulu: `fastboot boot <image>`. Flash hanya sesudah layarnya diperiksa.

Masih khas Qualcomm di kode: penyalaan Wi-Fi WCNSS (`crates/os-init/src/sys.rs`, hanya jalan
bila node-nya ada) dan jalur panel MDP5 (`compositor/display_mdp.c`).
Porting belum pernah dibuktikan di HP kedua.

## Catatan Mi8937
`build-mi8937-boot.ps1` menimpa `rootfs-staging/root/dockdroid` dengan hasil build di `../DockDroid`
bila ada; periksa dulu versinya.

Partisi `firmware` di profil Mi8937 belum pernah ter-mount: jalur `/dev/block/platform/...` tidak
ada di sistem ini (tidak ada devtmpfs). Wi-Fi tetap jalan.
