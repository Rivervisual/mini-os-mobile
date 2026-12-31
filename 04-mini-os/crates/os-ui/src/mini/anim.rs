//! Compositing murah untuk transisi: geser layer (memcpy per baris) dan zoom kartu (nearest neighbor).

use crate::canvas::Backbuffer;
use mini_gfx::{flat, DrawList, Source};

#[derive(Debug, Clone, Copy)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub fn new(x: i32, y: i32, w: i32, h: i32) -> Self {
        Self { x: x as f32, y: y as f32, w: w as f32, h: h as f32 }
    }

    pub fn lerp(a: Rect, b: Rect, t: f32) -> Rect {
        let l = |p: f32, q: f32| p + (q - p) * t;
        Rect { x: l(a.x, b.x), y: l(a.y, b.y), w: l(a.w, b.w), h: l(a.h, b.h) }
    }
}

/// Jalankan `f(pita, baris_pertama)` atas pita-pita horizontal, dibagi ke semua core.
/// Stack thread sengaja kecil: `os-init` memakai `mlockall`, jadi stack 2 MB bawaan
/// akan dikunci ke RAM setiap frame.
fn par_bands(rows: &mut [u32], width: usize, y0: i32, f: impl Fn(&mut [u32], i32) + Sync) {
    const BAND: usize = 32;
    static CORES: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    let cores = *CORES.get_or_init(|| std::thread::available_parallelism().map_or(1, |n| n.get()).min(8));
    if cores < 2 || width == 0 || rows.len() <= width * BAND * 2 {
        f(rows, y0);
        return;
    }
    // Pita diambil bergantian agar core lambat tidak menahan core cepat.
    let queue = std::sync::Mutex::new(rows.chunks_mut(width * BAND).enumerate());
    let work = || loop {
        let next = queue.lock().map(|mut q| q.next()).unwrap_or(None);
        let Some((i, band)) = next else { break };
        f(band, y0 + (i * BAND) as i32);
    };
    std::thread::scope(|scope| {
        for _ in 1..cores {
            // Gagal membuat thread bukan masalah: pitanya dikerjakan thread lain.
            let _ = std::thread::Builder::new().stack_size(128 * 1024).spawn_scoped(scope, &work);
        }
        work();
    });
}

/// Sumber GPU untuk sebuah buffer: lapisan bila isinya daftar gambar, selain itu gambar piksel.
fn source_of(list: &mut DrawList, src: &Backbuffer) -> Source {
    match &src.list {
        Some(layer) => list.layer(layer),
        None => DrawList::image(&src.pixels, src.width, src.height),
    }
}

/// Salin `src` ke `dst` dengan offset. Ukuran keduanya harus sama.
pub fn copy_offset(dst: &mut Backbuffer, src: &Backbuffer, dx: i32, dy: i32) {
    let (w, h) = (dst.width, dst.height);
    if src.width != w || src.height != h {
        return;
    }
    if let Some(list) = &mut dst.list {
        let source = source_of(list, src);
        list.quad(source, (0, 0, w, h), flat(dx as f32, dy as f32, w as f32, h as f32), 0, 255, true);
        return;
    }
    let x0 = dx.max(0);
    let x1 = (w + dx).min(w);
    if x1 <= x0 {
        return;
    }
    let len = (x1 - x0) as usize;
    for y in dy.max(0)..(h + dy).min(h) {
        let d = (y * w + x0) as usize;
        let s = ((y - dy) * w + (x0 - dx)) as usize;
        dst.pixels[d..d + len].copy_from_slice(&src.pixels[s..s + len]);
    }
}

#[inline]
fn mix(s: u32, d: u32, a: u32) -> u32 {
    let ia = 256 - a;
    let rb = (((s & 0x00FF_00FF) * a + (d & 0x00FF_00FF) * ia) >> 8) & 0x00FF_00FF;
    let g = (((s & 0x0000_FF00) * a + (d & 0x0000_FF00) * ia) >> 8) & 0x0000_FF00;
    0xFF00_0000 | rb | g
}

/// Gambar seluruh `src` ke dalam kotak `r` (sudut membulat `radius`, transparansi `alpha`).
pub fn blit_scaled(dst: &mut Backbuffer, src: &Backbuffer, r: Rect, radius: i32, alpha: u8) {
    if let (Some(list), Some(layer)) = (&mut dst.list, &src.list) {
        let source = list.layer(layer);
        let rad = radius.max(0);
        list.quad(source, (0, 0, src.width, src.height), flat(r.x, r.y, r.w, r.h), rad, alpha, true);
        return;
    }
    blit_pixels(dst, &src.pixels, src.width, src.height, r, radius, alpha);
}

/// Versi untuk buffer piksel mentah (thumbnail Task View).
pub fn blit_pixels(dst: &mut Backbuffer, src: &[u32], sw: i32, sh: i32, r: Rect, radius: i32, alpha: u8) {
    let (rx, ry, rw, rh) = (r.x.round() as i32, r.y.round() as i32, r.w.round() as i32, r.h.round() as i32);
    if rw <= 2 || rh <= 2 || alpha == 0 || sw <= 0 || sh <= 0 || src.len() < (sw * sh) as usize {
        return;
    }
    let rad = radius.clamp(0, rw.min(rh) / 2);
    if let Some(list) = &mut dst.list {
        let source = DrawList::image(src, sw, sh);
        list.quad(source, (0, 0, sw, sh), flat(rx as f32, ry as f32, rw as f32, rh as f32), rad, alpha, true);
        return;
    }
    let step_x = ((sw as u64) << 16) / rw as u64;
    let step_y = ((sh as u64) << 16) / rh as u64;
    let a = alpha as u32 + 1;
    let width = dst.width as usize;
    let dst_w = dst.width;
    let top = ry.max(0);
    let bottom = (ry + rh).min(dst.height);
    if bottom <= top {
        return;
    }
    let rows = &mut dst.pixels[top as usize * width..bottom as usize * width];
    par_bands(rows, width, top, |band, y0| {
        for (i, row) in band.chunks_exact_mut(width).enumerate() {
            let py = y0 + i as i32 - ry;
            // Inset baris pada sudut membulat
            let edge = if py < rad { rad - py } else if py >= rh - rad { py - (rh - rad) + 1 } else { 0 };
            let inset = if edge > 0 { rad - (((rad * rad - edge * edge).max(0)) as f32).sqrt() as i32 } else { 0 };
            let x0 = inset.max(-rx);
            let x1 = (rw - inset).min(dst_w - rx);
            if x1 <= x0 {
                continue;
            }
            let sy = (((py as u64 * step_y) >> 16) as i32).min(sh - 1);
            let srow = (sy * sw) as usize;
            let mut fx = x0 as u64 * step_x;
            let out = &mut row[(rx + x0) as usize..(rx + x1) as usize];
            if alpha == 255 {
                for p in out.iter_mut() {
                    *p = src[srow + ((fx >> 16) as usize).min(sw as usize - 1)];
                    fx += step_x;
                }
            } else {
                for p in out.iter_mut() {
                    *p = mix(src[srow + ((fx >> 16) as usize).min(sw as usize - 1)], *p, a);
                    fx += step_x;
                }
            }
        }
    });
}

/// Ikon ARGB persegi (mis. ikon APK) diperkecil ke `size`, alpha per piksel dihormati.
pub fn blit_icon(dst: &mut Backbuffer, src: &[u32], x: i32, y: i32, size: i32) {
    let n = (src.len() as f32).sqrt() as i32;
    if n <= 0 || n * n != src.len() as i32 || size <= 0 {
        return;
    }
    if let Some(list) = &mut dst.list {
        let source = DrawList::image(src, n, n);
        let s = size as f32;
        list.quad(source, (0, 0, n, n), flat(x as f32, y as f32, s, s), 0, 255, false);
        return;
    }
    for py in 0..size {
        for px in 0..size {
            let (dx, dy) = (x + px, y + py);
            if dx < 0 || dy < 0 || dx >= dst.width || dy >= dst.height {
                continue;
            }
            // Rata-rata 2x2 sampel agar ikon yang diperkecil tidak bergerigi.
            let (mut a, mut r, mut g, mut b) = (0u32, 0u32, 0u32, 0u32);
            for (ox, oy) in [(1, 1), (3, 1), (1, 3), (3, 3)] {
                let sx = ((px * 4 + ox) * n / (size * 4)).min(n - 1);
                let sy = ((py * 4 + oy) * n / (size * 4)).min(n - 1);
                let p = src[(sy * n + sx) as usize];
                let pa = p >> 24;
                a += pa;
                r += ((p >> 16) & 0xFF) * pa;
                g += ((p >> 8) & 0xFF) * pa;
                b += (p & 0xFF) * pa;
            }
            if a == 0 {
                continue;
            }
            let rgb = 0xFF00_0000 | ((r / a) << 16) | ((g / a) << 8) | (b / a);
            let i = (dy * dst.width + dx) as usize;
            dst.pixels[i] = mix(rgb, dst.pixels[i], a / 4 + 1);
        }
    }
}

/// `blit_icon`, tetapi hanya baris layar di dalam `jendela` (atas, bawah): isi bidang gulir.
pub fn blit_icon_baris(dst: &mut Backbuffer, src: &[u32], x: i32, y: i32, size: i32, jendela: (i32, i32)) {
    let n = (src.len() as f32).sqrt() as i32;
    let (y0, y1) = (y.max(jendela.0), (y + size).min(jendela.1));
    if y0 >= y1 || n <= 0 || n * n != src.len() as i32 {
        return;
    }
    if (y0, y1) == (y, y + size) {
        return blit_icon(dst, src, x, y, size);
    }
    // baris di luar jendela dibuat tembus pandang
    let mut potong = src.to_vec();
    for (i, baris) in potong.chunks_exact_mut(n as usize).enumerate() {
        let di = y + (i as i32 * 2 + 1) * size / (n * 2);
        if di < y0 || di >= y1 {
            baris.fill(0);
        }
    }
    blit_icon(dst, &potong, x, y, size);
}

/// Elemen (bagian `elem` dari `src`) diputar mengelilingi sumbu Y seperti CSS `rotateY`.
/// Disiapkan dulu, lalu semua elemen satu frame digambar sekaligus oleh `compose`.
pub struct Warp<'a> {
    src: &'a Backbuffer,
    elem: (i32, i32, i32, i32),
    radius: i32,
    alpha: u32,
    /// Kolom layar pertama dan baris layar `[top, bottom)` yang disentuh.
    x0: i32,
    top: i32,
    bottom: i32,
    shape: Shape,
    /// Empat sudut elemen di layar (x, y, w) untuk GPU.
    corners: [(f32, f32, f32); 4],
}

enum Shape {
    /// Tanpa rotasi: cukup salin baris. Isinya lebar dalam piksel.
    Flat(i32),
    /// Per kolom layar: (kolom elemen, baris elemen di layar y=0, langkah per baris) — 16.16
    Tilted(Vec<(i32, i32, i32)>),
}

impl<'a> Warp<'a> {
    /// `origin_x` = engsel, `center` = titik pandang perspektif, semuanya dalam koordinat layar.
    /// `None` bila tidak ada yang terlihat.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        screen: (i32, i32),
        src: &'a Backbuffer,
        elem: (i32, i32, i32, i32),
        origin_x: f32,
        center: (f32, f32),
        depth: f32,
        degrees: f32,
        alpha: f32,
        radius: i32,
    ) -> Option<Self> {
        let (width, height) = screen;
        let (ex, ey, ew, eh) = elem;
        let alpha = (alpha.clamp(0.0, 1.0) * 256.0) as u32;
        if alpha == 0 || ew <= 0 || eh <= 0 {
            return None;
        }
        let radius = radius.clamp(0, ew.min(eh) / 2);
        if degrees.abs() < 0.05 {
            let x0 = ex.max(0);
            let w = (ex + ew).min(width).min(src.width) - x0;
            let top = ey.max(0);
            let bottom = (ey + eh).min(height).min(src.height);
            let corners = flat(ex as f32, ey as f32, ew as f32, eh as f32);
            return (w > 0 && bottom > top)
                .then_some(Self { src, elem, radius, alpha, x0, top, bottom, shape: Shape::Flat(w), corners });
        }
        let (sin, cos) = degrees.to_radians().sin_cos();
        let (cx, cy) = center;
        let hinge = origin_x - cx;
        // Proyeksi maju (kebalikan hitungan per kolom di bawah).
        let corner = |x: i32, y: i32| {
            let u = x as f32 - origin_x;
            let w = (depth + u * sin).max(1.0);
            (cx + depth * (hinge + u * cos) / w, cy + (y as f32 - cy) * depth / w, w / depth)
        };
        let corners = [corner(ex, ey), corner(ex + ew, ey), corner(ex, ey + eh), corner(ex + ew, ey + eh)];

        // Garis vertikal tetap vertikal, jadi cukup hitung sekali per kolom layar.
        // Pemetaannya monoton, jadi kolom yang terpakai selalu bersebelahan.
        let mut cols: Vec<(i32, i32, i32)> = Vec::with_capacity(width.max(0) as usize);
        let mut x0 = 0;
        let (mut top, mut bottom) = (f32::MAX, f32::MIN);
        for x in 0..width {
            let px = x as f32 + 0.5 - cx;
            let denom = px * sin - cos * depth;
            if denom.abs() < 1e-3 {
                continue;
            }
            let u = depth * (hinge - px) / denom;
            let w = depth + u * sin;
            if w <= 1.0 {
                continue;
            }
            let lx = origin_x + u - ex as f32;
            if lx < 0.0 || lx >= ew as f32 || ((ex + lx as i32) as u32) >= src.width as u32 {
                continue;
            }
            let (scale, inv) = (depth / w, w / depth);
            top = top.min(cy + (ey as f32 - cy) * scale);
            bottom = bottom.max(cy + ((ey + eh) as f32 - cy) * scale);
            let first = (0.5 - cy) * inv + cy - ey as f32;
            if cols.is_empty() {
                x0 = x;
            }
            cols.push((lx as i32, (first * 65536.0) as i32, (inv * 65536.0) as i32));
        }
        let top = (top.floor() as i32).max(0);
        let bottom = (bottom.ceil() as i32).min(height);
        (!cols.is_empty() && bottom > top)
            .then_some(Self { src, elem, radius, alpha, x0, top, bottom, shape: Shape::Tilted(cols), corners })
    }

    /// Gambar bagian yang jatuh di pita `band` (baris pertamanya `band_y`).
    fn fill(&self, band: &mut [u32], width: usize, band_y: i32) {
        let rows = (band.len() / width) as i32;
        let from = self.top.max(band_y);
        let to = self.bottom.min(band_y + rows);
        if to <= from {
            return;
        }
        let (ex, ey, ew, eh) = self.elem;
        let (r, a, sw) = (self.radius, self.alpha, self.src.width);
        let src = &self.src.pixels;
        let part = &mut band[(from - band_y) as usize * width..(to - band_y) as usize * width];
        // Sudut membulat dalam koordinat elemen
        let outside = |lx: i32, ly: i32| {
            let ox = (r - lx).max(lx - (ew - 1 - r));
            let oy = (r - ly).max(ly - (eh - 1 - r));
            ox > 0 && oy > 0 && ox * ox + oy * oy > r * r
        };
        match &self.shape {
            Shape::Flat(w) => {
                for (y, row) in (from..to).zip(part.chunks_exact_mut(width)) {
                    let ly = y - ey;
                    let (mut x0, mut x1) = (self.x0, self.x0 + w);
                    if r > 0 && (ly < r || ly >= eh - r) {
                        let mut inset = 0;
                        while inset < r && outside(inset, ly) {
                            inset += 1;
                        }
                        x0 = x0.max(ex + inset);
                        x1 = x1.min(ex + ew - inset);
                    }
                    if x1 <= x0 {
                        continue;
                    }
                    let s = (y * sw + x0) as usize;
                    let len = (x1 - x0) as usize;
                    let out = &mut row[x0 as usize..x0 as usize + len];
                    if a >= 256 {
                        out.copy_from_slice(&src[s..s + len]);
                    } else {
                        for (d, &p) in out.iter_mut().zip(&src[s..s + len]) {
                            *d = mix(p, *d, a);
                        }
                    }
                }
            }
            Shape::Tilted(cols) => {
                let lo = (-ey).max(0);
                let span = (eh.min(self.src.height - ey) - lo).max(0) as u32;
                let mut acc: Vec<i32> = cols.iter().map(|c| c.1.wrapping_add(c.2.wrapping_mul(from))).collect();
                for row in part.chunks_exact_mut(width) {
                    let out = &mut row[self.x0 as usize..self.x0 as usize + cols.len()];
                    for ((d, pos), &(lx, _, step)) in out.iter_mut().zip(acc.iter_mut()).zip(cols.iter()) {
                        let ly = *pos >> 16;
                        *pos = pos.wrapping_add(step);
                        if (ly - lo) as u32 >= span || (r > 0 && (ly < r || ly >= eh - r) && outside(lx, ly)) {
                            continue;
                        }
                        let p = src[((ey + ly) * sw + ex + lx) as usize];
                        *d = if a >= 256 { p } else { mix(p, *d, a) };
                    }
                }
            }
        }
    }
}

/// Satu frame turnstile: salin latar `base`, lalu tumpuk `warps` berurutan.
pub fn compose(dst: &mut Backbuffer, base: &Backbuffer, warps: &[Warp<'_>]) {
    if base.width != dst.width || base.height != dst.height {
        return;
    }
    if let Some(list) = &mut dst.list {
        list.clear();
        let (w, h) = (base.width, base.height);
        let source = source_of(list, base);
        list.quad(source, (0, 0, w, h), flat(0.0, 0.0, w as f32, h as f32), 0, 255, true);
        for warp in warps {
            let source = source_of(list, warp.src);
            let alpha = warp.alpha.min(255) as u8;
            list.quad(source, warp.elem, warp.corners, warp.radius, alpha, true);
        }
        return;
    }
    let width = dst.width as usize;
    par_bands(&mut dst.pixels, width, 0, |band, y| {
        let start = y as usize * width;
        band.copy_from_slice(&base.pixels[start..start + band.len()]);
        for warp in warps {
            warp.fill(band, width, y);
        }
    });
}
