---
name: kadar-ui-porting
description: Aturan, token desain, batas CSS mini-view-build, pola uji cepat (~25 detik), dan standar porting 1:1 dari 00-Docs-media/design-preview/Source of truth KADAR UI (kadar.src.html, panduan.src.html) ke Rust OS (crates/os-ui/ui/*.html + src/mini/kadar/*.rs). Gunakan setiap kali membuat, merapikan, atau menguji layar UI Kadar.
---

# Kadar UI Porting Guide (Source of Truth)

## Sumber Acuan (Jangan Diubah)
- `00-Docs-media/design-preview/Source of truth KADAR UI/kadar.src.html` (dan `kadar.html`)
- `00-Docs-media/design-preview/Source of truth KADAR UI/panduan.src.html` (dan `panduan.html`)
- Dokumen pendukung: `00-Docs-media/docs/10`, `11`, `12`, `13`.

## Prinsip Utama
1. **Frontend saja dulu**: tampilan, sentuhan, dan gerak. Jangan menambah backend/penyimpanan baru tanpa diminta.
2. **Tanpa data karangan di OS asli**: layar yang belum ada datanya tampil kosong jujur. Data contoh untuk membandingkan piksel 1:1 **hanya** ditaruh di `#[cfg(test)] fn potret(&self, os: &mut MiniOs, keadaan: &str)`.
3. **Satu sumber desain (responsif multi-resolusi)**: gunakan `display: flex`, `display: grid`, `gap`, `padding`/`margin`, `flex: 1`, dan `left`/`right`/`top`/`bottom`. Hindari `top: <N>px` kaku kecuali header/deck standar yang sesuai prototype.
4. **Jangan sentuh**: HP fisik (tanpa izin), folder `platform/`, atau `git push` (tanpa diminta). Commit hanya file milik sendiri.

## Token Desain (`crates/os-ui/ui/token.css`)
- Warna (tema gelap aksen biru):
  - `--base`: `#16171b`, `--card`: `#212227`, `--fg`: `#ffffff`
  - `--sec`: `#b8bcc6`, `--ter`: `#7a7f8b`, `--bad`: `#ff99a4`
  - `--acc`: `#60cdff`, `--on`: `#071018`, `--acc14`: `#20303a`, `--acc34`: `#2f5569`
  - Bar progres screen-time / notifikasi (`track(..., n=34)`) **memakai `--acc34`**, bukan `--acc`.
- Radius (dari `kadar.src.html`):
  - `--r-sel`: `5px` (baris daftar, sel)
  - `--r-petak`: `7px` (tile, kartu notifikasi)
  - `--r-tombol`: `14px` (tombol, kartu taskview, quick tile)
  - `--r-lembar`: `20px` (bottom sheet)
  - `--r-layar`: `26px` (frame ponsel)
- Ukuran standar:
  - `.hd`: `left: 24px; right: 24px; top: 38px; font-size: 20px; letter-spacing: -0.2px;`
  - `.deck`: `left: 12px; right: 12px; bottom: 30px; height: 56px; display: flex; gap: 6px;`
  - `.k`: `height: 56px; min-width: 56px; border-radius: 14px; background: var(--card);`
  - `.q`: `font-size: 12px; color: var(--sec); line-height: 1.25;`
  - Ikon keadaan kosong: `width: 96px; height: 96px; color: var(--ter);`
- Multi-resolusi: `crates/mini-view/src/lib.rs` memakai `SKALA` (`2.0` untuk 720×1280 → 360×640 CSS px). `susun()` sudah menerima `lebar` & `tinggi` dinamis.

## Kemampuan `crates/mini-view-build`
Didukung saat ini:
- `display: flex`, `display: grid` + `grid-template-columns: repeat(N, 1fr)`, `grid-auto-rows: <N>px`, `grid-column: span N`, `grid-row: span N`
- `position: relative | absolute`, `z-index: <int>`
- `flex-direction: row | column`, `flex: 0 | <N>`, `flex-shrink: <N>`, `flex-wrap: wrap`
- `justify-content: center | flex-start | start | flex-end | space-between`, `justify-items: center | start | end`
- `align-items: center | start | flex-start | flex-end`, `align-self: center`, `place-items: center`
- `gap`, `left`, `right`, `top`, `bottom`, `inset` (1–4 nilai), `width`, `height`, `min-width`, `min-height`, `max-width`
- `margin` / `padding` 1, 2, 3, atau 4 nilai, serta sisi terpisah (`-top`, `-right`, `-bottom`, `-left`)
- `background` (`var(--*)` atau `linear-gradient(to bottom | to right, var(--a), var(--b))`), `color` (`var(--*)`), `border-radius` (1 atau 4 sudut, `px` / `var(--r-*)`), `border`, `border-top`, `border-color`, `outline` + `outline-offset`, `box-shadow` (`inset` & drop-shadow ringan berlapis), `filter: brightness(N)`, `opacity`, `overflow: hidden`
- Animasi CSS: `@keyframes` (`opacity`, `translate`, `scale`, `transform: scale/scaleX/scaleY/translateX/translateY/rotateX/none`, termasuk keyframe tunggal `from`/`to`) + `animation` (durasi, tunda, `infinite`, `alternate`, `forwards`, `linear`/`ease`/`ease-out`/`ease-in-out`/`cubic-bezier`) + `data-delay` (jeda dinamis per item `data-for`), pewarisan transformasi & opacity induk → anak, `translate`, `transform-origin`, `transition`/`perspective` (diterima aman). `os-ui` otomatis menggerakkan layar 60 FPS saat ada animasi aktif!
- Pemilih `:active` (override `background`, `color`, `opacity`, `z-index`, `filter: brightness(N)`)
- `font-size`, `font-weight`, `font-style`, `font-family`, `font` (`inherit` / `<size>px/<lh>`), `line-height`, `letter-spacing`, `font-variant-numeric: tabular-nums`, `text-align: center`, `text-overflow: ellipsis`, `text-decoration: line-through`, `white-space: normal | pre-wrap`, `overflow-wrap`
- Token tambahan di `token.css`: `--r-sel`, `--r-petak`, `--r-tombol`, `--r-lembar`, `--r-layar`, `--line`, `--out`.
- Properti khusus browser (`cursor`, `pointer-events`, `touch-action`, `user-select`, `color-scheme`, `isolation`, `box-sizing`, `background-repeat`) serta blok `@media`/`@font-face` diabaikan aman.
- Hasil generate: 1 berkas per layar di `$OUT_DIR/layar/<nama>.rs`, di-include lewat `$OUT_DIR/layar.rs`.
- Catatan: tinggi otomatis teks (`tinggi == auto()`) sudah otomatis menambahkan `padding-top + padding-bottom` (`box_sizing: BorderBox`).

## Belum Didukung `mini-view-build`
- `content` (khusus `::before`/`::after`), `src` (`@font-face`), pseudo-class selain `:active` (seperti `:hover`).
- Jangan memakai properti di atas di `ui/*.html` sebelum ditambahkan ke `crates/mini-view-build/src/lib.rs`.

## Alur Kerja Porting & Uji Cepat
Selalu gunakan toolchain **GNU** (`debug = 0` sudah disetel di `04-mini-os/Cargo.toml`) agar tidak terkena `os error 193`:

1. **Iterasi tampilan cepat (hot-reload):** jalankan `04-mini-os\tools\Dev-Hot-Reload.bat`. Watcher otomatis memantau `crates\os-ui\ui` dan `crates\os-ui\src` lalu me-rebuild `os-ui-hot` dengan feature `contoh`.
2. **Uji banding piksel 1:1:**

```powershell
$env:RUSTUP_TOOLCHAIN="stable-x86_64-pc-windows-gnu"
python "04-mini-os\tools\uji_kadar.py" <nama_layar...>
```

- `uji_kadar.py` otomatis memakai profile `dev` dan meng-cache `<nama>.mockup.png` berdasarkan sidik SHA-256 (`kadar.html`, `uji_kadar.py`, dan `tools/kadar/<nama>.py`). Tambahkan `--ms` hanya bila ingin mengukur kecepatan (`ukur`).
- Untuk layar baru, selalu cek `crates/os-ui/build.rs` (sudah memancarkan `cargo:rerun-if-changed=src/mini/kadar`).
- **Sebelum melaporkan angka K2, WAJIB buka `tools/out/kadar/<nama>.png`** (`mockup | OS | beda`) untuk memastikan kedua sisi menampilkan layar yang sama.

## Pola `tools/kadar/<nama>.py`
- Gunakan selector unik di `kadar.html` (mis. `[aria-label="Sort by use"]` untuk `allapps`, `[aria-label="Search everything"]` untuk `search`, `[data-a="qx:1"]` untuk `panel`).
- Bila perlu mengklik tombol agar masuk ke layar target, **selalu** ambil handle dulu:
  ```python
  hp = h.buka('<selector>')
  el = hp.element_handle()
  h.ketuk(el, '<data-a>')
  h.foto(el)
  ```
- Untuk layar dengan `lapisan()` rendah yang bisa tertutup Timer di `Hp::baru()`, pastikan jembatan punya `fn lapisan(&self) -> u8 { 1 }` (atau `potret()` mematikan app lain).

## Cara Membaca K2 (Jujur & Realistis)
- `uji_kadar.py` membandingkan Edge (DirectWrite/ClearType) vs Rust (`fontdue`/`swash`).
- **0.00%** tidak mungkin tercapai antar rasterizer font berbeda.
- **~0.5%–1.5% (hanya tepi huruf merah, nol kotak/bar/ikon merah)** = secara kode & layout sudah **1:1**.
- **> 2% (ada kotak/bar/ikon merah)** = masih ada beda nyata di kode/CSS/data uji yang harus diperbaiki.
