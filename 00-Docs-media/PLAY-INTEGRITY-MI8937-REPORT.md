# Laporan Teknis: Play Integrity & TrustZone (`qseecom`) pada Mini OS + DockDroid (Mi8937 / `land`)

> Tanggal: 2026-12-31  
> Perangkat uji: **Xiaomi Redmi 3S (`land`, MSM8937, kernel 4.19.325)** — semua pengujian dilakukan dalam mode **`fastboot boot` (RAM-only, belum flash permanen)**.

---

## 1. Ringkasan Eksekutif (Fakta Inti)

| Target | Status Aktual | Alasan Teknis Pasti |
|---|---|---|
| **Root detection (`su` / Magisk)** | **Bersih (tidak terdeteksi)** | Tidak ada binary `su`, `/data/adb` kosong, `ro.debuggable=0`, `ro.secure=1`, `release-keys`, `user`. |
| **Play Store & Internet** | **Jalan** | `dock0` (`192.168.250.1/24`) ↔ `wlan0` NAT (`iptables-legacy`) normal (`0%` loss, DNS `1.1.1.1` normal). |
| **Play Protect certified** | **Dalam sinkronisasi GSF ID** | GSF Android ID telah didaftarkan di `https://www.google.com/android/uncertified/`. |
| **`MEETS_BASIC_INTEGRITY`** | **Merah (`X`)** | Fingerprint publik (`google/lynx/...:13/TQ3A.230901.001/10750268`) sudah di-revoke Google / tidak ada fingerprint privat Android 13 yang belum di-revoke. |
| **`MEETS_DEVICE_INTEGRITY`** | **Merah (`X`)** | Firmware TrustZone `land` MIUI 6.0 (`keystore.msm8937.so` + `keymaster.mbn`) adalah **Keymaster 1.0 (`keymaster1_device`)** — **tidak memiliki `attest_key`**. ROM LineageOS 18.1 Mi8937 juga memakai software Keymaster (`libsoftkeymasterdevice.so`). |
| **`MEETS_STRONG_INTEGRITY`** | **Merah (`X`)** | Bootloader Redmi 3S (`land`) tidak mendukung custom AVB 2.0 key untuk re-lock bootloader dengan OS kustom. |

---

## 2. Arsitektur yang Sudah Berjalan (Terverifikasi Live)

```mermaid
flowchart TD
    A["Mini OS Host (os-init)<br/>mknod /dev/qseecom (234,0)"] --> B["DockDroid Container (lib.rs)<br/>bind /dev/qseecom (0666)"]
    B --> C["Partisi TrustZone<br/>/dev/block/bootdevice/by-name/<br/>ssd, cmnlib, cmnlib64, keymaster"]
    C --> D["keymaster-overlay<br/>/vendor/bin/qseecomd (PID 532)"]
    D --> E["qseecomd membuka 5 FD /dev/qseecom<br/>+ /dev/block/bootdevice/by-name/ssd"]
    E --> F["Android 13 Container<br/>verifiedbootstate=green, flash.locked=1<br/>release-keys, user"]
```

---

## 3. Perubahan Kode yang Sudah Dibuat & Di-build

1. **`04-mini-os/crates/os-init/src/sys.rs`**
   - Auto `mknod /dev/qseecom` (`0660`) dengan membaca major:minor dari `/sys/class/qseecom/qseecom/dev`.
2. **`02-dockdroid/crates/dockdroid-container/src/lib.rs`**
   - Passthrough opsional `/dev/qseecom` (`0666`) ke dalam container.
   - Pembuatan otomatis node blok `/dev/block/bootdevice/by-name/{ssd,keymaster,cmnlib,cmnlib64}` dari `/sys/class/block/*/uevent` (`PARTNAME=`).
   - Masking `androidboot.verifiedbootstate=orange`/`yellow` → `green` di `/proc/cmdline` container.
   - Menambahkan `"keymaster-overlay"` ke daftar overlay otomatis.
3. **`04-mini-os/crates/os-init/src/android/session.rs`**
   - Memanggil `os.clear_android_launching()` saat frame Android pertama diterima agar overlay loading `"membuka"` (`45%`) tidak tertahan.
4. **`02-dockdroid/android-runtime/arm64/dockdroid.prop`**
   - Menambahkan `ro.secure=1`, `ro.build.tags=release-keys`, `ro.build.type=user`, `ro.boot.verifiedbootstate=green`, `ro.boot.flash.locked=1`, `ro.boot.vbmeta.device_state=locked`.
   - Menyeragamkan `ro.*.build.tags`, `ro.*.build.type`, dan `ro.*.build.fingerprint` di semua 6 partisi (`build`, `system`, `system_ext`, `vendor`, `odm`, `vendor_dlkm`) sehingga dialog `"Android System — There's an internal problem with your device"` hilang.
   - **Catatan**: override `Pixel 7a` (`google/lynx/...:13/TQ3A.230901.001/10750268`) **sudah dikembalikan** ke `waydroid/lineage_waydroid_arm64/...:user/release-keys` karena menyebabkan `Auth: BAD_AUTHENTICATION` (*"Something went wrong"*) di Play Store.

---

## 4. Fakta Hasil Audit Blob ROM (Agar Tidak Diulang)

1. **LineageOS 18.1 (`lineage-18.1-20261205-UNOFFICIAL-Mi8937_4_19.zip`)**:
   - `qseecomd` + `libQSEEComAPI.so` + `libdrmfs.so` + `librpmb.so` + `libssd.so` + `libdrmtime.so` + `libtime_genoff.so` **berjalan mulus di dalam Android 13**.
   - `android.hardware.keymaster@3.0-impl.so` & `libkeymaster3device.so` **hanya software Keymaster** (menautkan `libsoftkeymasterdevice.so`, `libpuresoftkeymasterdevice.so`, `libsoft_attestation_cert.so`, **tidak** menautkan `libQSEEComAPI.so`).
   - Tersimpan di `01-ports-target/devices/mi8937/vendor-blobs/keymaster-overlay/`.
2. **MIUI 10 Global Stable (`land_global_images_V10.2.2.0.MALMIXM.tgz`)**:
   - Berhasil diunduh dari mirror resmi Xiaomi `cdnorg.d.miui.com` (domain `bigota.d.miui.com` membalas `403`).
   - Diekstrak ke `01-ports-target/devices/mi8937/vendor-blobs/keymaster-miui/` (`keymaster.mbn`, `cmnlib.mbn`, `cmnlib64.mbn`, `keystore.msm8937.so`, `libkeymaster1.so`, `libkeymaster_messages.so`, `qseecomd`, `libQSEEComAPI.so`, `libdrmfs.so`).
   - Hasil `strings keystore.msm8937.so`: **adalah `keymaster1_device` (Keymaster 1.0)** dengan **0 string `attest`** (tidak mendukung hardware key attestation; fitur `attest_key` baru ada di Keymaster 2.0/Android 7.0+).
   - `qseecomd` versi MIUI 6.0 keluar dengan `RC=255` di Android 13 (ketidakcocokan bionic/libutils). Gunakan `qseecomd` dari LineageOS 18.1.

---

## 5. Catatan Debugging Penting untuk Dev / Agent Berikutnya

- **Jangan gunakan `nsenter -t <pid> -m /system/bin/...`** lewat USB RNDIS (`172.16.42.1:2323`) jika sering hang — akses filesystem container langsung lewat **`/proc/<pid>/root/...`** dari host.
- **Jangan menghapus `databases/` & `shared_prefs/`** milik `com.google.android.gsf` / `com.google.android.gms` / `com.android.vending` setelah GSF ID didaftarkan — cukup bersihkan `cache/` saja agar GSF ID tidak berubah.
- **Tabel partisi TrustZone Redmi 3S (`land`)**:
  - `ssd` = `mmcblk0p3` (`179:3`)
  - `cmnlib` = `mmcblk0p39` (`259:7`)
  - `cmnlib64` = `mmcblk0p41` (`259:9`)
  - `keymaster` = `mmcblk0p43` (`259:11`)
- **Untuk Play Integrity hijau `DEVICE`/`STRONG` secara sah di masa depan**: gunakan perangkat target dengan **Keymaster 3.0/4.0 atau KeyMint hardware asli** + dukungan **AVB 2.0 custom key** (re-lock bootloader untuk rilis produksi). Infrastruktur `/dev/qseecom` + `qseecomd` + `bootdevice/by-name/*` yang sudah dibangun di repo ini dapat langsung dipakai ulang.

---

## 6. Panduan Solusi Praktis: Pendaftaran GSF ID (Play Store Resmi)

Agar Play Store & Google Play Protect berjalan tanpa peringatan *"This device isn't Play Protect certified"* di perangkat custom OS:

1. **Pastikan Play Store & GMS sudah sempat dibuka** sehingga `gservices.db` terbentuk di:
   ```
   /var/lib/dockdroid/data/data/com.google.android.gsf/databases/gservices.db
   ```
2. **Ambil GSF Android ID** (di HP tidak ada binary `sqlite3`, jadi tarik file via `nc` ke laptop lalu baca pakai Python `sqlite3`):
   - Query SQL:
     ```sql
     SELECT name, value FROM main WHERE name='android_id';
     ```
   - *(Contoh pada sesi uji ini: `3650359451422726238` — jangan di-commit/disebarkan untuk unit produksi milik user.)*
3. **Daftarkan GSF ID ke Google**:
   - Buka: https://www.google.com/android/uncertified/
   - Login akun Google, masukkan GSF Android ID, selesaikan CAPTCHA, klik **Register**.
4. **Sinkronisasi setelah daftar**:
   - **Jangan** menghapus `databases/` atau `shared_prefs/` milik `com.google.android.gsf` / `com.google.android.gms` / `com.android.vending` (agar GSF ID tidak berubah).
   - Cukup bersihkan `cache/` lalu restart Play Store:
     ```sh
     rm -rf /var/lib/dockdroid/data/data/com.android.vending/cache/* /var/lib/dockdroid/data/data/com.google.android.gms/cache/*
     ```
   - Tunggu **5–30 menit** (maksimal 24 jam) hingga server Google selesai sinkronisasi.
5. **Alternatif tanpa Play Store**: gunakan **Aurora Store** (download APK resmi langsung dari server Google Play).

