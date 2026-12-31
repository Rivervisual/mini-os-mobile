//! Abstraksi painter minimal agar `mini-ui-kit` bisa merender ke backend framebuffer apa pun.

use crate::typography::MiniFont;

pub trait UiPainter {
    fn width(&self) -> i32;
    fn height(&self) -> i32;

    fn fill_rect(&mut self, x: i32, y: i32, w: i32, h: i32, rgb: u32);
    fn fill_rect_alpha(&mut self, x: i32, y: i32, w: i32, h: i32, rgb: u32, alpha: u8);
    fn fill_round(&mut self, x: i32, y: i32, w: i32, h: i32, r: i32, rgb: u32);
    fn fill_round_alpha(&mut self, x: i32, y: i32, w: i32, h: i32, r: i32, rgb: u32, alpha: u8);
    fn stroke_round_alpha(&mut self, x: i32, y: i32, w: i32, h: i32, r: i32, rgb: u32, alpha: u8);
    fn draw_alpha_mask(&mut self, x: i32, y: i32, w: i32, h: i32, mask: &[u8], rgb: u32, alpha: u8);
    /// Varian `draw_alpha_mask` dengan kunci stabil (mis. ID glif) agar jalur GPU tidak meng-hash ulang seluruh byte mask.
    fn draw_alpha_mask_keyed(&mut self, _key: u64, x: i32, y: i32, w: i32, h: i32, mask: &[u8], rgb: u32, alpha: u8) {
        self.draw_alpha_mask(x, y, w, h, mask, rgb, alpha);
    }
    /// Hardware scissor clip GPU; kembalikan `true` bila didukung backend (wajib dipasangkan `pop_clip`).
    fn push_clip(&mut self, _x: i32, _y: i32, _w: i32, _h: i32) -> bool {
        false
    }
    fn pop_clip(&mut self) {}
    /// Kotak SDF GPU 1 draw call (per-corner radius, gradient, border tebal).
    #[allow(clippy::too_many_arguments)]
    fn draw_box(
        &mut self,
        _rect: [i32; 4],
        _radii: [i32; 4],
        _rgb0: u32,
        _rgb1: u32,
        _alpha: u8,
        _border_w: i32,
        _border_rgb: u32,
        _grad_mode: i32,
    ) -> bool {
        false
    }
    /// Drop-shadow analitik SDF GPU 1 draw call.
    fn draw_shadow(&mut self, _rect: [i32; 4], _radii: [i32; 4], _blur: i32, _rgb: u32, _alpha: u8) -> bool {
        false
    }
    fn draw_text(&mut self, font: &mut dyn MiniFont, x: i32, y: i32, text: &str, px: u16, rgb: u32);
    fn text_width(&mut self, font: &mut dyn MiniFont, text: &str, px: u16) -> i32;
}
