//! Pelengkap: drawer samping, range slider, pemilih warna, sorotan rentang tanggal,
//! skeleton loading, dan tooltip.

use super::text_top;
use super::Area;
use crate::icons::{MiniIcon, MiniIconCache};
use crate::painter::UiPainter;
use crate::tokens::{Radius, UiTokens};
use crate::typography::{MiniFont, TypeScale};

pub const DRAWER_W: i32 = 480;

/// Panel dari kiri. Mengembalikan area tiap item; sentuhan di luar panel = tutup.
pub fn draw_drawer(
    p: &mut dyn UiPainter,
    font: &mut dyn MiniFont,
    icons: &mut MiniIconCache,
    t: &UiTokens,
    title: &str,
    items: &[(MiniIcon, &str)],
    progress: f32,
) -> Vec<Area> {
    let (w, h) = (p.width(), p.height());
    let progress = progress.clamp(0.0, 1.0);
    p.fill_rect_alpha(0, 0, w, h, 0x000000, (140.0 * progress) as u8);
    let x = -((DRAWER_W as f32 * (1.0 - progress)) as i32);
    p.fill_rect(x, 0, DRAWER_W, h, t.card_solid);
    p.draw_text(font, x + 40, 80, title, TypeScale::SECTION, t.fg);
    items
        .iter()
        .enumerate()
        .map(|(i, (icon, label))| {
            let a = (x + 16, 160 + i as i32 * 100, DRAWER_W - 32, 92);
            icons.draw(p, *icon, a.0 + 44, a.1 + 46, 36, t.fg);
            p.draw_text(font, a.0 + 92, text_top(a.1 + a.3 / 2, TypeScale::TITLE), label, TypeScale::TITLE, t.fg);
            a
        })
        .collect()
}

/// Dua pegangan di satu garis; `lo` dan `hi` dalam `0..=max`. Tinggi sentuh 44.
pub fn draw_range_slider(p: &mut dyn UiPainter, t: &UiTokens, x: i32, y: i32, w: i32, lo: i32, hi: i32, max: i32) {
    let at = |v: i32| x + w * v.clamp(0, max) / max.max(1);
    p.fill_round_alpha(x, y + 18, w, 8, 4, t.fg, 50);
    // `lo > hi` berarti rentangnya melewati ujung (mis. jam 22 sampai 7).
    if lo <= hi {
        p.fill_round(at(lo), y + 18, at(hi) - at(lo), 8, 4, t.accent);
    } else {
        p.fill_round(at(lo), y + 18, x + w - at(lo), 8, 4, t.accent);
        p.fill_round(x, y + 18, at(hi) - x, 8, 4, t.accent);
    }
    for v in [lo, hi] {
        p.fill_round(at(v) - 16, y + 6, 32, 32, 16, t.accent);
        p.fill_round(at(v) - 6, y + 16, 12, 12, 6, t.on_accent);
    }
}

/// Warna jenuh penuh dengan rona `hue` (0..360), cukup terang untuk aksen.
pub fn hue_color(hue: i32) -> u32 {
    let h = hue.rem_euclid(360) as f32 / 60.0;
    let (hi, lo) = (235.0_f32, 60.0_f32);
    let mid = lo + (hi - lo) * (1.0 - (h % 2.0 - 1.0).abs());
    let (r, g, b) = match h as u32 {
        0 => (hi, mid, lo),
        1 => (mid, hi, lo),
        2 => (lo, hi, mid),
        3 => (lo, mid, hi),
        4 => (mid, lo, hi),
        _ => (hi, lo, mid),
    };
    (r as u32) << 16 | (g as u32) << 8 | b as u32
}

/// Strip rona; `selected` menandai posisi pilihan. Tinggi sentuh `a.3`.
pub fn draw_color_picker(p: &mut dyn UiPainter, t: &UiTokens, a: Area, selected: Option<i32>) {
    let (x, y, w, h) = a;
    for dx in 0..w {
        p.fill_rect(x + dx, y, 1, h, hue_color(dx * 359 / w.max(1)));
    }
    if let Some(hue) = selected {
        let cx = x + w * hue.clamp(0, 359) / 360;
        p.fill_round(cx - 8, y - 6, 16, h + 12, 8, t.fg);
        p.fill_round(cx - 4, y - 2, 8, h + 4, 4, hue_color(hue));
    }
}

/// Latar tanggal `from..=to` di grid bulan (`cells` dari `draw_month_grid`).
pub fn draw_range_highlight(p: &mut dyn UiPainter, t: &UiTokens, cells: &[Area], from: u32, to: u32) {
    let (from, to) = (from.min(to), from.max(to));
    // Sel sebaris digabung menjadi satu pita utuh.
    let mut runs: Vec<Area> = Vec::new();
    for day in from..=to {
        let Some(&(x, y, w, h)) = cells.get(day.saturating_sub(1) as usize) else { continue };
        match runs.last_mut() {
            Some(run) if run.1 == y => run.2 = x + w - run.0,
            _ => runs.push((x, y, w, h)),
        }
    }
    for (x, y, w, h) in runs {
        p.fill_round_alpha(x + 4, y + 8, w - 8, h - 16, Radius::CONTROL, t.accent, 80);
    }
}

/// Baris tiruan selagi data dimuat; `phase` 0..1 menggerakkan kilau.
pub fn draw_skeleton(p: &mut dyn UiPainter, t: &UiTokens, a: Area, phase: f32) {
    let (x, y, w, h) = a;
    let glow = 1.0 - (phase.fract() * 2.0 - 1.0).abs();
    let alpha = 24 + (32.0 * glow) as u8;
    p.fill_round_alpha(x, y, w, h, Radius::TILE, t.fg, alpha / 2);
    p.fill_round_alpha(x + 24, y + h / 2 - 24, 48, 48, 24, t.fg, alpha);
    p.fill_round_alpha(x + 96, y + h / 2 - 22, w / 2, 18, 9, t.fg, alpha);
    p.fill_round_alpha(x + 96, y + h / 2 + 10, w / 3, 14, 7, t.fg, alpha);
}

/// Gelembung keterangan di atas titik `(cx, bottom)`.
pub fn draw_tooltip(p: &mut dyn UiPainter, font: &mut dyn MiniFont, t: &UiTokens, cx: i32, bottom: i32, text: &str) {
    let w = p.text_width(font, text, TypeScale::BODY) + 40;
    let x = (cx - w / 2).clamp(8, p.width() - w - 8);
    let y = bottom - 62;
    p.fill_round(x, y, w, 54, Radius::CONTROL, t.fg);
    p.fill_rect(cx.clamp(x + 12, x + w - 16), y + 54, 4, 8, t.fg);
    p.draw_text(font, x + 20, y + 16, text, TypeScale::BODY, t.base_bg);
}

#[cfg(test)]
mod tests {
    use super::hue_color;

    #[test]
    fn hue_covers_primaries() {
        assert_eq!(hue_color(0), 0xEB3C3C);
        assert_eq!(hue_color(120), 0x3CEB3C);
        assert_eq!(hue_color(240), 0x3C3CEB);
        assert_eq!(hue_color(360), hue_color(0));
    }
}
