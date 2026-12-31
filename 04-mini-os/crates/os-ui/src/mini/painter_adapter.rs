//! Adapter 1-baris antara `mini_ui_kit::{UiPainter, MiniFont}` dan `os_ui::canvas::{Backbuffer, FontEngine}`.

use mini_ui_kit::{MiniFont, UiPainter};

use crate::canvas::{Backbuffer, FontEngine};

pub struct BackbufferFont<'a>(pub &'a mut FontEngine);

impl<'a> MiniFont for BackbufferFont<'a> {
    fn measure_text(&mut self, text: &str, px: u16) -> f32 {
        self.0.measure_width(text, px)
    }
}

impl UiPainter for Backbuffer {
    fn width(&self) -> i32 {
        self.width as i32
    }

    fn height(&self) -> i32 {
        self.height as i32
    }

    fn fill_rect(&mut self, x: i32, y: i32, w: i32, h: i32, rgb: u32) {
        Backbuffer::fill_rect(self, x, y, w, h, rgb);
    }

    fn fill_rect_alpha(&mut self, x: i32, y: i32, w: i32, h: i32, rgb: u32, alpha: u8) {
        Backbuffer::fill_rect_alpha(self, x, y, w, h, rgb, alpha);
    }

    fn fill_round(&mut self, x: i32, y: i32, w: i32, h: i32, r: i32, rgb: u32) {
        Backbuffer::fill_squircle(self, x, y, w, h, r, rgb);
    }

    fn fill_round_alpha(&mut self, x: i32, y: i32, w: i32, h: i32, r: i32, rgb: u32, alpha: u8) {
        Backbuffer::fill_squircle_alpha(self, x, y, w, h, r, rgb, alpha);
    }

    fn stroke_round_alpha(&mut self, x: i32, y: i32, w: i32, h: i32, r: i32, rgb: u32, alpha: u8) {
        if w <= 2 || h <= 2 || alpha == 0 {
            return;
        }
        let rad = r.clamp(0, w.min(h) / 2);
        if let Some(list) = &mut self.list {
            list.ring(x, y, w, h, rad, rgb, alpha);
            return;
        }
        // Top & bottom edges
        Backbuffer::fill_rect_alpha(self, x + rad, y, (w - rad * 2).max(0), 1, rgb, alpha);
        Backbuffer::fill_rect_alpha(self, x + rad, y + h - 1, (w - rad * 2).max(0), 1, rgb, alpha);
        // Left & right edges
        Backbuffer::fill_rect_alpha(self, x, y + rad, 1, (h - rad * 2).max(0), rgb, alpha);
        Backbuffer::fill_rect_alpha(self, x + w - 1, y + rad, 1, (h - rad * 2).max(0), rgb, alpha);
        // Soft corner dots
        let cx = [x + rad, x + w - 1 - rad, x + rad, x + w - 1 - rad];
        let cy = [y + rad, y + rad, y + h - 1 - rad, y + h - 1 - rad];
        for c in 0..4 {
            let sx = if c % 2 == 0 { -1 } else { 1 };
            let sy = if c < 2 { -1 } else { 1 };
            for i in 0..rad {
                let fy = (rad * rad - i * i).max(0) as f32;
                let off = fy.sqrt().round() as i32;
                Backbuffer::fill_rect_alpha(self, cx[c] + sx * i, cy[c] + sy * off, 1, 1, rgb, alpha);
                Backbuffer::fill_rect_alpha(self, cx[c] + sx * off, cy[c] + sy * i, 1, 1, rgb, alpha);
            }
        }
    }

    fn draw_alpha_mask_keyed(&mut self, key: u64, x: i32, y: i32, w: i32, h: i32, mask: &[u8], rgb: u32, alpha: u8) {
        if let Some(list) = &mut self.list {
            list.mask_keyed(key, x, y, w, h, mask, rgb, alpha);
            return;
        }
        UiPainter::draw_alpha_mask(self, x, y, w, h, mask, rgb, alpha);
    }

    fn push_clip(&mut self, x: i32, y: i32, w: i32, h: i32) -> bool {
        let Some(list) = &mut self.list else { return false };
        list.clip_push(x, y, w, h);
        true
    }

    fn pop_clip(&mut self) {
        if let Some(list) = &mut self.list {
            list.clip_pop();
        }
    }

    fn draw_box(
        &mut self,
        rect: [i32; 4],
        radii: [i32; 4],
        rgb0: u32,
        rgb1: u32,
        alpha: u8,
        border_w: i32,
        border_rgb: u32,
        grad_mode: i32,
    ) -> bool {
        let Some(list) = &mut self.list else { return false };
        list.box_sdf(rect, radii, rgb0, rgb1, alpha, border_w, border_rgb, grad_mode);
        true
    }

    fn draw_shadow(&mut self, rect: [i32; 4], radii: [i32; 4], blur: i32, rgb: u32, alpha: u8) -> bool {
        let Some(list) = &mut self.list else { return false };
        list.shadow_sdf(rect, radii, blur, rgb, alpha);
        true
    }

    fn draw_alpha_mask(&mut self, x: i32, y: i32, w: i32, h: i32, mask: &[u8], rgb: u32, alpha: u8) {
        if alpha == 255 {
            Backbuffer::draw_alpha_mask(self, x, y, w, h, mask, rgb);
            return;
        }
        if let Some(list) = &mut self.list {
            list.mask(x, y, w, h, mask, rgb, alpha);
            return;
        }
        let r_col = (rgb >> 16) & 0xFF;
        let g_col = (rgb >> 8) & 0xFF;
        let b_col = rgb & 0xFF;
        let bw = self.width as i32;
        let bh = self.height as i32;
        let a_mul = alpha as u32;
        for row in 0..h {
            let dy = y + row;
            if dy < 0 || dy >= bh {
                continue;
            }
            for col in 0..w {
                let dx = x + col;
                if dx < 0 || dx >= bw {
                    continue;
                }
                let idx = (row * w + col) as usize;
                let m = (*mask.get(idx).unwrap_or(&0) as u32 * a_mul) / 255;
                if m == 0 {
                    continue;
                }
                let pi = (dy * bw + dx) as usize;
                let dst = self.pixels[pi];
                let dr = (dst >> 16) & 0xFF;
                let dg = (dst >> 8) & 0xFF;
                let db = dst & 0xFF;
                let inv = 255 - m;
                let rr = (r_col * m + dr * inv) / 255;
                let gg = (g_col * m + dg * inv) / 255;
                let bb = (b_col * m + db * inv) / 255;
                self.pixels[pi] = (rr << 16) | (gg << 8) | bb;
            }
        }
    }

    fn draw_text(&mut self, font: &mut dyn MiniFont, x: i32, y: i32, text: &str, px: u16, rgb: u32) {
        // Safe downcast via raw pointer since we only ever pass BackbufferFont inside `mini`.
        let fe = unsafe { &mut *(*(font as *mut dyn MiniFont as *mut BackbufferFont)).0 };
        Backbuffer::draw_text_aa(self, fe, x, y, text, px, rgb);
    }

    fn text_width(&mut self, font: &mut dyn MiniFont, text: &str, px: u16) -> i32 {
        font.measure_text(text, px).ceil() as i32
    }
}
