//! Konteks gambar ringkas untuk layar-layar baru (ukuran disesuaikan layar 720x1280).

use mini_ui_kit::UiPainter as _;
use mini_ui_kit::components::{draw_action_button, draw_slider_large, draw_switch, elide, ButtonKind, ControlState, HitRect};
use mini_ui_kit::{MiniIcon, MiniIconCache, UiTokens};

use super::painter_adapter::BackbufferFont;
use super::state::MiniAction;
use crate::canvas::{Backbuffer, FontEngine};

pub struct Ui<'a> {
    pub bb: &'a mut Backbuffer,
    pub fonts: &'a mut FontEngine,
    pub icons: &'a mut MiniIconCache,
    pub t: UiTokens,
    pub hits: &'a mut Vec<HitRect<MiniAction>>,
}

impl Ui<'_> {
    pub fn text_w(&mut self, s: &str, px: u16) -> i32 {
        self.fonts.measure_width(s, px) as i32
    }

    pub fn text(&mut self, x: i32, y: i32, s: &str, px: u16, rgb: u32) {
        self.bb.draw_text_aa(self.fonts, x, y, s, px, rgb);
    }

    /// Teks dipotong dengan "..." bila melebihi `max_w`.
    pub fn text_fit(&mut self, x: i32, y: i32, max_w: i32, s: &str, px: u16, rgb: u32) {
        let shown = elide(self.bb, &mut BackbufferFont(self.fonts), s, px, max_w);
        self.text(x, y, &shown, px, rgb);
    }

    pub fn text_center(&mut self, cx: i32, y: i32, s: &str, px: u16, rgb: u32) {
        let w = self.text_w(s, px);
        self.text(cx - w / 2, y, s, px, rgb);
    }

    pub fn icon(&mut self, ic: MiniIcon, cx: i32, cy: i32, size: u32, rgb: u32) {
        self.icons.draw(self.bb, ic, cx, cy, size, rgb);
    }

    /// Tombol ikon bundar berdiameter `d`, berpusat di `(cx, cy)`; `accent` untuk aksi utama.
    pub fn round_button(&mut self, cx: i32, cy: i32, d: i32, icon: MiniIcon, accent: bool, action: MiniAction) {
        let (bg, fg) = if accent { (self.t.accent, self.t.on_accent) } else { (self.t.card_solid, self.t.fg) };
        self.bb.fill_round(cx - d / 2, cy - d / 2, d, d, d / 2, bg);
        self.icons.draw(self.bb, icon, cx, cy, (d * 2 / 5) as u32, fg);
        self.hit(cx - d / 2, cy - d / 2, d, d, action);
    }

    pub fn hit(&mut self, x: i32, y: i32, w: i32, h: i32, action: MiniAction) {
        self.hits.push(HitRect::new(x, y, w, h, action));
    }

    pub fn card(&mut self, x: i32, y: i32, w: i32, h: i32) {
        let t = self.t;
        mini_ui_kit::components::draw_card(self.bb, &t, x, y, w, h);
    }

    pub fn button(&mut self, x: i32, y: i32, w: i32, h: i32, label: &str, accent: bool, action: MiniAction) {
        let kind = if accent { ButtonKind::Accent } else { ButtonKind::Standard };
        self.button_state(x, y, w, h, label, kind, ControlState::Normal, action);
    }

    /// Tombol dengan jenis dan state; yang nonaktif tidak bisa diketuk.
    #[allow(clippy::too_many_arguments)]
    pub fn button_state(&mut self, x: i32, y: i32, w: i32, h: i32, label: &str, kind: ButtonKind, state: ControlState, action: MiniAction) {
        let t = self.t;
        draw_action_button(self.bb, &mut BackbufferFont(self.fonts), self.icons, &t, (x, y, w, h), label, None, kind, state);
        if state != ControlState::Disabled {
            self.hit(x, y, w, h, action);
        }
    }

    /// Switch dengan posisi knob `p` (0 = mati, 1 = hidup) agar bisa dianimasikan.
    pub fn switch(&mut self, x: i32, y: i32, p: f32) {
        let t = self.t;
        draw_switch(self.bb, &t, x, y, p);
    }

    pub fn slider(&mut self, x: i32, y: i32, w: i32, pct: i32) {
        let t = self.t;
        draw_slider_large(self.bb, &t, x, y, w, pct);
    }
}
