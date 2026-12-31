# DockDroid

Runner container Android **ringan dan cepat, 100% Rust** (tanpa Python, tanpa LXC).
Target: Linux aarch64 mobile; perangkat uji utama Xiaomi Redmi 3S (msm8937, 2 GB RAM, kernel 4.19).

> Status: **Aktif di Redmi 3S fisik** — DockDroid sudah berjalan penuh di Xiaomi Redmi 3S (`land`,
> kernel 4.19, 2 GB RAM, 64-bit-only) dengan `cgroup.freeze` v2, `BINDER_FREEZE` PID namespace fix,
> `/proc/<pid>/reclaim` zram, Minimal GApps overlay, serta orkestrasi CLI (`up`, `launch`, `status`, `stop`).
> Teruji **10/10 PASS** pada `smoke_test_rndis.py` (RAM boot & flash eMMC permanen).

## Hasil Benchmark: DockDroid vs Runtime Lama (Python + LXC)

Diukur di VM x86_64 yang sama (QEMU + WHPX, Linux 6.12.22, 2 GB RAM, 4 vCPU, `-snapshot`, Weston headless `pixman`, image Android 13 identik):

| Metrik | Runtime Lama (Python + LXC) | DockDroid (default) | DockDroid (+ Low-RAM + `--strip-lite`) |
|---|---|---|---|
| Ukuran binary runner | Python 3.14 + LXC 7.0 | 441 KB (static musl) | **451 KB** (+ `dockdroid-net`) |
| **PSS runner host** | **52,4 MB** (`python3` 50,8 + `lxc-start` 1,6) | 0,43 MB | **0,35 MB (356 KB)** |
| Waktu ke `sys.boot_completed=1` | 14,2 s | **7,4 s** | **8,3 s** |
| **RAM Android terpakai** | 773 MB | 765 MB | **667 MB (−106 MB)** |
| **RAM total terpakai** | 794 MB | 781 MB | **689 MB (−105 MB)** |
| CPU idle (aktif) | 0,08% | — | **0,18%** |
| CPU saat frozen | 0,00% | 0,00% | **0,03%** |

> Peluang hemat tambahan: **HOME stub APK** untuk menggantikan `com.android.launcher3` (~113 MB) dan build `system.img` **64-bit only** untuk membuang `zygote` 32-bit (~62 MB).

## Menjalankan di WSL2 (WSLg Native)

```powershell
.\Run-DockDroid-WSL2.bat       # DockDroid + Brave langsung ke WSLg (tanpa QEMU)
```

## Struktur

| Crate | Fungsi |
|---|---|
| `dockdroid-core` | Logika murni: config, protokol, `Policy` freeze/thaw (diuji unit) |
| `dockdroid-container` | clone namespaces, loop mount ro (`ext4`/`erofs`), `--strip-lite`, bind device, `pivot_root` |
| `dockdroid-power` | freezer cgroup v1/v2 otomatis, reclaim, ZRAM, PSI |
| `dockdroid-display` | kanal kontrol fokus single-app (piksel langsung HWC guest ke compositor via dmabuf) |
| `dockdroid-notify` | notifikasi guest (FCM/microG) ke host |
| `dockdroid-net` | `veth` + IPv4 host + `ip_forward` via raw `AF_NETLINK` (tanpa `ip`/`iptables`) |
| `dockdroid-cli` | binary `dockdroid` (`--system`, `--vendor`, `--data`, `--prop`, `--wayland-sock`, `--strip-lite`, `--net`) |
| `dockdroid-selftest` | binary `dd-selftest`: PID 1 + penguji + init guest untuk uji QEMU |
| `agent/` | sisi guest Android (belum ada) |

## Build & uji

```powershell
cargo test -p dockdroid-core -p dockdroid-power -p dockdroid-net  # uji unit di host (13/13)
cargo check --workspace --target aarch64-unknown-linux-musl
cargo build -p dockdroid-cli --release --target aarch64-unknown-linux-musl
```

## Benchmark RAM (di perangkat)

```sh
sh tools/bench-ram.sh        # PSS runner DockDroid & status RAM sistem
```

Dokumentasi: [docs/architecture.md](docs/architecture.md)
