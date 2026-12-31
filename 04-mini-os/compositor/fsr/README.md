# FSR 1.0 Module (`04-mini-os/compositor/fsr/`)

Modul *standalone* **AMD FidelityFX FSR 1.0** (EASU + RCAS) berbasis **GLSL ES 3.00** untuk compositor Mini OS (`04-mini-os/compositor/`).
Saat ini terisolasi dan belum disambungkan ke `scene.c` agar build compositor yang sudah ada tetap aman.

## Struktur File
- `fsr.h` / `fsr.c` — API C mandiri (`fsr_compute_render_size`, `fsr_compute_constants`, `fsr_init`, `fsr_update_config`, `fsr_dispatch`, `fsr_destroy`). Tidak bergantung langsung pada loader luar; menerima tabel pointer fungsi `fsr_gl`.
- `shaders/fsr.vert` — Fullscreen triangle GLSL ES 3.00 tanpa VBO (`gl_VertexID`).
- `shaders/easu.frag` — Edge-Adaptive Spatial Upsampling (12-tap Lanczos2-approx berbasis `texelFetch`, 100% kompatibel GLES 3.0 tanpa perlu `textureGather` ES 3.1).
- `shaders/rcas.frag` — Robust Contrast-Adaptive Sharpening (5-tap cross + noise attenuation + anti-ringing lobe clamp).
- `bench/synthetic_fsr_test.py` — Synthetic test & benchmark harness (membandingkan Nearest vs Bilinear vs FSR EASU vs FSR EASU+RCAS).
- `bench/fsr_bench.c` & `bench/build_bench.ps1` — Benchmark hardware ARM64 standalone (35 KB single binary) untuk mengukur **GPU ms / p95 / Max FPS, CPU %, VmRSS RAM, GPU busy %, dan suhu °C** langsung di HP fisik.

## Validasi Toolchain
Jalankan dari root repo:

```powershell
# 1. Validasi shader GLSL ES 3.00
glslangValidator 04-mini-os\compositor\fsr\shaders\fsr.vert
glslangValidator 04-mini-os\compositor\fsr\shaders\easu.frag
glslangValidator 04-mini-os\compositor\fsr\shaders\rcas.frag

# 2. Kompilasi NDK ARM64 (strict warnings) + single binary fsr_bench
powershell -ExecutionPolicy Bypass -File 04-mini-os\compositor\fsr\bench\build_bench.ps1

# 3. Synthetic test (output gambar 4x crop di bench/out/)
python 04-mini-os\compositor\fsr\bench\synthetic_fsr_test.py
```

## Cara Menjalankan `fsr_bench` di HP Fisik
Kirim file `04-mini-os/compositor/fsr/out/fsr_bench` ke HP (cukup 1 file, shader sudah ter-embed), lalu jalankan:

```sh
chmod +x /tmp/fsr_bench
# Redmi 3S (Adreno 505, 720p):
GFX_EGL=adreno /tmp/fsr_bench 1280 720 200
# Redmi Note 8 Pro (Mali-G76, 1080p):
GFX_EGL=mali /tmp/fsr_bench 1920 1080 200
# Fallback system loader Android biasa:
GFX_EGL=system /tmp/fsr_bench 1280 720 200
```

## Ringkasan Hasil Synthetic Test (`sharpness=0.2`)

### Output `1280x720` (kelas layar Redmi 3S / HD)
| Preset | Input | Bilinear PSNR / SSIM / Sharp | FSR EASU+RCAS PSNR / SSIM / Sharp | Halo99.5 (Bil → FSR) |
|---|---|---|---|---|
| Ultra Quality | `986x554` | `27.18` / `0.9349` / `0.729` | **`28.22`** / **`0.9524`** / **`0.910`** | `0.234` → `0.220` |
| Quality | `854x480` | `26.39` / `0.9212` / `0.695` | **`27.09`** / **`0.9387`** / **`0.886`** | `0.326` → `0.249` |
| Balanced | `754x424` | `25.66` / `0.9072` / `0.646` | **`26.20`** / **`0.9243`** / **`0.826`** | `0.390` → `0.320` |
| Performance | `640x360` | `25.03` / `0.8895` / `0.626` | **`25.43`** / **`0.9059`** / **`0.834`** | `0.458` → `0.379` |

### Output `1920x1080` (kelas layar Redmi Note 8 Pro / FHD)
| Preset | Input | Bilinear PSNR / SSIM / Sharp | FSR EASU+RCAS PSNR / SSIM / Sharp | Halo99.5 (Bil → FSR) |
|---|---|---|---|---|
| Ultra Quality | `1478x832` | `28.87` / `0.9483` / `0.738` | **`29.88`** / **`0.9628`** / **`0.927`** | `0.228` → `0.243` |
| Quality | `1280x720` | `28.06` / `0.9369` / `0.709` | **`28.72`** / **`0.9510`** / **`0.917`** | `0.244` → `0.235` |
| Balanced | `1130x636` | `27.31` / `0.9242` / `0.651` | **`27.77`** / **`0.9378`** / **`0.837`** | `0.237` → `0.225` |
| Performance | `960x540` | `26.65` / `0.9127` / `0.643` | **`26.97`** / **`0.9259`** / **`0.867`** | `0.253` → `0.267` |

> **Catatan:** Waktu `CPU ms` di harness hanya mengukur referensi NumPy di Python (bukan performa GPU). Di GPU mobile GLES3 (Adreno / Mali), 2 pass fragment shader FSR 1.0 umumnya berjalan jauh di bawah budget 60 FPS (target < 1.5–2.5 ms di HP fisik).

## Catatan Koordinat Penting
`easu.frag` menggunakan `gl_FragCoord.xy` yang sudah berpusat di `(x + 0.5, y + 0.5)`. Oleh karena itu `uCon0.zw` bernilai `(-0.5, -0.5)`, bukan `(0.5 * sx - 0.5, 0.5 * sy - 0.5)`.

## Langkah Integrasi Berikutnya
1. Tambahkan `fast_cas.frag` (mode ringan **60 FPS** di semua GPU termasuk Adreno 505, **0 MB extra RAM**) dan `easu_fp16.frag` / `rcas_fp16.frag` (untuk GPU menengah/kencang seperti Mali-G76 `begonia`) ke `04-mini-os/compositor/`.
2. Import DMA-BUF frame app (`app_fd`) sebagai `GL_TEXTURE_2D` via `EGLImageKHR` di compositor, lalu panggil shader upscaler sebelum present.
3. Kirim pilihan mode (`Off` / `FastCAS` / `FSR FP16`) + `sharpness` dari UI Rust (`os-ui`) lewat IPC ke compositor C.

## Hasil Benchmark Nyata di Redmi 3S (`Adreno 505` @ `450 MHz`, `1280×720` Quality `854×480 → 1280×720`)
| Method | Avg (ms) | p95 (ms) | Max FPS | Extra FBO RAM | Speedup vs FSR fp32 |
|---|---|---|---|---|---|
| Bilinear (baseline) | `1.12` | `1.12` | `894.1` | `0 MB` | — |
| **`FastCAS 3tap` (FP16 3-tap)** | **`2.48`** | **`2.49`** | **`403.6`** | **`0 MB`** | **`33.2×`** |
| **`FastCAS Ultra` (FP16 5-tap no-sqrt)** | **`4.95`** | **`4.98`** | **`202.1`** | **`0 MB`** | **`16.6×`** |
| `FastCAS 5t` (FP16 5-tap CAS) | `5.40` | `5.43` | `185.2` | `0 MB` | `15.2×` |
| `EASU fp16` (`12× texture()`) | `28.13` | `28.16` | `35.6` | `0 MB` | `2.9×` |
| `EASU es31` (`12× textureGather()`) | `28.74` | `28.82` | `34.8` | `0 MB` | `2.9×` |
| `FSR fp16 + RCAS` | `34.90` | `35.01` | `28.7` | `3.52 MB` | `2.4×` |
| `FSR fp32 EASU` (awal) | `70.97` | `71.11` | `14.1` | `0 MB` | `1.2×` |
| `FSR fp32 EASU+RCAS` (awal) | `82.24` | `82.44` | `12.2` | `3.52 MB` | `1.0×` |

> **Kesimpulan Adreno 505:** Bottleneck utama ada di **tap/ALU throughput per output pixel** (bukan input bandwidth). `FastCAS 3tap` (`2.48 ms`, **+1.36 ms** di atas Bilinear, **0 MB** RAM ekstra) adalah sweet-spot terbaik untuk Redmi 3S (`403 FPS` max), sedangkan `FSR fp16+RCAS` cocok untuk GPU kelas menengah ke atas (mis. Mali-G76 `begonia`).

- **Live MDP5 Split-Screen Demo (`fsr_demo.c`, `360×640 → 720×1280p-60`)**: **`1198 frame / 20.01s = 59.9 FPS`** (vsync-locked stabil!).

## Benchmark 3D Nyata di Redmi 3S (`bench3d.c`, `Adreno 505` @ `450 MHz`)
Raymarched 3D terrain + grid + fog + lighting (mensimulasikan beban pixel shader berat game 3D):

| Mode | Render | Avg (ms) | FPS | vs FSR OFF |
|---|---|---|---|---|
| **FSR OFF (Native 100%)** | `720×1280` | `42.81` | **`23.4`** | `+0.0%` |
| **UltraQ 77% + `FastCAS 3tap`** | `554×986` | `27.90` | **`35.8`** | **`+53.4%`** |
| **Quality 67% + `FastCAS 3tap`** | `480×854` | `21.59` | **`46.3`** | **`+98.3%`** |
| **Balanced 59% + `FastCAS 3tap`** | `424×754` | `17.38` | **`57.5`** | **`+146.3%`** |
| **Perf 50% + `FastCAS 3tap`** | `360×640` | `13.23` | **`75.6`** | **`+223.5%`** |
| Quality 67% + Bilinear *(pembanding)* | `480×854` | `20.30` | `49.3` | `+110.9%` |

> Ongkos ketajaman `FastCAS 3tap` di atas Bilinear pada preset Quality cuma **`+1.29 ms`** (`20.30 → 21.59 ms`).
