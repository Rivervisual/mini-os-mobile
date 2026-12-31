# Mini OS (`04-mini-os`)

Proyek pengembangan Sistem Operasi berbasis **Rust** untuk perangkat Android ARM64 (target referensi utama: **Xiaomi Redmi 3S** / `land` / `Mi8937`).

## Struktur Folder

- `../00-Docs-media/docs/` — Dokumentasi arsitektur, strategi dual boot, anti-brick, dan rencana perbaikan ([15-plan-perbaikan-arsitektur.md](../00-Docs-media/docs/15-plan-perbaikan-arsitektur.md)).
- `compositor/` — Server render GPU (EGL/GLES2 + MDP5; backend non-MDP5 disiapkan di `display_hwc.c`).
- `crates/mini-gfx/` — Protokol & `DrawList` GPU.
- `crates/mini-ui-kit/` & `crates/mini-view/` — Komponen dan kompilator tampilan UI Kadar.
- `crates/os-hal/` — Hardware Abstraction Layer berbasis profil `device.toml` dan kontrak `os-hal::ports`.
- `crates/os-ui/` — Shell & app bawaan Mini OS.
- `crates/os-init/` — Supervisor `PID 1` dan proses utama Mini OS (`aarch64-unknown-linux-musl`).
- `tools/e2e/` — Skrip uji E2E lewat USB RNDIS (`smoke_test_rndis.py`, `uji_app.py`).

## Perintah Cepat

```powershell
# Build & uji host
cargo +stable-x86_64-pc-windows-gnu test -p os-hal -p os-ui

# Build image boot Redmi 3S (cepat untuk uji RAM)
..\01-ports-target\devices\mi8937\scripts\build-mi8937-boot.ps1 -Fast

# Build image boot RELEASE final
..\01-ports-target\devices\mi8937\scripts\build-mi8937-boot.ps1
```
