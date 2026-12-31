//! Komponen KeyPad 3-kolom (Phone) & 4-kolom (Calculator).

use super::text_top;
use crate::painter::UiPainter;
use crate::tokens::{Radius, UiTokens};
use crate::typography::{MiniFont, TypeScale};

#[allow(clippy::too_many_arguments)]
pub fn draw_keypad_3col(
    p: &mut dyn UiPainter,
    font: &mut dyn MiniFont,
    t: &UiTokens,
    x: i32,
    y: i32,
    w: i32,
    key_h: i32,
    keys: &[&str],
) -> Vec<(i32, i32, i32, i32, usize)> {
    draw_keypad_grid(p, font, t, x, y, w, key_h, 3, keys, None)
}

#[allow(clippy::too_many_arguments)]
pub fn draw_keypad_4col(
    p: &mut dyn UiPainter,
    font: &mut dyn MiniFont,
    t: &UiTokens,
    x: i32,
    y: i32,
    w: i32,
    key_h: i32,
    keys: &[&str],
    accent_key: Option<&str>,
) -> Vec<(i32, i32, i32, i32, usize)> {
    draw_keypad_grid(p, font, t, x, y, w, key_h, 4, keys, accent_key)
}

#[allow(clippy::too_many_arguments)]
fn draw_keypad_grid(
    p: &mut dyn UiPainter,
    font: &mut dyn MiniFont,
    t: &UiTokens,
    x: i32,
    y: i32,
    w: i32,
    key_h: i32,
    cols: i32,
    keys: &[&str],
    accent_key: Option<&str>,
) -> Vec<(i32, i32, i32, i32, usize)> {
    let gap = 10;
    let kw = (w - gap * (cols - 1)) / cols;
    let mut rects = Vec::with_capacity(keys.len());
    for (i, &label) in keys.iter().enumerate() {
        let col = (i as i32) % cols;
        let row = (i as i32) / cols;
        let kx = x + col * (kw + gap);
        let ky = y + row * (key_h + gap);
        let is_acc = accent_key == Some(label);
        if is_acc {
            p.fill_round(kx, ky, kw, key_h, Radius::CONTROL, t.accent);
        } else {
            p.fill_round_alpha(kx, ky, kw, key_h, Radius::CONTROL, t.ctrl_bg, t.ctrl_alpha);
            p.stroke_round_alpha(kx, ky, kw, key_h, Radius::CONTROL, t.stroke, t.stroke_alpha);
        }
        let lw = p.text_width(font, label, TypeScale::TITLE);
        let fg = if is_acc { t.on_accent } else { t.fg };
        p.draw_text(font, kx + (kw - lw) / 2, text_top(ky + key_h / 2, TypeScale::TITLE), label, TypeScale::TITLE, fg);
        rects.push((kx, ky, kw, key_h, i));
    }
    rects
}
