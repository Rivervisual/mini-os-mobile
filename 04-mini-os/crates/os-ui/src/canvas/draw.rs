//! Primitif gambar 2D pada `Backbuffer`: rect, squircle SDF, teks AA, dan alpha mask.

use super::{Backbuffer, FontEngine};

impl Backbuffer {
    #[inline]
    pub(super) fn blend_pixel(&mut self, x: i32, y: i32, r: u32, g: u32, b: u32, a: u32) {
        if x < 0 || y < 0 || x >= self.width || y >= self.height || a == 0 {
            return;
        }
        if let Some(list) = &mut self.list {
            list.rrect(x, y, 1, 1, 0, (r << 16) | (g << 8) | b, a.min(255) as u8);
            return;
        }
        let idx = (y as usize) * (self.width as usize) + (x as usize);
        if a >= 255 {
            self.pixels[idx] = 0xFF00_0000 | (r << 16) | (g << 8) | b;
            return;
        }
        let dst = self.pixels[idx];
        let inv = 255 - a;
        let dr = (dst >> 16) & 0xFF;
        let dg = (dst >> 8) & 0xFF;
        let db = dst & 0xFF;
        let nr = (r * a + dr * inv) >> 8;
        let ng = (g * a + dg * inv) >> 8;
        let nb = (b * a + db * inv) >> 8;
        self.pixels[idx] = 0xFF00_0000 | (nr << 16) | (ng << 8) | nb;
    }

    pub fn fill_rect(&mut self, x: i32, y: i32, w: i32, h: i32, rgb: u32) {
        if let Some(list) = &mut self.list {
            // Menutup seluruh sasaran: perintah sebelumnya tidak akan terlihat.
            if x <= 0 && y <= 0 && x + w >= self.width && y + h >= self.height {
                list.clear();
            }
            list.rrect(x, y, w, h, 0, rgb, 255);
            return;
        }
        let x0 = x.max(0);
        let y0 = y.max(0);
        let x1 = (x + w).min(self.width);
        let y1 = (y + h).min(self.height);
        if x0 >= x1 || y0 >= y1 {
            return;
        }
        let color = 0xFF00_0000 | (rgb & 0x00FF_FFFF);
        let stride = self.width as usize;
        for py in y0..y1 {
            let row = (py as usize) * stride;
            self.pixels[row + (x0 as usize)..row + (x1 as usize)].fill(color);
        }
    }

    /// Rounded Rectangle standar (kurva lingkaran n=2) dengan anti-aliasing halus.
    pub fn fill_squircle(&mut self, x: i32, y: i32, w: i32, h: i32, radius: i32, rgb: u32) {
        let r = radius.min(w / 2).min(h / 2).max(1);
        if w <= 0 || h <= 0 {
            return;
        }
        if let Some(list) = &mut self.list {
            list.rrect(x, y, w, h, r, rgb, 255);
            return;
        }

        self.fill_rect(x + r, y, w - r * 2, h, rgb);
        self.fill_rect(x, y + r, r, h - r * 2, rgb);
        self.fill_rect(x + w - r, y + r, r, h - r * 2, rgb);

        let cr = (rgb >> 16) & 0xFF;
        let cg = (rgb >> 8) & 0xFF;
        let cb = rgb & 0xFF;
        let rf = r as f32;

        for dy in 0..r {
            let fy = (r - dy) as f32 - 0.5;
            let fy2 = fy * fy;
            for dx in 0..r {
                let fx = (r - dx) as f32 - 0.5;
                let dist = (fx * fx + fy2).sqrt() - rf;
                if dist >= 0.75 {
                    continue;
                }
                let alpha = if dist <= -0.75 {
                    255
                } else {
                    (((0.75 - dist) / 1.5) * 255.0).clamp(0.0, 255.0) as u32
                };

                self.blend_pixel(x + dx, y + dy, cr, cg, cb, alpha);
                self.blend_pixel(x + w - 1 - dx, y + dy, cr, cg, cb, alpha);
                self.blend_pixel(x + dx, y + h - 1 - dy, cr, cg, cb, alpha);
                self.blend_pixel(x + w - 1 - dx, y + h - 1 - dy, cr, cg, cb, alpha);
            }
        }
    }

    /// Isi persegi panjang dengan alpha blending (untuk efek kaca iOS).
    pub fn fill_rect_alpha(&mut self, x: i32, y: i32, w: i32, h: i32, rgb: u32, alpha: u8) {
        if alpha == 0 {
            return;
        }
        if alpha == 255 {
            self.fill_rect(x, y, w, h, rgb);
            return;
        }
        if let Some(list) = &mut self.list {
            list.rrect(x, y, w, h, 0, rgb, alpha);
            return;
        }
        let x0 = x.max(0);
        let y0 = y.max(0);
        let x1 = (x + w).min(self.width);
        let y1 = (y + h).min(self.height);
        if x0 >= x1 || y0 >= y1 {
            return;
        }
        let sr = (rgb >> 16) & 0xFF;
        let sg = (rgb >> 8) & 0xFF;
        let sb = rgb & 0xFF;
        let a = alpha as u32;
        let inv = 255 - a;
        let stride = self.width as usize;
        for py in y0..y1 {
            let row = (py as usize) * stride;
            for p in &mut self.pixels[row + (x0 as usize)..row + (x1 as usize)] {
                let dr = (*p >> 16) & 0xFF;
                let dg = (*p >> 8) & 0xFF;
                let db = *p & 0xFF;
                let nr = (sr * a + dr * inv) >> 8;
                let ng = (sg * a + dg * inv) >> 8;
                let nb = (sb * a + db * inv) >> 8;
                *p = 0xFF00_0000 | (nr << 16) | (ng << 8) | nb;
            }
        }
    }

    /// Apple Squircle (Superellipse n=4) semi-transparan dengan anti-aliasing halus.
    pub fn fill_squircle_alpha(
        &mut self,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        radius: i32,
        rgb: u32,
        alpha: u8,
    ) {
        if alpha == 255 {
            self.fill_squircle(x, y, w, h, radius, rgb);
            return;
        }
        if alpha == 0 || w <= 0 || h <= 0 {
            return;
        }
        let r = radius.min(w / 2).min(h / 2).max(1);
        if let Some(list) = &mut self.list {
            list.rrect(x, y, w, h, r, rgb, alpha);
            return;
        }

        self.fill_rect_alpha(x + r, y, w - r * 2, h, rgb, alpha);
        self.fill_rect_alpha(x, y + r, r, h - r * 2, rgb, alpha);
        self.fill_rect_alpha(x + w - r, y + r, r, h - r * 2, rgb, alpha);

        let cr = (rgb >> 16) & 0xFF;
        let cg = (rgb >> 8) & 0xFF;
        let cb = rgb & 0xFF;
        let rf = r as f32;
        let base_a = alpha as u32;

        for dy in 0..r {
            let fy = (r - dy) as f32 - 0.5;
            let fy2 = fy * fy;
            for dx in 0..r {
                let fx = (r - dx) as f32 - 0.5;
                let dist = (fx * fx + fy2).sqrt() - rf;
                if dist >= 0.75 {
                    continue;
                }
                let cov = if dist <= -0.75 {
                    base_a
                } else {
                    (((0.75 - dist) / 1.5) * (base_a as f32)).clamp(0.0, 255.0) as u32
                };

                self.blend_pixel(x + dx, y + dy, cr, cg, cb, cov);
                self.blend_pixel(x + w - 1 - dx, y + dy, cr, cg, cb, cov);
                self.blend_pixel(x + dx, y + h - 1 - dy, cr, cg, cb, cov);
                self.blend_pixel(x + w - 1 - dx, y + h - 1 - dy, cr, cg, cb, cov);
            }
        }
    }

    /// iOS Tinted Glass Squircle: isi semi-transparan + border tipis + specular top rim 1px.
    pub fn fill_squircle_glass(
        &mut self,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        radius: i32,
        bg_rgb: u32,
        bg_alpha: u8,
        border_rgb: u32,
        border_alpha: u8,
    ) {
        if w <= 2 || h <= 2 {
            return;
        }
        if let Some(list) = &mut self.list {
            let r = radius.min(w / 2).min(h / 2).max(1);
            list.box_sdf([x, y, w, h], [r, r, r, r], bg_rgb, bg_rgb, bg_alpha, 1, border_rgb, 0);
            // Top specular rim 1px (1 command GPU, tanpa loop blend_pixel 1x1 per sudut).
            let top_a = (border_alpha as u32 + 34).min(200) as u8;
            list.rrect(x + r, y, (w - r * 2).max(0), 1, 0, 0xFFFFFF, top_a);
            return;
        }
        self.fill_squircle_alpha(x, y, w, h, radius, bg_rgb, bg_alpha);

        let r = radius.min(w / 2).min(h / 2).max(1);
        let br = (border_rgb >> 16) & 0xFF;
        let bg = (border_rgb >> 8) & 0xFF;
        let bb = border_rgb & 0xFF;

        // Top specular rim (lebih terang untuk efek kaca bevel iOS)
        let top_a = (border_alpha as u32 + 34).min(200) as u8;
        self.fill_rect_alpha(x + r, y, w - r * 2, 1, 0xFFFFFF, top_a);
        // Bottom & side 1px glass edge
        self.fill_rect_alpha(x + r, y + h - 1, w - r * 2, 1, border_rgb, border_alpha);
        self.fill_rect_alpha(x, y + r, 1, h - r * 2, border_rgb, border_alpha);
        self.fill_rect_alpha(x + w - 1, y + r, 1, h - r * 2, border_rgb, border_alpha);

        // Corner 1px rim ring
        let rf = r as f32;
        let ba = border_alpha as u32;
        for dy in 0..r {
            let fy = (r - dy) as f32 - 0.5;
            let fy2 = fy * fy;
            for dx in 0..r {
                let fx = (r - dx) as f32 - 0.5;
                let dist = (fx * fx + fy2).sqrt() - rf;
                if dist.abs() < 0.75 {
                    let ring_cov = ((1.0 - dist.abs() / 0.75) * (ba as f32)).clamp(0.0, 255.0) as u32;
                    let top_cov = (ring_cov + 24).min(200);
                    self.blend_pixel(x + dx, y + dy, 255, 255, 255, top_cov);
                    self.blend_pixel(x + w - 1 - dx, y + dy, 255, 255, 255, top_cov);
                    self.blend_pixel(x + dx, y + h - 1 - dy, br, bg, bb, ring_cov);
                    self.blend_pixel(x + w - 1 - dx, y + h - 1 - dy, br, bg, bb, ring_cov);
                }
            }
        }
    }

    /// Bento Squircle modern dengan border tipis 1px di sekelilingnya.
    pub fn fill_squircle_bordered(
        &mut self,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        radius: i32,
        bg_rgb: u32,
        border_rgb: u32,
    ) {
        self.fill_squircle(x, y, w, h, radius, border_rgb);
        self.fill_squircle(x + 1, y + 1, w - 2, h - 2, (radius - 1).max(1), bg_rgb);
    }

    /// Apple Squircle dengan gradasi vertikal halus + 1px hairline border + top specular rim.
    pub fn fill_squircle_grad_hairline(
        &mut self,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        radius: i32,
        top_rgb: u32,
        bottom_rgb: u32,
        border_alpha: u8,
        rim_alpha: u8,
    ) {
        if w <= 2 || h <= 2 {
            return;
        }
        let r = radius.min(w / 2).min(h / 2).max(1);
        let tr = ((top_rgb >> 16) & 0xFF) as i32;
        let tg = ((top_rgb >> 8) & 0xFF) as i32;
        let tb = (top_rgb & 0xFF) as i32;
        let br = ((bottom_rgb >> 16) & 0xFF) as i32;
        let bg = ((bottom_rgb >> 8) & 0xFF) as i32;
        let bb = (bottom_rgb & 0xFF) as i32;

        let hm1 = (h - 1).max(1);
        let y0 = y.max(0);
        let y1 = (y + h).min(self.height);
        let stride = self.width as usize;

        // Isi bagian tengah & strip atas/bawah dengan gradasi vertikal
        for py in y0..y1 {
            let dy = py - y;
            let cr = (tr + (br - tr) * dy / hm1) as u32;
            let cg = (tg + (bg - tg) * dy / hm1) as u32;
            let cb = (tb + (bb - tb) * dy / hm1) as u32;
            let col = 0xFF00_0000 | (cr << 16) | (cg << 8) | cb;

            let (sx, ex) = if dy < r || dy >= h - r {
                (x + r, x + w - r)
            } else {
                (x, x + w)
            };
            let cx0 = sx.max(0);
            let cx1 = ex.min(self.width);
            if cx0 < cx1 {
                let row = (py as usize) * stride;
                self.pixels[row + (cx0 as usize)..row + (cx1 as usize)].fill(col);
            }
        }

        // Sudut rounded standar anti-aliased dengan gradasi
        let rf = r as f32;
        for dy in 0..r {
            let fy = (r - dy) as f32 - 0.5;
            let fy2 = fy * fy;

            let t_top = dy;
            let cr_t = (tr + (br - tr) * t_top / hm1) as u32;
            let cg_t = (tg + (bg - tg) * t_top / hm1) as u32;
            let cb_t = (tb + (bb - tb) * t_top / hm1) as u32;

            let t_bot = h - 1 - dy;
            let cr_b = (tr + (br - tr) * t_bot / hm1) as u32;
            let cg_b = (tg + (bg - tg) * t_bot / hm1) as u32;
            let cb_b = (tb + (bb - tb) * t_bot / hm1) as u32;

            for dx in 0..r {
                let fx = (r - dx) as f32 - 0.5;
                let dist = (fx * fx + fy2).sqrt() - rf;
                if dist >= 0.75 {
                    continue;
                }
                let alpha = if dist <= -0.75 {
                    255
                } else {
                    (((0.75 - dist) / 1.5) * 255.0).clamp(0.0, 255.0) as u32
                };

                self.blend_pixel(x + dx, y + dy, cr_t, cg_t, cb_t, alpha);
                self.blend_pixel(x + w - 1 - dx, y + dy, cr_t, cg_t, cb_t, alpha);
                self.blend_pixel(x + dx, y + h - 1 - dy, cr_b, cg_b, cb_b, alpha);
                self.blend_pixel(x + w - 1 - dx, y + h - 1 - dy, cr_b, cg_b, cb_b, alpha);

                if border_alpha > 0 && dist.abs() < 0.75 {
                    let ring_cov = ((1.0 - dist.abs() / 0.75) * (border_alpha as f32)).clamp(0.0, 255.0) as u32;
                    let top_cov = ((1.0 - dist.abs() / 0.75) * (rim_alpha.max(border_alpha) as f32)).clamp(0.0, 255.0) as u32;
                    self.blend_pixel(x + dx, y + dy, 255, 255, 255, top_cov);
                    self.blend_pixel(x + w - 1 - dx, y + dy, 255, 255, 255, top_cov);
                    self.blend_pixel(x + dx, y + h - 1 - dy, 255, 255, 255, ring_cov);
                    self.blend_pixel(x + w - 1 - dx, y + h - 1 - dy, 255, 255, 255, ring_cov);
                }
            }
        }

        // Garis lurus hairline border & top specular rim
        if rim_alpha > 0 {
            self.fill_rect_alpha(x + r, y, w - r * 2, 1, 0xFFFFFF, rim_alpha);
        }
        if border_alpha > 0 {
            self.fill_rect_alpha(x + r, y + h - 1, w - r * 2, 1, 0xFFFFFF, border_alpha);
            self.fill_rect_alpha(x, y + r, 1, h - r * 2, 0xFFFFFF, border_alpha);
            self.fill_rect_alpha(x + w - 1, y + r, 1, h - r * 2, 0xFFFFFF, border_alpha);
        }
    }


    /// Gelapkan area latar 50% dengan bit-shift cepat.
    pub fn darken_rect(&mut self, x: i32, y: i32, w: i32, h: i32) {
        let x0 = x.max(0);
        let y0 = y.max(0);
        let x1 = (x + w).min(self.width);
        let y1 = (y + h).min(self.height);
        if x0 >= x1 || y0 >= y1 {
            return;
        }
        let stride = self.width as usize;
        for py in y0..y1 {
            let row = (py as usize) * stride;
            for p in &mut self.pixels[row + (x0 as usize)..row + (x1 as usize)] {
                *p = 0xFF00_0000 | ((*p >> 1) & 0x007F_7F7F);
            }
        }
    }

    /// Render teks TrueType anti-aliased (`Inter.ttf`) menggunakan `fontdue`.
    pub fn draw_text_aa(
        &mut self,
        fonts: &mut FontEngine,
        x: i32,
        y: i32,
        text: &str,
        px: u16,
        rgb: u32,
    ) {
        let cr = (rgb >> 16) & 0xFF;
        let cg = (rgb >> 8) & 0xFF;
        let cb = rgb & 0xFF;
        let px = fonts.scaled(px);
        let baseline = y + (px as i32 * 4) / 5;
        let mut cursor_x = x as f32;

        let bold = u64::from(fonts.is_bold());
        for ch in text.chars() {
            let (metrics, bitmap) = fonts.rasterize(ch, px);
            let gx = cursor_x.round() as i32 + metrics.xmin;
            let gy = baseline - metrics.height as i32 - metrics.ymin;
            let gw = metrics.width;
            let gh = metrics.height;
            if let Some(list) = &mut self.list {
                let key = (0xDu64 << 60)
                    | (u64::from(ch as u32) << 32)
                    | (u64::from(px) << 16)
                    | bold;
                list.mask_keyed(key, gx, gy, gw as i32, gh as i32, bitmap, rgb, 255);
                cursor_x += fonts.advance(ch, px);
                continue;
            }

            for row in 0..gh {
                for col in 0..gw {
                    let a = bitmap[row * gw + col] as u32;
                    if a > 0 {
                        self.blend_pixel(gx + col as i32, gy + row as i32, cr, cg, cb, a);
                    }
                }
            }
            cursor_x += fonts.advance(ch, px);
        }
    }

    /// Menggambar mask alpha Lucide SVG dengan warna tint tertentu.
    pub fn draw_alpha_mask(&mut self, x: i32, y: i32, w: i32, h: i32, mask: &[u8], rgb: u32) {
        if let Some(list) = &mut self.list {
            list.mask(x, y, w, h, mask, rgb, 255);
            return;
        }
        let cr = (rgb >> 16) & 0xFF;
        let cg = (rgb >> 8) & 0xFF;
        let cb = rgb & 0xFF;
        for row in 0..h {
            for col in 0..w {
                let a = mask[(row * w + col) as usize] as u32;
                if a > 0 {
                    self.blend_pixel(x + col, y + row, cr, cg, cb, a);
                }
            }
        }
    }

}
