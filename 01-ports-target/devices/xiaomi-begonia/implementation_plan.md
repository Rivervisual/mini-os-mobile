# Implementation Plan — Full Bluetooth Stack (`begonia` / MT6785)

Stack Bluetooth penuh berbasis **BlueZ + D-Bus** di atas hardware CONSYS MT6785 (`4.14.141-g77f1f89`) menggunakan bridge `/dev/stpbt ↔ /dev/vhci`, tanpa ketergantungan pada stack Bluedroid Android.

> Dokumen ini sudah merevisi temuan audit teknis Phase 1–4 serta 2 temuan codebase aktual (`os-hal/src/radio/mod.rs` dan `start-minios.sh`).

---

## Arsitektur

```mermaid
flowchart TD
    A["MT6785 CONSYS + bt_drv.ko"] --> B["/dev/stpbt (MTK char dev)"]
    B --> C["stpbt_vhci.c\nH4 Frame Parser + Filter 0xFF"]
    C --> D["/dev/vhci (packet-oriented)\nreopen on reset"]
    D --> E["Kernel hci0 + rfkill + uhid"]
    E --> F["dbus-daemon (user=root, /run/dbus)\n+ bluetoothd (--config-file, persist /var/lib/bluetooth)"]
    F --> G["os-hal (radio/bt.rs + service.rs)\nagent + trust + validasi MAC + refresh hci0"]
    G --> H["Settings → Bluetooth UI"]
```

---

## Keputusan Cakupan (Resolved)

1. **Audio Bluetooth (A2DP):** Ditunda ke iterasi berikutnya. Fokus tahap ini: **HCI + Scan + Pair + Connect + Trust + HID (`/dev/uhid`) + BLE/GATT**.
2. **Isolasi build UI:** Build pertama `Settings → Bluetooth` **tidak digabung** dengan fitur `Speed Test` agar perubahan `settings.rs` mudah diisolasi saat regresi/health check.

---

## Pra-Syarat & Inspeksi Lokal (Sebelum Eksekusi)

1. Backup penuh `boot.img` aktif dan inspeksi isi ramdisk dengan `cpio` (jangan pernah menimpa `/init` BusyBox).
2. **Terverifikasi dari `/root/kernel-begonia-q/drivers/bluetooth/hci_vhci.c`:** `vhci_get_user()` mewajibkan perintah create controller tepat **2 byte**: `[0xFF, 0x00]` (`HCI_VENDOR_PKT`, `HCI_PRIMARY`). Mengirim 3 byte `[0xFF, 0x00, 0x00]` akan ditolak `-EINVAL` karena `if (skb->len > 0) return -EINVAL;`. Respon kernel tetap 4 byte `[0xFF, opcode, id_lo, id_hi]`. Perlu diingat juga `open()` menjadwalkan fallback creation via `open_timeout` ~1 detik.
3. Cek `CONFIG_LOCALVERSION_AUTO` dan status git working tree `/root/kernel-begonia-q`.
4. Cek opsi mount `/mnt/cache` (`exec` vs `noexec`) di perangkat.

---

## Phase 1 — Rebuild Kernel `4.14.141` & Kompatibilitas `.ko` Vendor

- **Opsi kernel yang diaktifkan:**
  - `CONFIG_BT=y`, `CONFIG_BT_BREDR=y`, `CONFIG_BT_LE=y`, `CONFIG_BT_VHCI=y`, `CONFIG_BT_RFCOMM=y`, `CONFIG_BT_HIDP=y`
  - `CONFIG_UHID=y`, `CONFIG_RFKILL=y`
  - **Dependensi kripto built-in (`=y`)** untuk BLE LE Secure Connections & Classic SSP: verifikasi hasil `olddefconfig` mengaktifkan `CONFIG_CRYPTO_ECDH=y`, `CONFIG_CRYPTO_CMAC=y`, `CONFIG_CRYPTO_AES=y`, `CONFIG_CRYPTO_ECB=y`, `CONFIG_CRC16=y`.
- **ABI & `LOCALVERSION`:**
  - Pertahankan `CONFIG_LOCALVERSION="-g77f1f89"` **dan** pastikan `CONFIG_LOCALVERSION_AUTO` tidak menambahkan sufiks `-dirty`.
  - Verifikasi isi `include/config/kernel.release` tepat `4.14.141-g77f1f89`.
- **Uji `insmod` ulang 5 modul vendor via `fastboot boot` (bukan langsung flash):**
  - `wmt_drv.ko`, `wlan_drv_gen4m.ko`, `bt_drv.ko`, `fmradio_drv.ko`, `gps_drv.ko`.
  - Perhatikan dampak `CONFIG_RFKILL=y` terhadap struktur/simbol `cfg80211` (khususnya `wlan_drv_gen4m.ko`).
- **Node `/dev/`:**
  - Jangan mengandalkan angka minor hardcoded jika `devtmpfs`/`mdev` tidak otomatis membuat `/dev/vhci`, `/dev/rfkill`, `/dev/uhid`.
  - `stpbt_vhci.c` membaca `major:minor` dinamis dari `/sys/class/misc/vhci/dev`.
  - Tambahkan `/dev/vhci`, `/dev/rfkill`, `/dev/uhid` ke `fix_dev_perms()` di [`scripts/start-minios.sh`](scripts/start-minios.sh).

---

## Phase 2 — Bridge `stpbt_vhci.c` (`/dev/stpbt ↔ /dev/vhci`)

File referensi: [`scripts/stpbt_vhci.c`](scripts/stpbt_vhci.c)

- **Filter arah ketat (wajib drop `0xFF`):**
  - `/dev/vhci → /dev/stpbt`: hanya teruskan `0x01` (`HCI_COMMAND_PKT`), `0x02` (`HCI_ACLDATA_PKT`), `0x03` (`HCI_SCODATA_PKT`). Drop `0xFF` (`HCI_VENDOR_PKT`, mis. event create controller 4 byte `[0xFF, 0x00, id_lo, id_hi]`).
  - `/dev/stpbt → /dev/vhci`: hanya teruskan `0x02`, `0x03`, `0x04` (`HCI_EVENT_PKT`).
- **Parser framing H4 wajib di sisi `/dev/stpbt`:**
  - State machine H4 menangani pembacaan parsial maupun beberapa paket yang tergabung dalam satu `read()`.
  - Tulis **tepat satu paket H4 utuh** per panggilan `write()` ke `/dev/vhci`.
- **Verifikasi perilaku spesifik `bt_drv.ko` MediaTek:**
  - Apakah `open("/dev/stpbt", O_RDWR)` berhasil menyalakan fungsi WMT BT dan memuat firmware RAM (cek ketersediaan firmware di `/vendor/firmware`). Note: `start-minios.sh` sudah menjalankan `wmt_launcher` dan `insmod bt_drv.ko`.
  - Apakah `.poll()` dan `O_NONBLOCK` diimplementasikan dengan benar pada `/dev/stpbt`.
  - Cek `BD_ADDR` awal (bukan `00:00:00:00:00:00`; bila kosong karena NVRAM belum terisi, siapkan opsi vendor command `0xFC1A`).
- **Pemulihan saat reset:**
  - Jika `/dev/stpbt` mengalami error/EOF/HUP/reset, **tutup dan buka ulang kedua fd (`/dev/stpbt` dan `/dev/vhci`)** dengan backoff agar kernel mendaftarkan ulang `hci0` secara bersih dan BlueZ tidak macet pada handle lama.

---

## Phase 3 — Bundel Alpine `aarch64` BlueZ + D-Bus

- **Flag `noexec` pada `/mnt/cache`:**
  - Cek opsi mount `/mnt/cache`. Jika `noexec`, salin binary statis `stpbt_vhci` ke direktori RAM yang executable (mis. `/run/bt/` atau `/usr/local/bin/`) saat boot di `start-minios.sh`.
- **Path konfigurasi eksplisit:**
  - `dbus-daemon --system --config-file=/mnt/cache/minios/bt/etc/dbus-1/system.conf --fork` (atau symlink ke `/etc/dbus-1/system.conf`).
  - `bluetoothd -f /mnt/cache/minios/bt/etc/bluetooth/main.conf` (hindari flag `-d` permanen agar `/tmp/bt.log` tidak memenuhi RAM).
- **User `messagebus` & direktori runtime:**
  - Ubah `<user>messagebus</user>` menjadi `<user>root</user>` di `system.conf` (atau tambahkan user `messagebus` di `/etc/passwd`).
  - Di `start-minios.sh`: `mkdir -p /run/dbus` (plus symlink `/var/run` ke `/run` bila diperlukan).
- **Persistensi pairing:**
  - Symlink atau bind-mount `/var/lib/bluetooth` ke lokasi persisten `/mnt/cache/minios/bt/var/lib/bluetooth` agar hasil pairing tidak hilang saat reboot.
- **Dependensi dinamis transitif:**
  - Jalankan `readelf -d` secara rekursif untuk seluruh library transitif (`glib`, `readline`, `ncurses`, `dbus`, `pcre2`, dll.).

---

## Phase 4 — Integrasi `os-hal` & UI `Settings → Bluetooth`

- **Perbaikan `probe_radio()` di `04-mini-os/crates/os-hal/src/radio/mod.rs`:**
  - Saat ini `probe_radio()` melakukan fallback memasukkan `"stpbt"` ke `bt_adapters` bila `/sys/class/bluetooth` kosong tetapi `/dev/stpbt` ada. Ini membuat `has_bluetooth()` bernilai `true` sebelum `hci0` benar-benar aktif.
  - Pisahkan indikator node raw `/dev/stpbt` dari adapter HCI aktif (`/sys/class/bluetooth/hci*`), dan pastikan `os-init` tidak mengunci cache `has_bluetooth() == false` permanen saat boot awal (beri mekanisme refresh karena `stpbt_vhci` bisa butuh hingga 5 detik).
- **`radio/bt.rs` & `service.rs`:**
  - Sebelum `power on`, cek/unblock `rfkill` (`rfkill list` / `rfkill unblock bluetooth`) agar `hci0` tidak tertahan *soft-blocked*.
  - Gunakan `bluetoothctl --timeout <detik> scan on` (atau sesi interaktif dengan stdin/stdout ter-pipe), jangan panggilan `bluetoothctl scan on` sekali jalan.
  - Sediakan pairing agent aktif (`agent NoInputNoOutput` + `default-agent`, atau dukungan passkey bila menyasar perangkat ber-PIN) agar tidak gagal `NoAgent` / `AuthenticationFailed`.
  - Bersihkan kode escape ANSI (`\x1b[...m`) sebelum mem-parsing output `bluetoothctl`.
  - Gunakan `devices Paired` (bukan `paired-devices` yang sudah deprecated/dihapus di BlueZ baru Alpine).
  - Tambahkan **`bt_trust(mac)`** (auto-trust setelah pairing sukses) untuk perangkat HID agar bisa auto-reconnect.
  - Validasi ketat format MAC (`XX:XX:XX:XX:XX:XX`) sebelum diteruskan ke command apa pun.
- **UI `Settings → Bluetooth` (`settings.rs`):**
  - Jaga konsistensi tombol `←`, render jalur GPU (`DrawList`), dan dilarang melakukan I/O di dalam `gambar()`/`render()`.
  - Jangan digabung dengan fitur `Speed Test` di build pertama.

---

## Verification Plan

1. **Kernel & ABI (setelah `fastboot boot`):**
   - `uname -a` dan `zcat /proc/config.gz | grep -E 'CONFIG_BT|VHCI|UHID|RFKILL|CRYPTO_ECDH|CRYPTO_CMAC|CRYPTO_AES|CRYPTO_ECB|CRC16'`
   - `dmesg | grep -iE 'version magic|disagrees|bt_drv|vhci|bluetooth'` (harus nol error ABI)
   - `lsmod` memastikan `wmt_drv`, `wlan_drv_gen4m`, `bt_drv`, `fmradio_drv`, `gps_drv` termuat bersih
   - Cek `/dev/vhci`, `/dev/rfkill`, `/dev/uhid` ada dengan permission yang tepat
2. **Bridge & HCI:**
   - Jalankan `stpbt_vhci --verbose`, pastikan log menerima controller ID `0xFF 0x00 ...` dan **tidak** meneruskannya ke `/dev/stpbt`
   - `rfkill list` (tidak soft-blocked)
   - `bluetoothctl list` menampilkan `hci0` dengan `BD_ADDR` valid (bukan `00:00:00:00:00:00` atau duplikat)
3. **Scan, Pair, Trust & Persistensi:**
   - Scan menemukan perangkat nyata di sekitar
   - Pairing sukses dengan agent aktif, diikuti auto-trust
   - **Reboot perangkat**, lalu verifikasi `/var/lib/bluetooth` tetap utuh dan perangkat masih terdaftar di `devices Paired`
4. **Uji HID nyata:**
   - Hubungkan keyboard atau mouse Bluetooth (bukan hanya status `Connected`), pastikan input masuk lewat `/dev/uhid`
5. **Guardrail workspace (setelah Phase 4):**
   - `powershell -ExecutionPolicy Bypass -File "01-ports-target\tools\check_hal_boundaries.ps1"`
   - `python "01-ports-target\tools\device_health_check.py" --host 192.168.7.2`
   - Cek `/run/os-gpu.log` (`0` baris `LAMBAT`)

---

## Urutan Eksekusi Aman

1. Inspeksi `hci_vhci.c`, `CONFIG_LOCALVERSION_AUTO`, opsi mount `/mnt/cache`, dan backup `boot.img`.
2. Eksekusi Phase 1 → `fastboot boot` → verifikasi `/proc/config.gz`, `uname -a`, `/dev/vhci`, dan `lsmod` 5 `.ko` sebelum `fastboot flash boot`.
3. Compile & uji manual `stpbt_vhci` sampai `hci0` muncul dan `BD_ADDR` valid.
4. Deploy bundel BlueZ/D-Bus (user `root`, `/run/dbus`, `--config-file`, `/var/lib/bluetooth` persisten) → uji scan, pair, trust, reboot, dan HID via CLI.
5. Implementasi `probe_radio()` fix + `radio/bt.rs` + `service.rs` + UI `Settings → Bluetooth` (terpisah dari `Speed Test`) → jalankan guardrail & health check.
