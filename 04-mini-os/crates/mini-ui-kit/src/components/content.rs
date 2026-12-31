//! Komponen konten: baris yang bisa digeser, kepala bagian lipat, kontrol media, grafik,
//! indikator tarik-untuk-muat-ulang, dan perhitungan zoom/geser penampil gambar.

use super::text_top;
use super::feedback::{draw_spinner, DANGER};
use super::Area;
use crate::icons::{MiniIcon, MiniIconCache};
use crate::painter::UiPainter;
use crate::tokens::{Radius, UiTokens};
use crate::typography::{MiniFont, TypeScale};

/// Geser sejauh ini baru dianggap aksi.
pub const SWIPE_ACTION_PX: i32 = 200;

/// Latar aksi di balik baris yang sedang digeser `dx` piksel; isi baris digambar pemanggil di `dx`.
pub fn draw_swipe_actions(p: &mut dyn UiPainter, icons: &mut MiniIconCache, t: &UiTokens, a: Area, dx: i32) {
    if dx == 0 {
        return;
    }
    let armed = dx.abs() >= SWIPE_ACTION_PX;
    let (color, icon, ix) = if dx < 0 {
        (DANGER, MiniIcon::Trash, a.0 + a.2 - 56)
    } else {
        (t.accent, MiniIcon::Check, a.0 + 56)
    };
    p.fill_round_alpha(a.0, a.1, a.2, a.3, Radius::TILE, color, if armed { 255 } else { 120 });
    icons.draw(p, icon, ix, a.1 + a.3 / 2, if armed { 40 } else { 32 }, 0xFFFFFF);
}

pub fn draw_collapse_header(p: &mut dyn UiPainter, font: &mut dyn MiniFont, t: &UiTokens, a: Area, title: &str, open: bool) -> Area {
    let (x, y, w, h) = a;
    p.fill_round_alpha(x, y, w, h, Radius::TILE, t.ctrl_bg, t.ctrl_alpha);
    p.draw_text(font, x + 24, text_top(y + h / 2, TypeScale::TITLE), title, TypeScale::TITLE, t.fg);
    // Segitiga: ke atas saat terbuka, ke bawah saat tertutup.
    for i in 0..10 {
        let row = if open { 9 - i } else { i };
        p.fill_rect(x + w - 52 + i, y + h / 2 - 5 + row, 22 - i * 2, 1, t.fg_sec);
    }
    a
}

pub struct MediaHits {
    pub prev: Area,
    pub play: Area,
    pub next: Area,
    /// Garis posisi: `(x, y, lebar)`; tinggi sentuh 44.
    pub seek: (i32, i32, i32),
}

pub fn draw_media_controls(
    p: &mut dyn UiPainter,
    font: &mut dyn MiniFont,
    t: &UiTokens,
    a: Area,
    playing: bool,
    percent: i32,
    elapsed: &str,
    total: &str,
) -> MediaHits {
    let (x, y, w, _) = a;
    let percent = percent.clamp(0, 100);
    let seek = (x, y, w);
    p.fill_round_alpha(x, y + 18, w, 8, 4, t.fg, 50);
    p.fill_round(x, y + 18, w * percent / 100, 8, 4, t.accent);
    p.fill_round(x + w * percent / 100 - 14, y + 8, 28, 28, 14, t.accent);
    p.draw_text(font, x, y + 48, elapsed, TypeScale::BODY, t.fg_sec);
    let tw = p.text_width(font, total, TypeScale::BODY);
    p.draw_text(font, x + w - tw, y + 48, total, TypeScale::BODY, t.fg_sec);

    let (cx, cy) = (x + w / 2, y + 140);
    p.fill_round(cx - 56, cy - 56, 112, 112, 56, t.accent);
    if playing {
        p.fill_rect(cx - 18, cy - 22, 13, 44, t.on_accent);
        p.fill_rect(cx + 6, cy - 22, 13, 44, t.on_accent);
    } else {
        for i in 0..36 {
            p.fill_rect(cx - 12 + i, cy - 24 + i * 2 / 3, 1, 48 - i * 4 / 3, t.on_accent);
        }
    }
    // Lompat: dua segitiga dan sebuah batang.
    for (side, dir) in [(cx - 160, -1), (cx + 160, 1)] {
        p.fill_round_alpha(side - 44, cy - 44, 88, 88, 44, t.ctrl_bg, t.ctrl_alpha);
        for i in 0..24 {
            let h = 34 - i * 4 / 3;
            p.fill_rect(side + dir * (i - 14), cy - h / 2, 1, h, t.fg);
        }
        p.fill_rect(side + dir * 14 - 2, cy - 17, 5, 34, t.fg);
    }
    MediaHits { prev: (cx - 204, cy - 44, 88, 88), play: (cx - 56, cy - 56, 112, 112), next: (cx + 116, cy - 44, 88, 88), seek }
}

/// Grafik batang riwayat; `values` 0..100, terbaru di kanan.
pub fn draw_chart(p: &mut dyn UiPainter, font: &mut dyn MiniFont, t: &UiTokens, a: Area, values: &[u8], caption: &str) {
    let (x, y, w, h) = a;
    p.fill_round(x, y, w, h, Radius::TILE, t.card_solid);
    let (gx, gy, gw, gh) = (x + 24, y + 24, w - 48, h - 72);
    for pct in [0, 50, 100] {
        p.fill_rect_alpha(gx, gy + gh - gh * pct / 100, gw, 1, t.stroke, t.stroke_alpha);
    }
    const SLOTS: usize = 60;
    let shown = &values[values.len().saturating_sub(SLOTS)..];
    let step = gw / SLOTS as i32;
    let right = gx + step * SLOTS as i32;
    for (i, &v) in shown.iter().rev().enumerate() {
        let bh = gh * i32::from(v.min(100)) / 100;
        p.fill_rect(right - (i as i32 + 1) * step + 1, gy + gh - bh, (step - 2).max(1), bh, t.accent);
    }
    p.draw_text(font, x + 24, y + h - 36, caption, TypeScale::BODY, t.fg_sec);
}

/// Lingkaran tarik-untuk-muat-ulang; `pull` 0..1, berputar saat `turn` diberikan.
pub fn draw_pull_indicator(p: &mut dyn UiPainter, t: &UiTokens, cx: i32, cy: i32, pull: f32, turn: Option<f32>) {
    p.fill_round(cx - 34, cy - 34, 68, 68, 34, t.card_solid);
    p.stroke_round_alpha(cx - 34, cy - 34, 68, 68, 34, t.stroke, 60);
    draw_spinner(p, t, cx, cy, 18, turn.unwrap_or(pull.clamp(0.0, 1.0) * 0.75));
}

/// Zoom dan geser gambar di dalam bingkai; `pan` dihitung dari tengah.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Viewport {
    pub zoom: f32,
    pub pan: (f32, f32),
}

impl Default for Viewport {
    fn default() -> Self {
        Self { zoom: 1.0, pan: (0.0, 0.0) }
    }
}

pub const ZOOM_IN: f32 = 2.5;

impl Viewport {
    /// Persegi gambar di layar untuk bingkai `frame` dan ukuran gambar `image`.
    pub fn rect(&self, frame: Area, image: (i32, i32)) -> Area {
        let fit = (frame.2 as f32 / image.0.max(1) as f32).min(frame.3 as f32 / image.1.max(1) as f32);
        let (w, h) = (image.0 as f32 * fit * self.zoom, image.1 as f32 * fit * self.zoom);
        let x = frame.0 as f32 + (frame.2 as f32 - w) / 2.0 + self.pan.0;
        let y = frame.1 as f32 + (frame.3 as f32 - h) / 2.0 + self.pan.1;
        (x.round() as i32, y.round() as i32, w.round() as i32, h.round() as i32)
    }

    fn clamp(&mut self, frame: Area, image: (i32, i32)) {
        let (_, _, w, h) = self.rect(frame, image);
        let max = (((w - frame.2) / 2).max(0) as f32, ((h - frame.3) / 2).max(0) as f32);
        self.pan = (self.pan.0.clamp(-max.0, max.0), self.pan.1.clamp(-max.1, max.1));
    }

    pub fn drag(&mut self, frame: Area, image: (i32, i32), dx: i32, dy: i32) {
        self.pan.0 += dx as f32;
        self.pan.1 += dy as f32;
        self.clamp(frame, image);
    }

    /// Ketuk ganda: perbesar pada titik yang diketuk, atau kembali pas layar.
    pub fn double_tap(&mut self, frame: Area, image: (i32, i32), x: i32, y: i32) {
        if self.zoom > 1.0 {
            *self = Self::default();
            return;
        }
        self.zoom = ZOOM_IN;
        let from_center = ((x - frame.0 - frame.2 / 2) as f32, (y - frame.1 - frame.3 / 2) as f32);
        self.pan = (-from_center.0 * (ZOOM_IN - 1.0), -from_center.1 * (ZOOM_IN - 1.0));
        self.clamp(frame, image);
    }
}

#[cfg(test)]
mod tests {
    use super::{Viewport, ZOOM_IN};

    #[test]
    fn zoom_keeps_image_inside_frame() {
        let (frame, image) = ((0, 0, 720, 1280), (360, 640));
        let mut v = Viewport::default();
        assert_eq!(v.rect(frame, image), (0, 0, 720, 1280));
        v.drag(frame, image, 100, 100);
        assert_eq!(v.pan, (0.0, 0.0), "tidak bisa digeser sebelum diperbesar");
        v.double_tap(frame, image, 0, 0);
        assert_eq!(v.zoom, ZOOM_IN);
        assert_eq!(&v.rect(frame, image).0, &0, "pojok kiri tetap di pojok");
        v.drag(frame, image, -100_000, 0);
        let r = v.rect(frame, image);
        assert_eq!(r.0 + r.2, 720);
        v.double_tap(frame, image, 5, 5);
        assert_eq!(v, Viewport::default());
    }
}
