//! Komponen Kontrol Input: Badge, Progress, Slider, Switch, Input, Checkbox Row.

use super::{elide, text_top};
use crate::icons::{MiniIcon, MiniIconCache};
use crate::painter::UiPainter;
use crate::tokens::{Radius, UiTokens};
use crate::typography::{MiniFont, TypeScale};

pub fn draw_badge(
    p: &mut dyn UiPainter,
    font: &mut dyn MiniFont,
    t: &UiTokens,
    x: i32,
    y: i32,
    label: &str,
) {
    let tw = p.text_width(font, label, TypeScale::MICRO);
    let bw = (tw + 18).max(36);
    let bh = 34;
    p.fill_round(x - bw, y, bw, bh, Radius::MINI, t.accent);
    p.draw_text(font, x - bw + (bw - tw) / 2, text_top(y + bh / 2, TypeScale::MICRO), label, TypeScale::MICRO, t.on_accent);
}

pub fn draw_progress(p: &mut dyn UiPainter, t: &UiTokens, x: i32, y: i32, w: i32, h: i32, pct: i32) {
    let r = (h / 2).max(2);
    p.fill_round_alpha(x, y, w, h, r, t.divider, t.divider_alpha);
    let fw = (w * pct.clamp(0, 100)) / 100;
    if fw > 0 {
        p.fill_round(x, y, fw.max(h), h, r, t.accent);
    }
}

pub fn draw_slider(p: &mut dyn UiPainter, t: &UiTokens, x: i32, y: i32, w: i32, h: i32, pct: i32) {
    let track_h = 6;
    let ty = y + (h - track_h) / 2;
    p.fill_round_alpha(x, ty, w, track_h, 3, t.divider, t.divider_alpha);
    let clamped = pct.clamp(0, 100);
    let fw = (w * clamped) / 100;
    if fw > 0 {
        p.fill_round(x, ty, fw.max(6), track_h, 3, t.accent);
    }
    let thumb_r = 11;
    let tx = (x + fw).clamp(x + thumb_r, x + w - thumb_r);
    let cy = y + h / 2;
    p.fill_round(tx - thumb_r, cy - thumb_r, thumb_r * 2, thumb_r * 2, thumb_r, t.accent);
    p.stroke_round_alpha(tx - thumb_r, cy - thumb_r, thumb_r * 2, thumb_r * 2, thumb_r, t.card_solid, 255);
}

/// Switch 80x44. `pos` = posisi knob (0 mati .. 1 hidup) agar bisa dianimasikan.
pub fn draw_switch(p: &mut dyn UiPainter, t: &UiTokens, x: i32, y: i32, pos: f32) {
    let pos = pos.clamp(0.0, 1.0);
    if pos > 0.5 {
        p.fill_round(x, y, 80, 44, 22, t.accent);
    } else {
        p.fill_round_alpha(x, y, 80, 44, 22, t.ctrl_bg, t.ctrl_alpha.saturating_add(30));
    }
    let knob = if pos > 0.5 { t.on_accent } else { t.fg_sec };
    p.fill_round(x + 7 + (36.0 * pos) as i32, y + 7, 30, 30, 15, knob);
}

/// Slider sentuh setinggi 44 px dengan knob 36 px.
pub fn draw_slider_large(p: &mut dyn UiPainter, t: &UiTokens, x: i32, y: i32, w: i32, pct: i32) {
    let fw = w * pct.clamp(0, 100) / 100;
    p.fill_round_alpha(x, y + 17, w, 10, 5, t.divider, t.divider_alpha.saturating_add(30));
    p.fill_round(x, y + 17, fw.max(10), 10, 5, t.accent);
    let tx = (x + fw).clamp(x + 18, x + w - 18);
    p.fill_round(tx - 18, y + 4, 36, 36, 18, t.accent);
}

#[allow(clippy::too_many_arguments)]
pub fn draw_input(
    p: &mut dyn UiPainter,
    font: &mut dyn MiniFont,
    t: &UiTokens,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    text: &str,
    placeholder: &str,
    focused: bool,
) {
    p.fill_round_alpha(x, y, w, h, Radius::CONTROL, t.ctrl_bg, t.ctrl_alpha);
    p.stroke_round_alpha(x, y, w, h, Radius::CONTROL, t.stroke, t.stroke_alpha);
    let line_col = if focused { t.accent } else { t.fg_ter };
    let line_h = if focused { 3 } else { 2 };
    p.fill_rect(x + 6, y + h - line_h, w - 12, line_h, line_col);
    let (shown, col) = if text.is_empty() {
        (placeholder, t.fg_ter)
    } else {
        (text, t.fg)
    };
    p.draw_text(font, x + 14, text_top(y + h / 2, TypeScale::SUB), shown, TypeScale::SUB, col);
}

#[allow(clippy::too_many_arguments)]
pub fn draw_checkbox_row(
    p: &mut dyn UiPainter,
    font: &mut dyn MiniFont,
    icons: &mut MiniIconCache,
    t: &UiTokens,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    text: &str,
    done: bool,
) {
    let bx = x;
    let by = y + (h - 22) / 2;
    if done {
        p.fill_round(bx, by, 22, 22, 5, t.accent);
        icons.draw(p, MiniIcon::Check, bx + 11, by + 11, 18, t.on_accent);
    } else {
        p.stroke_round_alpha(bx, by, 22, 22, 5, t.fg_ter, 220);
    }
    let col = if done { t.fg_ter } else { t.fg };
    let shown = elide(p, font, text, TypeScale::SUB, w - 36);
    p.draw_text(font, x + 32, text_top(y + h / 2, TypeScale::SUB), &shown, TypeScale::SUB, col);
    if done {
        let tw = p.text_width(font, &shown, TypeScale::SUB);
        p.fill_rect(x + 32, y + h / 2, tw, 1, t.fg_ter);
    }
}
