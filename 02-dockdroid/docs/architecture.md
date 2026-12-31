# Arsitektur DockDroid

```mermaid
flowchart TD
    CLI["dockdroid (CLI)"] --> CORE["core: Config, Policy, protokol"]
    CLI --> CT["container: namespaces, pivot_root"]
    CLI --> PW["power: freezer, ZRAM, PSI"]
    CLI --> DP["display: kanal fokus"]
    CLI --> NF["notify: notif.sock"]
    CT --> G["Guest Android"]
    G --> HWC["HWC klien Wayland (dmabuf ION)"]
    HWC --> SH["Compositor shell host"]
    G --> AG["agent NotificationListener"]
    AG --> NF
    SH -->|"F/B/C event"| DP
    DP --> CORE
    CORE -->|"Freeze/Thaw"| PW
```

## Keputusan desain
- **Kernel 4.19 tidak punya `cgroup.freeze`**: backend otomatis v1 `freezer.state`.
- **Runner tidak menyentuh piksel**: HWC guest langsung ke compositor (zero-copy), runner hanya kontrol.
- **Tanpa tokio/clap/serde**: RAM runner minimal.
- **Policy murni** (waktu disuntik) agar logika daya bisa diuji tanpa kernel.
- Push FCM berjalan di guest: freeze sebaiknya per-aplikasi, GmsCore tidak dibekukan, atau thaw berkala.

## Peta jalan
1. Scaffold + logika inti (selesai)
2. Uji QEMU dengan rootfs uji (selesai; v2 freezer teruji, **v1 `freezer.state` belum** karena kernel uji 6.12)
3. `dockdroid-net` (netlink veth/NAT), `dockdroid-image`, subperintah CLI
4. HWC/gralloc Wayland + agent guest
5. Benchmark performa + dokumentasi
