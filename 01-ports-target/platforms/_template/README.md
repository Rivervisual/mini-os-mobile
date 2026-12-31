# Template Platform / Chipset Baru (`platforms/_template/`)

> **ATURAN UNTUK AI AGENT & DEVELOPER:**
> - **1 folder per chipset (SoC)**, bukan per model HP. Kalau 2 HP memakai SoC sama (mis. Redmi 3S `land` & Redmi 4X `santoni` sama-sama `qcom-msm8937`), **pakai bersama** — jangan duplikasi folder `platforms/`.
> - Saat menambah chipset baru, salin folder ini menjadi `01-ports-target/platforms/<vendor>-<soc>/` (contoh: `qcom-msm8937`, `mtk-mt6785`).
> - Contoh nyata yang sudah aktif: `../qcom-msm8937/`.

## Arsitektur Wajib Per Platform

```text
01-ports-target/platforms/<vendor>-<soc>/
├── README.md                  ← Info SoC, arsitektur, versi kernel, catatan build
└── kernel/
    ├── SUMBER.txt             ← Sumber repo kernel + commit SHA + folder patch
    ├── config                 ← Kernel .config (fitur wajib Mini OS + DockDroid)
    ├── build.sh               ← Skrip build kernel (clang/lld/make)
    └── patches/               ← Patch berurutan per repo
        └── kernel/
            └── .gitkeep
```

*(Output build seperti `dtb.bin`, `Image`, `Image.gz-dtb` hanya disimpan bila diperlukan untuk packing; jangan commit source tree kernel ratusan MB.)*
