//! Navigasi & pemilihan: top bar, bottom nav, judul bagian, radio, segmented, chips,
//! stepper, wheel picker, kalender bulan, titik halaman, scrollbar, avatar, pencarian.

use super::text_top;
use super::Area;
use crate::icons::{MiniIcon, MiniIconCache};
use crate::painter::UiPainter;
use crate::tokens::{Radius, UiTokens};
use crate::typography::{MiniFont, TypeScale};

fn centered(p: &mut dyn UiPainter, font: &mut dyn MiniFont, a: Area, s: &str, px: u16, rgb: u32) {
    let tw = p.text_width(font, s, px);
    p.draw_text(font, a.0 + (a.2 - tw) / 2, text_top(a.1 + a.3 / 2, px), s, px, rgb);
}

/// Bar judul dengan tombol kembali. Mengembalikan area tombol kembali dan aksi kanan.
pub fn draw_top_bar(
    p: &mut dyn UiPainter,
    font: &mut dyn MiniFont,
    icons: &mut MiniIconCache,
    t: &UiTokens,
    y: i32,
    title: &str,
    action: Option<MiniIcon>,
) -> (Area, Option<Area>) {
    let w = p.width();
    icons.draw(p, MiniIcon::Back, 52, y + 48, 36, t.fg);
    p.draw_text(font, 108, text_top(y + 48, TypeScale::SECTION), title, TypeScale::SECTION, t.fg);
    let right = action.map(|ic| {
        icons.draw(p, ic, w - 52, y + 48, 34, t.fg);
        (w - 96, y, 96, 96)
    });
    ((0, y, 96, 96), right)
}

/// Navigasi bawah (2-5 tujuan).
pub fn draw_bottom_nav(
    p: &mut dyn UiPainter,
    font: &mut dyn MiniFont,
    icons: &mut MiniIconCache,
    t: &UiTokens,
    y: i32,
    items: &[(MiniIcon, &str)],
    active: usize,
) -> Vec<Area> {
    let w = p.width();
    let iw = w / items.len().max(1) as i32;
    p.fill_rect(0, y, w, 112, t.card_solid);
    p.fill_rect_alpha(0, y, w, 1, t.divider, t.divider_alpha);
    items
        .iter()
        .enumerate()
        .map(|(i, &(icon, label))| {
            let x = i as i32 * iw;
            let on = i == active;
            if on {
                p.fill_round_alpha(x + iw / 2 - 40, y + 12, 80, 48, 24, t.accent_soft, t.accent_soft_alpha);
            }
            let fg = if on { t.accent } else { t.fg_sec };
            icons.draw(p, icon, x + iw / 2, y + 36, 32, fg);
            centered(p, font, (x, y + 66, iw, 34), label, TypeScale::SUB, fg);
            (x, y, iw, 112)
        })
        .collect()
}

pub fn draw_section_header(p: &mut dyn UiPainter, font: &mut dyn MiniFont, t: &UiTokens, x: i32, y: i32, label: &str) {
    p.draw_text(font, x, y + 12, label, TypeScale::LABEL, t.accent);
}

/// Daftar pilihan tunggal.
#[allow(clippy::too_many_arguments)]
pub fn draw_radio_group(
    p: &mut dyn UiPainter,
    font: &mut dyn MiniFont,
    t: &UiTokens,
    x: i32,
    y: i32,
    w: i32,
    options: &[&str],
    selected: usize,
) -> Vec<Area> {
    options
        .iter()
        .enumerate()
        .map(|(i, label)| {
            let ry = y + i as i32 * 84;
            let (cx, cy) = (x + 20, ry + 42);
            if i == selected {
                p.fill_round(cx - 18, cy - 18, 36, 36, 18, t.accent);
                p.fill_round(cx - 7, cy - 7, 14, 14, 7, t.on_accent);
            } else {
                p.fill_round(cx - 18, cy - 18, 36, 36, 18, t.fg_ter);
                p.fill_round(cx - 15, cy - 15, 30, 30, 15, t.card_solid);
            }
            p.draw_text(font, x + 60, text_top(ry + 42, TypeScale::TITLE), label, TypeScale::TITLE, t.fg);
            (x, ry, w, 84)
        })
        .collect()
}

/// Segmented control. `pos` = posisi sorotan (boleh pecahan agar bisa dianimasikan).
#[allow(clippy::too_many_arguments)]
pub fn draw_segmented(
    p: &mut dyn UiPainter,
    font: &mut dyn MiniFont,
    t: &UiTokens,
    x: i32,
    y: i32,
    w: i32,
    labels: &[&str],
    pos: f32,
) -> Vec<Area> {
    let n = labels.len().max(1) as i32;
    let sw = (w - 8) / n;
    p.fill_round_alpha(x, y, w, 80, Radius::CONTROL + 4, t.ctrl_bg, t.ctrl_alpha);
    let pos = pos.clamp(0.0, (n - 1) as f32);
    p.fill_round(x + 4 + (pos * sw as f32) as i32, y + 4, sw, 72, Radius::CONTROL, t.accent);
    labels
        .iter()
        .enumerate()
        .map(|(i, label)| {
            let a = (x + 4 + i as i32 * sw, y, sw, 80);
            let fg = if (pos - i as f32).abs() < 0.5 { t.on_accent } else { t.fg };
            centered(p, font, a, label, TypeScale::TITLE, fg);
            a
        })
        .collect()
}

/// Chips yang pindah baris otomatis. `selected` = bitmask. Mengembalikan area dan tinggi total.
#[allow(clippy::too_many_arguments)]
pub fn draw_chips(
    p: &mut dyn UiPainter,
    font: &mut dyn MiniFont,
    t: &UiTokens,
    x: i32,
    y: i32,
    w: i32,
    labels: &[&str],
    selected: u64,
) -> (Vec<Area>, i32) {
    let (mut cx, mut cy) = (x, y);
    let mut hits = Vec::with_capacity(labels.len());
    for (i, label) in labels.iter().enumerate() {
        let cw = (p.text_width(font, label, TypeScale::TITLE) + 52).min(w);
        if cx > x && cx + cw > x + w {
            cx = x;
            cy += 80;
        }
        let on = i < 64 && selected & (1 << i) != 0;
        if on {
            p.fill_round(cx, cy, cw, 66, 33, t.accent);
        } else {
            p.fill_round_alpha(cx, cy, cw, 66, 33, t.ctrl_bg, t.ctrl_alpha);
            p.stroke_round_alpha(cx, cy, cw, 66, 33, t.stroke, t.stroke_alpha);
        }
        centered(p, font, (cx, cy, cw, 66), label, TypeScale::TITLE, if on { t.on_accent } else { t.fg });
        hits.push((cx, cy, cw, 66));
        cx += cw + 14;
    }
    (hits, cy + 66 - y)
}

/// Tombol minus/plus dengan nilai di tengah. Mengembalikan (area minus, area plus).
pub fn draw_stepper(p: &mut dyn UiPainter, font: &mut dyn MiniFont, t: &UiTokens, x: i32, y: i32, value: &str) -> (Area, Area) {
    let minus = (x, y, 80, 80);
    let plus = (x + 200, y, 80, 80);
    for (a, sign) in [(minus, "-"), (plus, "+")] {
        p.fill_round_alpha(a.0, a.1, a.2, a.3, Radius::CONTROL, t.ctrl_bg, t.ctrl_alpha);
        p.stroke_round_alpha(a.0, a.1, a.2, a.3, Radius::CONTROL, t.stroke, t.stroke_alpha);
        centered(p, font, a, sign, TypeScale::HERO_TITLE, t.fg);
    }
    centered(p, font, (x + 80, y, 120, 80), value, TypeScale::SECTION, t.fg);
    (minus, plus)
}

/// Satu kolom wheel picker (5 baris terlihat, pilihan di tengah, melingkar).
/// Mengembalikan area (atas, bawah) untuk mundur/maju satu nilai.
#[allow(clippy::too_many_arguments)]
pub fn draw_wheel(
    p: &mut dyn UiPainter,
    font: &mut dyn MiniFont,
    t: &UiTokens,
    x: i32,
    y: i32,
    w: i32,
    items: &[&str],
    selected: usize,
) -> (Area, Area) {
    const ROW: i32 = 76;
    p.fill_round_alpha(x, y + ROW * 2, w, ROW, Radius::CONTROL, t.accent_soft, t.accent_soft_alpha);
    let n = items.len() as i32;
    if n > 0 {
        for off in -2..=2 {
            let i = (selected as i32 + off).rem_euclid(n) as usize;
            let (px, rgb) = match off.abs() {
                0 => (TypeScale::HERO_TITLE, t.fg),
                1 => (TypeScale::SECTION, t.fg_sec),
                _ => (TypeScale::TITLE, t.fg_ter),
            };
            centered(p, font, (x, y + (off + 2) * ROW, w, ROW), items[i], px, rgb);
        }
    }
    ((x, y, w, ROW * 2), (x, y + ROW * 3, w, ROW * 2))
}

/// Kalender satu bulan. `first_weekday` 0 = Senin. Mengembalikan area tanggal 1..=`days`.
#[allow(clippy::too_many_arguments)]
pub fn draw_month_grid(
    p: &mut dyn UiPainter,
    font: &mut dyn MiniFont,
    t: &UiTokens,
    x: i32,
    y: i32,
    w: i32,
    first_weekday: u32,
    days: u32,
    today: u32,
    selected: u32,
) -> Vec<Area> {
    let cw = w / 7;
    for (i, d) in ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"].iter().enumerate() {
        centered(p, font, (x + i as i32 * cw, y, cw, 48), d, TypeScale::SUB, t.fg_ter);
    }
    (1..=days)
        .map(|day| {
            let cell = first_weekday % 7 + day - 1;
            let a = (x + (cell % 7) as i32 * cw, y + 56 + (cell / 7) as i32 * 80, cw, 80);
            let (cx, cy) = (a.0 + cw / 2, a.1 + 40);
            let mut fg = if day == today { t.accent } else { t.fg };
            if day == selected {
                p.fill_round(cx - 34, cy - 34, 68, 68, 34, t.accent);
                fg = t.on_accent;
            }
            centered(p, font, a, &day.to_string(), TypeScale::TITLE, fg);
            a
        })
        .collect()
}

/// Titik halaman; `pos` boleh pecahan selagi digeser.
pub fn draw_page_dots(p: &mut dyn UiPainter, t: &UiTokens, cx: i32, y: i32, count: usize, pos: f32) {
    let x0 = cx - (count as i32 * 28 - 12) / 2;
    for i in 0..count {
        let near = (1.0 - (pos - i as f32).abs()).clamp(0.0, 1.0);
        let alpha = (80.0 + 175.0 * near) as u8;
        p.fill_round_alpha(x0 + i as i32 * 28, y, 16, 16, 8, t.accent, alpha);
    }
}

/// Indikator gulir di tepi kanan area `view`; tidak digambar bila isi muat.
pub fn draw_scrollbar(p: &mut dyn UiPainter, t: &UiTokens, view: Area, content_h: i32, scroll: i32) {
    let (x, y, w, h) = view;
    if content_h <= h || h <= 0 {
        return;
    }
    let thumb = (h * h / content_h).clamp(48.min(h), h);
    let ty = y + (h - thumb) * scroll.clamp(0, content_h - h) / (content_h - h);
    p.fill_round_alpha(x + w - 8, ty, 6, thumb, 3, t.fg_ter, 170);
}

/// Avatar bundar berisi inisial.
pub fn draw_avatar(p: &mut dyn UiPainter, font: &mut dyn MiniFont, t: &UiTokens, x: i32, y: i32, size: i32, name: &str) {
    let initials: String = name.split_whitespace().filter_map(|s| s.chars().next()).take(2).flat_map(char::to_uppercase).collect();
    p.fill_round(x, y, size, size, size / 2, t.accent);
    centered(p, font, (x, y, size, size), &initials, (size * 2 / 5).max(12) as u16, t.on_accent);
}

/// Kotak pencarian; tombol hapus muncul bila terisi. Mengembalikan (area kotak, area hapus).
#[allow(clippy::too_many_arguments)]
pub fn draw_search_field(
    p: &mut dyn UiPainter,
    font: &mut dyn MiniFont,
    icons: &mut MiniIconCache,
    t: &UiTokens,
    x: i32,
    y: i32,
    w: i32,
    text: &str,
    placeholder: &str,
) -> (Area, Option<Area>) {
    p.fill_round_alpha(x, y, w, 84, 42, t.ctrl_bg, t.ctrl_alpha);
    p.stroke_round_alpha(x, y, w, 84, 42, t.stroke, t.stroke_alpha);
    icons.draw(p, MiniIcon::Search, x + 44, y + 42, 30, t.fg_sec);
    let (shown, rgb) = if text.is_empty() { (placeholder, t.fg_ter) } else { (text, t.fg) };
    p.draw_text(font, x + 80, text_top(y + 42, TypeScale::TITLE), shown, TypeScale::TITLE, rgb);
    let clear = (!text.is_empty()).then(|| {
        icons.draw(p, MiniIcon::Close, x + w - 44, y + 42, 28, t.fg_sec);
        (x + w - 84, y, 84, 84)
    });
    ((x, y, w, 84), clear)
}
