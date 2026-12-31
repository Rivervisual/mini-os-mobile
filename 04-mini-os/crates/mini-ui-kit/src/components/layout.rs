//! Komponen Layout: Viewing Zone Hero, Pivot Tabs, List Row.

use super::text_top;
use crate::components::surface::draw_divider;
use crate::icons::{MiniIcon, MiniIconCache};
use crate::painter::UiPainter;
use crate::tokens::{Radius, UiTokens};
use crate::typography::{MiniFont, TypeScale};

#[allow(clippy::too_many_arguments)]
pub fn draw_hero(
    p: &mut dyn UiPainter,
    font: &mut dyn MiniFont,
    icons: &mut MiniIconCache,
    t: &UiTokens,
    x: i32,
    y: i32,
    w: i32,
    title: &str,
    subtitle: &str,
    icon: Option<MiniIcon>,
    compact: bool,
) -> i32 {
    let title_px = if compact { TypeScale::HERO_COMPACT } else { TypeScale::HERO_TITLE };
    let pad_top = if compact { 12 } else { 28 };
    let mut tx = x;
    if let Some(ic) = icon {
        let isz = if compact { 24 } else { 34 };
        icons.draw(p, ic, tx + isz as i32 / 2, y + pad_top + title_px as i32 / 2, isz, t.accent);
        tx += isz as i32 + 14;
    }
    p.draw_text(font, tx, y + pad_top, title, title_px, t.fg);
    let bottom_y = if compact || subtitle.is_empty() {
        y + pad_top + title_px as i32 + 14
    } else {
        let sy = y + pad_top + title_px as i32 + 18;
        p.draw_text(font, x + 2, sy, subtitle, TypeScale::SUB, t.fg_sec);
        sy + TypeScale::SUB as i32 + 22
    };
    draw_divider(p, t, x, bottom_y, w);
    bottom_y
}

#[allow(clippy::too_many_arguments)]
pub fn draw_pivot_row(
    p: &mut dyn UiPainter,
    font: &mut dyn MiniFont,
    t: &UiTokens,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    tabs: &[&str],
    active_idx: usize,
) -> Vec<(i32, i32, i32, i32, usize)> {
    let mut rects = Vec::with_capacity(tabs.len());
    if tabs.is_empty() {
        return rects;
    }
    let gap = 8;
    let tw = (w - gap * (tabs.len() as i32 - 1)) / tabs.len() as i32;
    for (i, label) in tabs.iter().enumerate() {
        let tx = x + i as i32 * (tw + gap);
        let active = i == active_idx;
        if active {
            p.fill_round(tx, y, tw, h, Radius::CONTROL, t.accent);
        } else {
            p.fill_round_alpha(tx, y, tw, h, Radius::CONTROL, t.ctrl_bg, t.ctrl_alpha);
            p.stroke_round_alpha(tx, y, tw, h, Radius::CONTROL, t.stroke, t.stroke_alpha);
        }
        let lw = p.text_width(font, label, TypeScale::SUB);
        let fg = if active { t.on_accent } else { t.fg_sec };
        p.draw_text(font, tx + (tw - lw) / 2, text_top(y + h / 2, TypeScale::SUB), label, TypeScale::SUB, fg);
        rects.push((tx, y, tw, h, i));
    }
    rects
}

#[allow(clippy::too_many_arguments)]
pub fn draw_list_row(
    p: &mut dyn UiPainter,
    font: &mut dyn MiniFont,
    icons: &mut MiniIconCache,
    t: &UiTokens,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    icon: Option<MiniIcon>,
    title: &str,
    sub: &str,
    right_text: &str,
) {
    let mut tx = x + 12;
    if let Some(ic) = icon {
        icons.draw(p, ic, tx + 14, y + h / 2, 24, t.accent);
        tx += 42;
    }
    if sub.is_empty() {
        p.draw_text(font, tx, text_top(y + h / 2, TypeScale::BODY), title, TypeScale::BODY, t.fg);
    } else {
        // Judul dan keterangan sebagai satu blok di tengah baris.
        let top = y + (h - (i32::from(TypeScale::BODY) + 12 + i32::from(TypeScale::SUB))) / 2;
        p.draw_text(font, tx, top, title, TypeScale::BODY, t.fg);
        p.draw_text(font, tx, top + i32::from(TypeScale::BODY) + 12, sub, TypeScale::SUB, t.fg_sec);
    }
    if !right_text.is_empty() {
        let rw = p.text_width(font, right_text, TypeScale::SUB);
        p.draw_text(font, x + w - rw - 14, text_top(y + h / 2, TypeScale::SUB), right_text, TypeScale::SUB, t.fg_sec);
    }
    draw_divider(p, t, x, y + h - 1, w);
}
