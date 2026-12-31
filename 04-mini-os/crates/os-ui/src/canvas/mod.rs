//! Backbuffer 2D dengan Apple Squircle (Superellipse SDF), gradient wallpaper,
//! border halus, thumbnail capture, dan fontdue anti-aliased text.

mod composite;
mod draw;
mod font;

pub use font::FontEngine;

pub struct Backbuffer {
    pub width: i32,
    pub height: i32,
    pub pixels: Vec<u32>,
    /// Terisi = gambar dicatat untuk GPU, `pixels` tidak disentuh.
    pub list: Option<mini_gfx::DrawList>,
    aurora_cache: Option<((u32, u32, u32, i32), Vec<u32>)>,
}

impl Backbuffer {
    pub fn new(width: u32, height: u32) -> Self {
        let len = (width as usize) * (height as usize);
        Self {
            width: width as i32,
            height: height as i32,
            pixels: vec![0xFF00_0000; len],
            aurora_cache: None,
            list: None,
        }
    }

    /// Latar belakang gradasi vertikal halus + dua radial aurora glow (parallax-aware).
    pub fn clear_aurora_background(
        &mut self,
        top_rgb: u32,
        bottom_rgb: u32,
        accent_rgb: u32,
        parallax_x: f32,
    ) {
        if let Some(list) = &mut self.list {
            list.aurora(top_rgb, bottom_rgb, accent_rgb, (parallax_x as i32) & !7);
            return;
        }
        // Kuantisasi parallax 8 px & cache hasil 921K piksel agar swipe/scroll cukup memcpy (~0.4 ms vs ~25 ms!).
        let px_key = (parallax_x as i32) & !7;
        let key = (top_rgb, bottom_rgb, accent_rgb, px_key);
        if let Some((ref ck, ref buf)) = self.aurora_cache {
            if *ck == key && buf.len() == self.pixels.len() {
                self.pixels.copy_from_slice(buf);
                return;
            }
        }

        let tr = ((top_rgb >> 16) & 0xFF) as i32;
        let tg = ((top_rgb >> 8) & 0xFF) as i32;
        let tb = (top_rgb & 0xFF) as i32;
        let br = ((bottom_rgb >> 16) & 0xFF) as i32;
        let bg = ((bottom_rgb >> 8) & 0xFF) as i32;
        let bb = (bottom_rgb & 0xFF) as i32;

        let ar = ((accent_rgb >> 16) & 0xFF) as i32;
        let ag = ((accent_rgb >> 8) & 0xFF) as i32;
        let ab = (accent_rgb & 0xFF) as i32;

        let h = self.height.max(1);
        let w = self.width as usize;

        // Orb 1: Accent glow di kanan-atas, bergeser halus saat swipe
        let ox1 = (self.width as f32 * 0.78 - px_key as f32 * 0.14) as i32;
        let oy1 = (h as f32 * 0.22) as i32;
        let r1_sq = (self.width as i64 * 62 / 100).pow(2).max(1);
        let inv_r1 = ((48i64 << 24) / r1_sq) as i64;

        // Orb 2: Cool indigo/cyan glow di kiri-bawah
        let ox2 = (self.width as f32 * 0.22 - px_key as f32 * 0.08) as i32;
        let oy2 = (h as f32 * 0.76) as i32;
        let r2_sq = (self.width as i64 * 58 / 100).pow(2).max(1);
        let inv_r2 = ((28i64 << 24) / r2_sq) as i64;

        for py in 0..self.height {
            let base_r = tr + (br - tr) * py / h;
            let base_g = tg + (bg - tg) * py / h;
            let base_b = tb + (bb - tb) * py / h;

            let dy1 = (py - oy1) as i64;
            let dy1_sq = dy1 * dy1;
            let dy2 = (py - oy2) as i64;
            let dy2_sq = dy2 * dy2;

            let row = (py as usize) * w;
            for px in 0..self.width {
                let dx1 = (px - ox1) as i64;
                let d1_sq = dx1 * dx1 + dy1_sq;
                let mut r = base_r;
                let mut g = base_g;
                let mut b = base_b;

                if d1_sq < r1_sq {
                    let f1 = (((r1_sq - d1_sq) * inv_r1) >> 24) as i32;
                    r = (r + ((ar - r) * f1 >> 8)).min(255);
                    g = (g + ((ag - g) * f1 >> 8)).min(255);
                    b = (b + ((ab - b) * f1 >> 8)).min(255);
                }

                let dx2 = (px - ox2) as i64;
                let d2_sq = dx2 * dx2 + dy2_sq;
                if d2_sq < r2_sq {
                    let f2 = (((r2_sq - d2_sq) * inv_r2) >> 24) as i32;
                    r = (r + ((14 - r) * f2 >> 8)).min(255);
                    g = (g + ((116 - g) * f2 >> 8)).min(255);
                    b = (b + ((210 - b) * f2 >> 8)).min(255);
                }

                self.pixels[row + (px as usize)] =
                    0xFF00_0000 | ((r as u32) << 16) | ((g as u32) << 8) | (b as u32);
            }
        }
        self.aurora_cache = Some((key, self.pixels.clone()));
    }

    /// Latar belakang gradasi vertikal halus (modern dark wallpaper).
    pub fn clear_vertical_gradient(&mut self, top_rgb: u32, bottom_rgb: u32) {
        if let Some(list) = &mut self.list {
            list.grad(top_rgb, bottom_rgb);
            return;
        }
        let tr = ((top_rgb >> 16) & 0xFF) as i32;
        let tg = ((top_rgb >> 8) & 0xFF) as i32;
        let tb = (top_rgb & 0xFF) as i32;
        let br = ((bottom_rgb >> 16) & 0xFF) as i32;
        let bg = ((bottom_rgb >> 8) & 0xFF) as i32;
        let bb = (bottom_rgb & 0xFF) as i32;

        let h = self.height.max(1);
        let w = self.width as usize;
        for py in 0..self.height {
            let r = (tr + (br - tr) * py / h) as u32;
            let g = (tg + (bg - tg) * py / h) as u32;
            let b = (tb + (bb - tb) * py / h) as u32;
            let c = 0xFF00_0000 | (r << 16) | (g << 8) | b;
            let row = (py as usize) * w;
            self.pixels[row..row + w].fill(c);
        }
    }


    /// Salin backbuffer ke memory framebuffer `/dev/fb0` sekaligus.
    pub fn present_to_fb(&self, fb: &mut [u8], stride_bytes: usize, bpp: u32) {
        self.present_rows_to_fb(fb, stride_bytes, bpp, 0, self.height as usize);
    }

    /// Menyalin hanya rentang baris `y_start..y_end` ke `/dev/fb0` (hemat bandwidth memori untuk damage rect & viewport Android).
    pub fn present_rows_to_fb(
        &self,
        fb: &mut [u8],
        stride_bytes: usize,
        bpp: u32,
        y_start: usize,
        y_end: usize,
    ) {
        let w = self.width as usize;
        let h = self.height as usize;
        let y0 = y_start.min(h);
        let y1 = y_end.min(h);
        if y0 >= y1 {
            return;
        }

        if bpp == 32 && stride_bytes == w * 4 {
            let start_b = y0 * w * 4;
            let len_b = (y1 - y0) * w * 4;
            if start_b + len_b <= fb.len() {
                let src_bytes = unsafe {
                    std::slice::from_raw_parts(self.pixels[y0 * w..].as_ptr() as *const u8, len_b)
                };
                fb[start_b..start_b + len_b].copy_from_slice(src_bytes);
                return;
            }
        }

        if bpp == 32 {
            let row_bytes = w * 4;
            for py in y0..y1 {
                let dst_off = py * stride_bytes;
                if dst_off + row_bytes > fb.len() {
                    break;
                }
                let src_row = unsafe {
                    std::slice::from_raw_parts(self.pixels[py * w..].as_ptr() as *const u8, row_bytes)
                };
                fb[dst_off..dst_off + row_bytes].copy_from_slice(src_row);
            }
            return;
        }

        if bpp == 24 {
            let row_bytes = w * 3;
            for py in y0..y1 {
                let dst_off = py * stride_bytes;
                if dst_off + row_bytes > fb.len() {
                    break;
                }
                let src_row = &self.pixels[py * w..(py + 1) * w];
                let dst_row = &mut fb[dst_off..dst_off + row_bytes];
                for (&pix, dst) in src_row.iter().zip(dst_row.chunks_exact_mut(3)) {
                    dst[0] = (pix & 0xFF) as u8;
                    dst[1] = ((pix >> 8) & 0xFF) as u8;
                    dst[2] = ((pix >> 16) & 0xFF) as u8;
                }
            }
            return;
        }

        let bytes_pp = (bpp / 8) as usize;
        for py in 0..h {
            let src_row = &self.pixels[py * w..(py + 1) * w];
            let dst_off = py * stride_bytes;
            if dst_off + w * bytes_pp > fb.len() {
                break;
            }
            for (px, &pix) in src_row.iter().enumerate() {
                let r = ((pix >> 16) & 0xFF) as u8;
                let g = ((pix >> 8) & 0xFF) as u8;
                let b = (pix & 0xFF) as u8;
                let idx = dst_off + px * bytes_pp;
                if bytes_pp == 4 {
                    fb[idx] = b;
                    fb[idx + 1] = g;
                    fb[idx + 2] = r;
                    fb[idx + 3] = 0xFF;
                } else if bytes_pp == 3 {
                    fb[idx] = b;
                    fb[idx + 1] = g;
                    fb[idx + 2] = r;
                } else if bytes_pp == 2 {
                    let rgb565 = (((r as u16) >> 3) << 11) | (((g as u16) >> 2) << 5) | ((b as u16) >> 3);
                    let bytes = rgb565.to_le_bytes();
                    fb[idx] = bytes[0];
                    fb[idx + 1] = bytes[1];
                }
            }
        }
    }
}

#[cfg(test)]
mod list_tests {
    use super::Backbuffer;

    #[test]
    fn records_instead_of_rasterizing() {
        let mut bb = Backbuffer::new(32, 32);
        bb.list = Some(mini_gfx::DrawList::default());
        bb.clear_vertical_gradient(0x10, 0x20);
        bb.fill_squircle(2, 2, 20, 20, 6, 0xFF0000);
        bb.draw_alpha_mask(0, 0, 2, 2, &[255; 4], 0xFFFFFF);
        bb.draw_alpha_mask(4, 4, 2, 2, &[255; 4], 0xFFFFFF);
        assert!(bb.pixels.iter().all(|&p| p == 0xFF00_0000));
        // GRAD 21, RRECT 29, TEXDEF 17 (sekali saja), MASK 29 dua kali.
        assert_eq!(bb.list.unwrap().frame().len(), 21 + 29 + 17 + 29 * 2);
    }
}
