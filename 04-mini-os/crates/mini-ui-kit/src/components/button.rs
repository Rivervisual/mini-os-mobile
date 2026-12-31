//! Komponen Tombol & Swatch Accent Fluent 2.

use super::text_top;
use crate::icons::{MiniIcon, MiniIconCache};
use crate::painter::UiPainter;
use crate::tokens::{Radius, UiTokens};
use crate::typography::{MiniFont, TypeScale};

#[allow(clippy::too_many_arguments)]
pub fn draw_button(
    p: &mut dyn UiPainter,
    font: &mut dyn MiniFont,
    icons: &mut MiniIconCache,
    t: &UiTokens,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    label: &str,
    icon: Option<MiniIcon>,
    hovered: bool,
) {
    let fill = if hovered { t.ctrl_hover } else { t.ctrl_bg };
    let alpha = if hovered { 230 } else { t.ctrl_alpha };
    p.fill_round_alpha(x, y, w, h, Radius::CONTROL, fill, alpha);
    p.stroke_round_alpha(x, y, w, h, Radius::CONTROL, t.stroke, t.stroke_alpha);
    if w > 18 {
        p.fill_rect_alpha(x + 8, y, w - 16, 1, t.stroke_top, t.stroke_top_alpha);
    }
    draw_btn_content(p, font, icons, x, y, w, h, label, icon, t.fg);
}

#[allow(clippy::too_many_arguments)]
pub fn draw_accent_button(
    p: &mut dyn UiPainter,
    font: &mut dyn MiniFont,
    icons: &mut MiniIconCache,
    t: &UiTokens,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    label: &str,
    icon: Option<MiniIcon>,
) {
    p.fill_round(x, y, w, h, Radius::CONTROL, t.accent);
    draw_btn_content(p, font, icons, x, y, w, h, label, icon, t.on_accent);
}

#[allow(clippy::too_many_arguments)]
fn draw_btn_content(
    p: &mut dyn UiPainter,
    font: &mut dyn MiniFont,
    icons: &mut MiniIconCache,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    label: &str,
    icon: Option<MiniIcon>,
    fg: u32,
) {
    let px = TypeScale::SUB;
    let tw = if label.is_empty() { 0 } else { p.text_width(font, label, px) };
    let iw = if icon.is_some() { 24 } else { 0 };
    let gap = if icon.is_some() && !label.is_empty() { 8 } else { 0 };
    let total = iw + gap + tw;
    let mut cx = x + (w - total) / 2;
    let cy = y + h / 2;
    if let Some(ic) = icon {
        icons.draw(p, ic, cx + 12, cy, 22, fg);
        cx += iw + gap;
    }
    if !label.is_empty() {
        p.draw_text(font, cx, text_top(y + h / 2, px), label, px, fg);
    }
}

pub fn draw_swatch(
    p: &mut dyn UiPainter,
    t: &UiTokens,
    x: i32,
    y: i32,
    size: i32,
    rgb: u32,
    active: bool,
) {
    p.fill_round(x, y, size, size, Radius::MINI + 2, rgb);
    if active {
        p.stroke_round_alpha(x - 2, y - 2, size + 4, size + 4, Radius::MINI + 4, t.fg, 255);
    }
}
