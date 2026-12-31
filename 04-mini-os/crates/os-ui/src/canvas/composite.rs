//! Komposisi lapisan, transformasi 3D flip, thumbnail, blur, dan frosted glass.

use super::Backbuffer;

impl Backbuffer {
    /// Komposit overlay Backbuffer dengan offset vertikal + alpha fade (untuk transisi app 60 FPS).
    pub fn composite_slide_fade(&mut self, src: &Backbuffer, y_start: i32, y_end: i32, offset_y: i32, alpha: u8) {
        if alpha == 0 {
            return;
        }
        let a = alpha as u32;
        let inv = 255 - a;
        let w = self.width as usize;
        let y0 = y_start.max(0);
        let y1 = y_end.min(self.height);
        for dy in y0..y1 {
            let sy = dy - offset_y;
            if sy < y0 || sy >= y1 {
                continue;
            }
            let dst_row = (dy as usize) * w;
            let src_row = (sy as usize) * w;
            if a >= 255 {
                self.pixels[dst_row..dst_row + w].copy_from_slice(&src.pixels[src_row..src_row + w]);
            } else {
                for x in 0..w {
                    let s = src.pixels[src_row + x];
                    let d = self.pixels[dst_row + x];
                    let sr = (s >> 16) & 0xFF;
                    let sg = (s >> 8) & 0xFF;
                    let sb = s & 0xFF;
                    let dr = (d >> 16) & 0xFF;
                    let dg = (d >> 8) & 0xFF;
                    let db = d & 0xFF;
                    let nr = (sr * a + dr * inv) >> 8;
                    let ng = (sg * a + dg * inv) >> 8;
                    let nb = (sb * a + db * inv) >> 8;
                    self.pixels[dst_row + x] = 0xFF00_0000 | (nr << 16) | (ng << 8) | nb;
                }
            }
        }
    }

    /// Komposit region dari `src` (mulai `src_y`) ke `(0, dst_y, width, dst_h)` dengan clipping ketat.
    pub fn composite_region_clipped(&mut self, src: &Backbuffer, src_y: i32, dst_y: i32, dst_h: i32) {
        if dst_h <= 0 {
            return;
        }
        let w = self.width.min(src.width) as usize;
        let dst_stride = self.width as usize;
        let src_stride = src.width as usize;
        for dy in 0..dst_h {
            let py = dst_y + dy;
            let sy = src_y + dy;
            if py < 0 || py >= self.height || sy < 0 || sy >= src.height {
                continue;
            }
            let drow = (py as usize) * dst_stride;
            let srow = (sy as usize) * src_stride;
            self.pixels[drow..drow + w].copy_from_slice(&src.pixels[srow..srow + w]);
        }
    }

    /// Komposit Floating Window dari `src` (area konten mulai y=48) ke `(wx, wy, ww, wh)`
    /// dengan scale animasi, alpha fade, dan rounded border.
    pub fn composite_floating_window(
        &mut self,
        src: &Backbuffer,
        wx: i32,
        wy: i32,
        ww: i32,
        wh: i32,
        radius: i32,
        border_rgb: u32,
        alpha: u8,
        scale: f32,
    ) {
        if ww <= 4 || wh <= 4 || alpha == 0 {
            return;
        }
        let s = scale.clamp(0.75, 1.0);
        let sw_dst = ((ww as f32) * s).round().max(8.0) as i32;
        let sh_dst = ((wh as f32) * s).round().max(8.0) as i32;
        let sx_dst = wx + (ww - sw_dst) / 2;
        let sy_dst = wy + (wh - sh_dst) / 2;

        let r = radius.min(sw_dst / 2).min(sh_dst / 2).max(1);
        let rf = r as f32;
        let br = (border_rgb >> 16) & 0xFF;
        let bg = (border_rgb >> 8) & 0xFF;
        let bb = border_rgb & 0xFF;
        let base_a = alpha as u32;

        let x0 = sx_dst.max(0);
        let x1 = (sx_dst + sw_dst).min(self.width);
        let y0 = sy_dst.max(0);
        let y1 = (sy_dst + sh_dst).min(self.height);
        let dst_stride = self.width as usize;
        let src_stride = src.width as usize;

        for py in y0..y1 {
            let dy = py - sy_dst;
            let sy = (48 + (dy * wh) / sh_dst).clamp(0, src.height - 1);
            let srow = (sy as usize) * src_stride;
            let drow = (py as usize) * dst_stride;

            for px in x0..x1 {
                let dx = px - sx_dst;
                let cx = if dx < r {
                    Some((r - dx) as f32 - 0.5)
                } else if dx >= sw_dst - r {
                    Some((dx - (sw_dst - r)) as f32 + 0.5)
                } else {
                    None
                };
                let cy = if dy < r {
                    Some((r - dy) as f32 - 0.5)
                } else if dy >= sh_dst - r {
                    Some((dy - (sh_dst - r)) as f32 + 0.5)
                } else {
                    None
                };

                if let (Some(fx), Some(fy)) = (cx, cy) {
                    let dist = (fx * fx + fy * fy).sqrt() - rf;
                    if dist >= 0.75 {
                        continue;
                    }
                    if dist.abs() < 0.75 {
                        let a = (((1.0 - dist.abs() / 0.75) * (base_a as f32)).clamp(0.0, 255.0)) as u32;
                        self.blend_pixel(px, py, br, bg, bb, a);
                        continue;
                    }
                } else if dx == 0 || dx == sw_dst - 1 || dy == 0 || dy == sh_dst - 1 {
                    self.blend_pixel(px, py, br, bg, bb, base_a);
                    continue;
                }

                let sx = ((dx * ww) / sw_dst).clamp(0, src.width - 1);
                let pix = src.pixels[srow + (sx as usize)];
                if base_a >= 255 {
                    self.pixels[drow + (px as usize)] = pix;
                } else {
                    self.blend_pixel(px, py, (pix >> 16) & 0xFF, (pix >> 8) & 0xFF, pix & 0xFF, base_a);
                }
            }
        }
    }

    /// Komposit overlay Backbuffer dengan zoom-in dari rect kartu ke layar penuh (60 FPS).
    pub fn composite_zoom_rect(
        &mut self,
        src: &Backbuffer,
        rx: i32,
        ry: i32,
        rw: i32,
        rh: i32,
        radius: i32,
        alpha: u8,
        y_min: i32,
        y_max: i32,
    ) {
        if alpha == 0 || rw <= 4 || rh <= 4 {
            return;
        }
        let src_y0 = 48;
        let src_h = (y_max - src_y0).max(1);
        let src_w = src.width.max(1);

        let r = radius.min(rw / 2).min(rh / 2).max(0);
        let rf = r as f32;
        let a_base = alpha as u32;

        let x0 = rx.max(0);
        let x1 = (rx + rw).min(self.width);
        let y0 = ry.max(y_min).max(0);
        let y1 = (ry + rh).min(y_max).min(self.height);

        let dst_stride = self.width as usize;
        let src_stride = src.width as usize;

        for py in y0..y1 {
            let dy = py - ry;
            let sy = (src_y0 + (dy * src_h) / rh).clamp(0, src.height - 1);
            let src_row = (sy as usize) * src_stride;
            let dst_row = (py as usize) * dst_stride;

            for px in x0..x1 {
                let dx = px - rx;
                // Clip sudut rounded
                let mut cov = a_base;
                if r > 0 {
                    let cx = if dx < r {
                        Some((r - dx) as f32 - 0.5)
                    } else if dx >= rw - r {
                        Some((dx - (rw - r)) as f32 + 0.5)
                    } else {
                        None
                    };
                    let cy = if dy < r {
                        Some((r - dy) as f32 - 0.5)
                    } else if dy >= rh - r {
                        Some((dy - (rh - r)) as f32 + 0.5)
                    } else {
                        None
                    };
                    if let (Some(fx), Some(fy)) = (cx, cy) {
                        let dist = (fx * fx + fy * fy).sqrt() - rf;
                        if dist >= 0.75 {
                            continue;
                        }
                        if dist > -0.75 {
                            cov = (((0.75 - dist) / 1.5) * (a_base as f32)).clamp(0.0, 255.0) as u32;
                        }
                    }
                }

                let sx = ((dx * src_w) / rw).clamp(0, src.width - 1);
                let s = src.pixels[src_row + (sx as usize)];
                if cov >= 255 {
                    self.pixels[dst_row + (px as usize)] = s;
                } else {
                    let d = self.pixels[dst_row + (px as usize)];
                    let inv = 255 - cov;
                    let nr = (((s >> 16) & 0xFF) * cov + ((d >> 16) & 0xFF) * inv) >> 8;
                    let ng = (((s >> 8) & 0xFF) * cov + ((d >> 8) & 0xFF) * inv) >> 8;
                    let nb = ((s & 0xFF) * cov + (d & 0xFF) * inv) >> 8;
                    self.pixels[dst_row + (px as usize)] = 0xFF00_0000 | (nr << 16) | (ng << 8) | nb;
                }
            }
        }
    }

    /// Salin sub-persegi panjang `(x, y, w, h)` ke Backbuffer baru ukuran `w x h`.
    pub fn crop_subrect(&self, rect: (i32, i32, i32, i32)) -> Backbuffer {
        let w = rect.2.max(1);
        let h = rect.3.max(1);
        let mut out = Backbuffer::new(w as u32, h as u32);
        let src_stride = self.width as usize;
        let dst_stride = w as usize;
        for dy in 0..h {
            let sy = rect.1 + dy;
            if sy < 0 || sy >= self.height {
                continue;
            }
            for dx in 0..w {
                let sx = rect.0 + dx;
                if sx >= 0 && sx < self.width {
                    out.pixels[(dy as usize) * dst_stride + (dx as usize)] =
                        self.pixels[(sy as usize) * src_stride + (sx as usize)];
                }
            }
        }
        out
    }

    /// Kosongkan isi ikon/teks di dalam kartu `self` (menjaga border 2px luarnya) untuk transisi tile bersih.
    pub fn blank_card_interior(&mut self) {
        if self.width <= 12 || self.height <= 12 {
            return;
        }
        let sample_x = (self.width - 7).clamp(4, self.width - 1) as usize;
        let sample_y = 6usize.min((self.height - 1) as usize);
        let sampled = self.pixels[sample_y * (self.width as usize) + sample_x];
        let bg = if (sampled & 0x00FF_FFFF) == 0 { 0xFF12_1215 } else { sampled };
        for py in 4..(self.height - 4) {
            let row = (py as usize) * (self.width as usize);
            for px in 4..(self.width - 4) {
                self.pixels[row + (px as usize)] = bg;
            }
        }
    }

    /// Redupkan region `(x, y, w, h)` di tempat dengan faktor `0.0..=1.0` (untuk per-tile fade sebelum group rotate).
    pub fn dim_rect_region(&mut self, rect: (i32, i32, i32, i32), factor: f32) {
        let f = factor.clamp(0.0, 1.0);
        if f >= 0.995 {
            return;
        }
        let x0 = rect.0.max(0);
        let y0 = rect.1.max(0);
        let x1 = (rect.0 + rect.2).min(self.width);
        let y1 = (rect.1 + rect.3).min(self.height);
        if x0 >= x1 || y0 >= y1 {
            return;
        }
        let stride = self.width as usize;
        let k = (f * 256.0).round() as u32;
        for py in y0..y1 {
            let row = (py as usize) * stride;
            for px in x0..x1 {
                let p = self.pixels[row + (px as usize)];
                if k == 0 {
                    self.pixels[row + (px as usize)] = 0xFF00_0000;
                } else {
                    let r = (((p >> 16) & 0xFF) * k) >> 8;
                    let g = (((p >> 8) & 0xFF) * k) >> 8;
                    let b = ((p & 0xFF) * k) >> 8;
                    self.pixels[row + (px as usize)] = 0xFF00_0000 | (r << 16) | (g << 8) | b;
                }
            }
        }
    }

    /// Komposit 3D Y-Axis Flip untuk WP7 Tile Cascade dan Two-Sided App Reveal.
    /// Memetakan `src_rect` ke `dst_rect` berputar sebesar `angle_rad` pada pivot horizontal `pivot_u` (`0.0`=engsel kiri, `0.5`=tengah).
    #[allow(clippy::too_many_arguments)]
    pub fn composite_rect_3d_flip(
        &mut self,
        src: &Backbuffer,
        src_rect: (i32, i32, i32, i32),
        dst_rect: (i32, i32, i32, i32),
        angle_rad: f32,
        pivot_u: f32,
        alpha: u8,
        y_min: i32,
        y_max: i32,
    ) {
        let (sx0, sy0, sw, sh) = src_rect;
        let (rx, ry, rw, rh) = dst_rect;
        if alpha == 0 || sw <= 2 || sh <= 2 || rw <= 2 || rh <= 2 || src.width <= 1 || src.height <= 1 {
            return;
        }
        if angle_rad.abs() < 0.012 && sw == src.width && sx0 == 0 && sy0 == 48 {
            self.composite_zoom_rect(src, rx, ry, rw, rh, 12, alpha, y_min, y_max);
            return;
        }

        let cos_a = angle_rad.cos().max(0.06);
        let sin_a = angle_rad.sin();
        let z_cam = (self.width as f32).max(360.0) * 1.55;
        let rw_f = rw as f32;
        let pivot_x = (rx as f32) + pivot_u * rw_f;

        let t0 = -pivot_u * rw_f;
        let t1 = (1.0 - pivot_u) * rw_f;
        let d0 = (t0 * cos_a * z_cam) / (z_cam + t0 * sin_a).max(80.0);
        let d1 = (t1 * cos_a * z_cam) / (z_cam + t1 * sin_a).max(80.0);

        let px_start = ((pivot_x + d0).floor() as i32).max(0);
        let px_end = ((pivot_x + d1).ceil() as i32).min(self.width);
        if px_start >= px_end {
            return;
        }

        let yc = (ry as f32) + (rh as f32) * 0.5;
        let half_h = (rh as f32) * 0.5;
        let _a_base = alpha as f32;
        let rim_strength = (angle_rad.abs().sin() * 1.25).clamp(0.0, 1.0);
        let right_rim_px = (px_end - 1).max(px_start);
        let src_stride = src.width as usize;
        let dst_stride = self.width as usize;
        let sw_m1 = (sw - 1) as f32;
        let sh_m1 = (sh - 1) as f32;

        for px in px_start..px_end {
            let d = (px as f32) - pivot_x;
            let denom = cos_a * z_cam - d * sin_a;
            if denom <= 1.0 {
                continue;
            }
            let t = (d * z_cam) / denom;
            let u = (pivot_u + t / rw_f).clamp(0.0, 1.0);
            let persp = (z_cam / (z_cam + t * sin_a).max(80.0)).clamp(0.32, 1.32);
            let hh = half_h * persp;
            let top_f = yc - hh;
            let bot_f = yc + hh;

            let py0 = (top_f.floor() as i32).max(y_min).max(0);
            let py1 = (bot_f.ceil() as i32).min(y_max).min(self.height);
            if py0 >= py1 {
                continue;
            }

            let sx = ((sx0 as f32 + u * sw_m1).round() as i32).clamp(0, src.width - 1) as usize;
            let shade = (1.0 - (1.0 - persp).max(0.0) * 0.38).clamp(0.55, 1.05);
            let shade_q8 = (shade * 256.0).round() as u32;
            let is_side_rim = px == px_start || px == right_rim_px;
            let lift_u32 = if rim_strength > 0.05 { (64.0 * rim_strength).round() as u32 } else { 0 };
            let span_h = (hh * 2.0).max(1.0);
            let dv_q16 = ((sh_m1 / span_h) * 65536.0) as i64;
            let mut sy_q16 = (((py0 as f32 - top_f) / span_h).clamp(0.0, 1.0) * sh_m1 * 65536.0) as i64
                + ((sy0 as i64) << 16);
            let sy_max = (src.height - 1) as usize;
            let a_u32 = alpha as u32;

            for py in py0..py1 {
                let sy = ((sy_q16 >> 16).max(0) as usize).min(sy_max);
                sy_q16 += dv_q16;
                let pix = src.pixels[sy * src_stride + sx];

                let mut sr = (((pix >> 16) & 0xFF) * shade_q8) >> 8;
                let mut sg = (((pix >> 8) & 0xFF) * shade_q8) >> 8;
                let mut sb = ((pix & 0xFF) * shade_q8) >> 8;

                if lift_u32 > 0 && (is_side_rim || py == py0 || py == py1 - 1) {
                    sr = (sr + lift_u32).min(255);
                    sg = (sg + lift_u32).min(255);
                    sb = (sb + lift_u32).min(255);
                }

                let idx = (py as usize) * dst_stride + (px as usize);
                if a_u32 >= 255 {
                    self.pixels[idx] = 0xFF00_0000 | (sr.min(255) << 16) | (sg.min(255) << 8) | sb.min(255);
                } else {
                    let dst_p = self.pixels[idx];
                    let inv = 255 - a_u32;
                    let dr = (dst_p >> 16) & 0xFF;
                    let dg = (dst_p >> 8) & 0xFF;
                    let db = dst_p & 0xFF;
                    let r = (sr.min(255) * a_u32 + dr * inv) / 255;
                    let g = (sg.min(255) * a_u32 + dg * inv) / 255;
                    let b = (sb.min(255) * a_u32 + db * inv) / 255;
                    self.pixels[idx] = 0xFF00_0000 | (r << 16) | (g << 8) | b;
                }
            }
        }
    }

    /// Ambil snapshot thumbnail high-res dengan 2x2 box-filter downsampling (anti-aliased).
    pub fn capture_thumbnail(&self, thumb_w: i32, thumb_h: i32) -> Vec<u32> {
        let mut out = vec![0xFF00_0000; (thumb_w * thumb_h) as usize];
        let sw = self.width;
        let sh = self.height;
        for ty in 0..thumb_h {
            let sy0 = (ty * sh) / thumb_h;
            let sy1 = ((ty + 1) * sh / thumb_h - 1).clamp(sy0, sh - 1);
            let dst_row = (ty as usize) * (thumb_w as usize);
            for tx in 0..thumb_w {
                let sx0 = (tx * sw) / thumb_w;
                let sx1 = ((tx + 1) * sw / thumb_w - 1).clamp(sx0, sw - 1);
                let (mut r_sum, mut g_sum, mut b_sum, mut cnt) = (0u32, 0u32, 0u32, 0u32);
                for sy in sy0..=sy1 {
                    let srow = (sy as usize) * (sw as usize);
                    for sx in sx0..=sx1 {
                        let p = self.pixels[srow + (sx as usize)];
                        r_sum += (p >> 16) & 0xFF;
                        g_sum += (p >> 8) & 0xFF;
                        b_sum += p & 0xFF;
                        cnt += 1;
                    }
                }
                let c = cnt.max(1);
                out[dst_row + (tx as usize)] =
                    0xFF00_0000 | ((r_sum / c) << 16) | ((g_sum / c) << 8) | (b_sum / c);
            }
        }
        out
    }

    /// Gambar thumbnail dengan aspect-crop (tanpa stretch/gepeng), bilinear filter, & sudut rounded.
    pub fn blit_thumbnail(
        &mut self,
        dst_x: i32,
        dst_y: i32,
        dst_w: i32,
        dst_h: i32,
        src_w: i32,
        src_h: i32,
        src_pixels: &[u32],
    ) {
        if dst_w <= 2 || dst_h <= 2 || src_w <= 1 || src_h <= 1 || src_pixels.len() < (src_w * src_h) as usize {
            return;
        }
        // Jaga rasio aspek: crop dari area konten atas (skip status bar ~48px -> ~24px di 360x640)
        let top_skip = src_h * 3 / 80; // tinggi status bar terhadap tinggi layar
        let crop_h = ((src_w as f32) * (dst_h as f32) / (dst_w as f32))
            .round()
            .clamp(1.0, (src_h - top_skip) as f32);

        let r = 12_i32.min(dst_w / 2).min(dst_h / 2);
        let rf = r as f32;

        for py in 0..dst_h {
            let dy = dst_y + py;
            if dy < 0 || dy >= self.height {
                continue;
            }
            let sy_f = (top_skip as f32) + ((py as f32) / (dst_h as f32)) * crop_h;
            let sy0 = (sy_f.floor() as i32).clamp(0, src_h - 1);
            let sy1 = (sy0 + 1).min(src_h - 1);
            let fy = sy_f - (sy0 as f32);
            let inv_fy = 1.0 - fy;

            let row0 = (sy0 as usize) * (src_w as usize);
            let row1 = (sy1 as usize) * (src_w as usize);
            let dst_row = (dy as usize) * (self.width as usize);

            for px in 0..dst_w {
                let dx = dst_x + px;
                if dx < 0 || dx >= self.width {
                    continue;
                }

                // Clip sudut rounded halus
                let mut edge_alpha = 255u32;
                let cx = if px < r {
                    Some((r - px) as f32 - 0.5)
                } else if px >= dst_w - r {
                    Some((px - (dst_w - r)) as f32 + 0.5)
                } else {
                    None
                };
                let cy = if py < r {
                    Some((r - py) as f32 - 0.5)
                } else if py >= dst_h - r {
                    Some((py - (dst_h - r)) as f32 + 0.5)
                } else {
                    None
                };
                if let (Some(cx_f), Some(cy_f)) = (cx, cy) {
                    let dist = (cx_f * cx_f + cy_f * cy_f).sqrt() - rf;
                    if dist >= 0.75 {
                        continue;
                    }
                    if dist > -0.75 {
                        edge_alpha = (((0.75 - dist) / 1.5) * 255.0).clamp(0.0, 255.0) as u32;
                    }
                }

                let sx_f = ((px as f32) / (dst_w as f32)) * ((src_w - 1) as f32);
                let sx0 = (sx_f.floor() as i32).clamp(0, src_w - 1);
                let sx1 = (sx0 + 1).min(src_w - 1);
                let fx = sx_f - (sx0 as f32);
                let inv_fx = 1.0 - fx;

                let p00 = src_pixels[row0 + (sx0 as usize)];
                let p10 = src_pixels[row0 + (sx1 as usize)];
                let p01 = src_pixels[row1 + (sx0 as usize)];
                let p11 = src_pixels[row1 + (sx1 as usize)];

                let w00 = inv_fx * inv_fy;
                let w10 = fx * inv_fy;
                let w01 = inv_fx * fy;
                let w11 = fx * fy;

                let nr = ((((p00 >> 16) & 0xFF) as f32) * w00
                    + (((p10 >> 16) & 0xFF) as f32) * w10
                    + (((p01 >> 16) & 0xFF) as f32) * w01
                    + (((p11 >> 16) & 0xFF) as f32) * w11) as u32;
                let ng = ((((p00 >> 8) & 0xFF) as f32) * w00
                    + (((p10 >> 8) & 0xFF) as f32) * w10
                    + (((p01 >> 8) & 0xFF) as f32) * w01
                    + (((p11 >> 8) & 0xFF) as f32) * w11) as u32;
                let nb = (((p00 & 0xFF) as f32) * w00
                    + ((p10 & 0xFF) as f32) * w10
                    + ((p01 & 0xFF) as f32) * w01
                    + ((p11 & 0xFF) as f32) * w11) as u32;

                if edge_alpha >= 255 {
                    self.pixels[dst_row + (dx as usize)] =
                        0xFF00_0000 | (nr << 16) | (ng << 8) | nb;
                } else {
                    self.blend_pixel(dx, dy, nr, ng, nb, edge_alpha);
                }
            }
        }
    }


    /// Dipanggil sekali saja saat wallpaper berubah (~2-3 ms), sehingga efek frosted glass 60 FPS gratis.
    /// Pre-compute versi blur halus dari Backbuffer (downscale 1/4 -> 2-pass box blur -> upscale).
    pub fn blur_into(&self, dst: &mut Backbuffer) {
        if self.width <= 4 || self.height <= 4 {
            return;
        }
        let sw = (self.width / 4).max(2) as usize;
        let sh = (self.height / 4).max(2) as usize;
        let w = self.width as usize;
        let mut small = vec![0u32; sw * sh];
        for sy in 0..sh {
            let oy = (sy * 4).min((self.height - 1) as usize);
            for sx in 0..sw {
                let ox = (sx * 4).min((self.width - 1) as usize);
                small[sy * sw + sx] = self.pixels[oy * w + ox];
            }
        }
        let mut tmp = vec![0u32; sw * sh];
        for _ in 0..2 {
            // Horizontal pass (radius 3)
            for y in 0..sh {
                let row = y * sw;
                for x in 0..sw {
                    let mut r = 0u32;
                    let mut g = 0u32;
                    let mut b = 0u32;
                    let mut cnt = 0u32;
                    let x0 = x.saturating_sub(3);
                    let x1 = (x + 3).min(sw - 1);
                    for xx in x0..=x1 {
                        let p = small[row + xx];
                        r += (p >> 16) & 0xFF;
                        g += (p >> 8) & 0xFF;
                        b += p & 0xFF;
                        cnt += 1;
                    }
                    tmp[row + x] = 0xFF00_0000 | ((r / cnt) << 16) | ((g / cnt) << 8) | (b / cnt);
                }
            }
            // Vertical pass (radius 3)
            for y in 0..sh {
                let y0 = y.saturating_sub(3);
                let y1 = (y + 3).min(sh - 1);
                for x in 0..sw {
                    let mut r = 0u32;
                    let mut g = 0u32;
                    let mut b = 0u32;
                    let mut cnt = 0u32;
                    for yy in y0..=y1 {
                        let p = tmp[yy * sw + x];
                        r += (p >> 16) & 0xFF;
                        g += (p >> 8) & 0xFF;
                        b += p & 0xFF;
                        cnt += 1;
                    }
                    small[y * sw + x] = 0xFF00_0000 | ((r / cnt) << 16) | ((g / cnt) << 8) | (b / cnt);
                }
            }
        }
        if dst.width != self.width || dst.height != self.height {
            *dst = Backbuffer::new(self.width as u32, self.height as u32);
        }
        let dw = dst.width as usize;
        for py in 0..dst.height as usize {
            let fy = (py * (sh - 1)) as f32 / (dst.height.max(2) - 1) as f32;
            let y0 = (fy as usize).min(sh - 1);
            let y1 = (y0 + 1).min(sh - 1);
            let wy = ((fy - y0 as f32) * 256.0) as u32;
            let iwy = 256 - wy;
            for px in 0..dw {
                let fx = (px * (sw - 1)) as f32 / (dst.width.max(2) - 1) as f32;
                let x0 = (fx as usize).min(sw - 1);
                let x1 = (x0 + 1).min(sw - 1);
                let wx = ((fx - x0 as f32) * 256.0) as u32;
                let iwx = 256 - wx;

                let p00 = small[y0 * sw + x0];
                let p10 = small[y0 * sw + x1];
                let p01 = small[y1 * sw + x0];
                let p11 = small[y1 * sw + x1];

                let ch = |shift: u32| -> u32 {
                    let top = (((p00 >> shift) & 0xFF) * iwx + ((p10 >> shift) & 0xFF) * wx) >> 8;
                    let bot = (((p01 >> shift) & 0xFF) * iwx + ((p11 >> shift) & 0xFF) * wx) >> 8;
                    ((top * iwy + bot * wy) >> 8).min(255)
                };
                dst.pixels[py * dw + px] =
                    0xFF00_0000 | (ch(16) << 16) | (ch(8) << 8) | ch(0);
            }
        }
    }

    /// Salin area pre-blurred wallpaper ke dalam rounded rect lalu tint untuk efek frosted glass nyata.
    pub fn composite_frosted_panel(
        &mut self,
        blur_src: &Backbuffer,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        radius: i32,
        tint_rgb: u32,
        tint_alpha: u8,
        border_rgb: u32,
    ) {
        if w <= 2 || h <= 2 || blur_src.width != self.width || blur_src.height != self.height {
            self.fill_squircle_glass(x, y, w, h, radius, tint_rgb, tint_alpha, border_rgb, 96);
            return;
        }
        let r = radius.min(w / 2).min(h / 2).max(1);
        let y0 = y.max(0);
        let y1 = (y + h).min(self.height);
        let x0 = x.max(0);
        let x1 = (x + w).min(self.width);
        let stride = self.width as usize;
        let tr = (tint_rgb >> 16) & 0xFF;
        let tg = (tint_rgb >> 8) & 0xFF;
        let tb = tint_rgb & 0xFF;
        let a = tint_alpha as u32;
        let inv = 255 - a;
        let r2 = r * r;

        for py in y0..y1 {
            let dy = py - y;
            let row = (py as usize) * stride;
            for px in x0..x1 {
                let dx = px - x;
                let in_corner = (dx < r && dy < r && (r - dx) * (r - dx) + (r - dy) * (r - dy) > r2)
                    || (dx >= w - r && dy < r && (dx - (w - r)) * (dx - (w - r)) + (r - dy) * (r - dy) > r2)
                    || (dx < r && dy >= h - r && (r - dx) * (r - dx) + (dy - (h - r)) * (dy - (h - r)) > r2)
                    || (dx >= w - r && dy >= h - r && (dx - (w - r)) * (dx - (w - r)) + (dy - (h - r)) * (dy - (h - r)) > r2);
                if in_corner {
                    continue;
                }
                let bp = blur_src.pixels[row + (px as usize)];
                let br = ((bp >> 16) & 0xFF) * inv + tr * a;
                let bg = ((bp >> 8) & 0xFF) * inv + tg * a;
                let bb = (bp & 0xFF) * inv + tb * a;
                self.pixels[row + (px as usize)] =
                    0xFF00_0000 | ((br / 255) << 16) | ((bg / 255) << 8) | (bb / 255);
            }
        }
        // Subtle 1px specular border
        self.fill_rect_alpha(x + r, y, (w - r * 2).max(0), 1, 0xFFFFFF, 72);
        self.fill_rect_alpha(x + r, y + h - 1, (w - r * 2).max(0), 1, border_rgb, 88);
    }

    /// Zero-Stretch Container Reveal: memotong (clip) `src` dengan rounded mask `mask_rect`
    /// sementara kontennya di-scale secara UNIFORM (rasio aspek 1:1 terjaga, tidak pernah stretch).
    pub fn composite_aspect_clip_reveal(
        &mut self,
        src: &Backbuffer,
        src_top: i32,
        src_h: i32,
        mask_rect: (i32, i32, i32, i32),
        radius: i32,
        uniform_scale: f32,
        alpha: u8,
        clip_top: i32,
        clip_bot: i32,
    ) {
        if alpha == 0 || mask_rect.2 <= 2 || mask_rect.3 <= 2 || src_h <= 2 {
            return;
        }
        let (mx, my, mw, mh) = mask_rect;
        let r = radius.min(mw / 2).min(mh / 2).max(0);
        let r2 = r * r;
        let y0 = my.max(clip_top).max(0);
        let y1 = (my + mh).min(clip_bot).min(self.height);
        let x0 = mx.max(0);
        let x1 = (mx + mw).min(self.width);
        let inv_scale = 1.0 / uniform_scale.max(0.1);
        let step_fp = (inv_scale * 65536.0) as i64;
        let dst_cx = mx as f32 + mw as f32 * 0.5;
        let dst_cy = my as f32 + mh as f32 * 0.5;
        let src_cx = src.width as f32 * 0.5;
        let src_cy = src_top as f32 + src_h as f32 * 0.5;
        let base_sx_fp = ((src_cx + (x0 as f32 - dst_cx) * inv_scale) * 65536.0) as i64;
        let a = alpha.min(255) as u32;
        let inv_a = 256 - a;
        let opaque = a >= 250;
        let dw = self.width as usize;
        let sw = src.width as usize;
        let sy_min = src_top.max(0);
        let sy_max = (src_top + src_h).min(src.height);

        for py in y0..y1 {
            let dy = py - my;
            let sy = (src_cy + (py as f32 - dst_cy) * inv_scale) as i32;
            if sy < sy_min || sy >= sy_max {
                continue;
            }
            // Hitung clip horizontal rounded-corner HANYA di baris sudut (bukan per piksel tengah!).
            let mut row_x0 = x0;
            let mut row_x1 = x1;
            if r > 0 && (dy < r || dy >= mh - r) {
                let cy_d = if dy < r { r - dy } else { dy - (mh - r - 1) };
                let rem = (r2 - cy_d * cy_d).max(0) as f32;
                let inset = (r - rem.sqrt() as i32).max(0);
                row_x0 = row_x0.max(mx + inset);
                row_x1 = row_x1.min(mx + mw - inset);
                if row_x0 >= row_x1 {
                    continue;
                }
            }
            let drow = (py as usize) * dw;
            let srow = (sy as usize) * sw;
            let mut sx_fp = base_sx_fp + ((row_x0 - x0) as i64) * step_fp;
            if opaque {
                for px in row_x0..row_x1 {
                    let sx = (sx_fp >> 16) as i32;
                    sx_fp += step_fp;
                    if (sx as u32) < (src.width as u32) {
                        self.pixels[drow + (px as usize)] = src.pixels[srow + (sx as usize)];
                    }
                }
            } else {
                for px in row_x0..row_x1 {
                    let sx = (sx_fp >> 16) as i32;
                    sx_fp += step_fp;
                    if (sx as u32) < (src.width as u32) {
                        let sp = src.pixels[srow + (sx as usize)];
                        let dp = self.pixels[drow + (px as usize)];
                        let rr = ((((sp >> 16) & 0xFF) * a) + (((dp >> 16) & 0xFF) * inv_a)) >> 8;
                        let gg = ((((sp >> 8) & 0xFF) * a) + (((dp >> 8) & 0xFF) * inv_a)) >> 8;
                        let bb = (((sp & 0xFF) * a) + ((dp & 0xFF) * inv_a)) >> 8;
                        self.pixels[drow + (px as usize)] = 0xFF00_0000 | (rr << 16) | (gg << 8) | bb;
                    }
                }
            }
        }
    }
}
