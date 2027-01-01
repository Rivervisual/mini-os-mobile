# Rencana Arsitektur Keamanan — Mi8937 Rust OS + DockDroid

**Prinsip Utama:** *External-Hardened, Owner-Sovereign*  
OS harus tahan serangan dari luar (jaringan, Wi-Fi, internet, APK/payload asing), sementara **pemilik fisik perangkat** tetap memegang kontrol penuh atas device (termasuk akses root lokal, debug, dan inspeksi RAM container).

---

## 1. Status Baseline Saat Ini (`sec_bench.py`)

Terverifikasi langsung di perangkat `192.168.7.2:23` menggunakan [sec_bench.py](file:///e:/1.%20Project/031%20Xiaomi%203S/01-ports-target/tools/sec_bench.py):

- **Skor:** `19/19 PASS | 0 WARN | 0 FAIL`
- **Hardening yang sudah aktif:**
  - `kernel.randomize_va_space = 2` (ASLR penuh)
  - `kernel.unprivileged_bpf_disabled = 1`
  - `fs.protected_symlinks = 1`, `fs.protected_hardlinks = 1`
  - `net.ipv4.conf.all.rp_filter = 1`
  - Kernel config: `CONFIG_STRICT_KERNEL_RWX=y`, `CONFIG_RANDOMIZE_BASE=y`, `CONFIG_ARM64_PAN=y`, `CONFIG_SECCOMP=y`, `CONFIG_CC_STACKPROTECTOR_STRONG=y`
  - Mount flags: `/tmp` dan `/run` memakai `rw,nosuid,nodev,relatime`
  - Permission socket: `/run/dockdroid/ctl` & `/run/dockdroid/notif.sock` → `srw-rw----` (`0o660`)
  - `0` binary SUID/SGID di `/bin`, `/sbin`, `/usr/bin`, `/usr/sbin`
  - Tidak ada port TCP listen di `/proc/net/tcp` (selain jalur dev USB RNDIS)
- **Hak pemilik fisik tetap terbuka:** `kernel.kptr_restrict = 0`, `kernel.dmesg_restrict = 0`.

---

## 2. Model Arsitektur Target (5 Pilar)

```mermaid
flowchart TD
    A["1. Hardware & Kernel Modern<br/>(Naik dari 4.19 ke 6.x + Rust-for-Linux + IOMMU)"] --> B["2. Immutable Rust System OS<br/>(Read-Only + Signed Build Hash / dm-verity)"]
    B --> C["3. Strict Syscall Gatekeeper<br/>(Seccomp Allowlist per-app / microVM)"]
    C --> D["4. Per-App Encrypted Vault & Zeroize<br/>(Kunci terpisah + hapus RAM saat app tutup)"]
    D --> E["5. Owner Debug Gate<br/>(Akses penuh RAM/Root hanya lewat jalur fisik/lokal)"]
```

### Pilar 1 — Kernel & Hardware Hardening
- Kernel 4.19 sudah EOL upstream; jangka panjang rencanakan migrasi ke kernel LTS 6.1/6.6+.
- Aktifkan hardening modern bila didukung platform (CFI, Shadow Call Stack, `hardened_malloc`, modul Rust-for-Linux).

### Pilar 2 — Immutable Rust System OS
- Bungkus `os-init`, `compositor`, `dockdroid`, dan config sistem dalam image **read-only (`ro`)**.
- Gunakan manifest SHA-256 / signature build asli saat boot: file atau binary asing yang tidak cocok langsung ditolak.
- Terapkan `noexec,nosuid,nodev` di partisi temp/data yang tidak membutuhkan eksekusi binary.

### Pilar 3 — Strict Syscall Gatekeeper & Isolasi
- Perketat **seccomp-BPF allowlist** untuk container DockDroid agar hanya syscall yang dibutuhkan yang boleh turun ke kernel.
- Isolasi aplikasi sensitif (mis. `YES CHAT`) di sandbox/container terpisah.
- Tambahkan **firewall egress** per-app/container untuk mencegah eksfiltrasi data ke internet.

### Pilar 4 — Per-App Encrypted Vault & Zeroize RAM
- Enkripsi data aplikasi di disk (`ChaCha20-Poly1305` / `AES-256-GCM`) dengan kunci unik per-app di layer Rust.
- Saat aplikasi ditutup, lakukan **zeroize** pada kunci dan buffer sensitif di RAM.

### Pilar 5 — Owner-Sovereign Debug Gate
- Tutup shell dev (telnet `:23`) secara otomatis di luar mode dev.
- Akses root penuh dan inspeksi RAM container tetap terbuka khusus untuk pemilik fisik melalui jalur lokal/USB terautentikasi.

---

## 3. Langkah Terdekat (Prioritas di Mi8937)

1. Verifikasi isolasi namespace (`pid`, `mnt`, `uts`, `ipc`, `net`) container DockDroid di `sec_bench.py`.
2. Mount area sistem `minios` sebagai `ro` (read-only) saat runtime normal.
3. Tambah pengecekan manifest SHA-256 binary resmi `os-init` / `dockdroid` saat boot.
4. Batasi/matikan telnet `:23` otomatis ketika bukan mode dev.
5. Tambah audit berkala dependency & binary (`cargo audit`, `checksec`).
