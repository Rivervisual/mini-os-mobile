//! Permukaan Fluent 2: Mica, Acrylic, Card, Divider dengan 1px highlight atas.

use crate::painter::UiPainter;
use crate::tokens::{Radius, UiTokens};

pub fn draw_mica_box(
    p: &mut dyn UiPainter,
    t: &UiTokens,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    r: i32,
    hovered: bool,
) {
    let (bg, alpha, _) = t.tile_surface();
    let fill = if hovered && t.tile_style == crate::tokens::TileStyle::Mica {
        t.mica_hover
    } else {
        bg
    };
    p.fill_round_alpha(x, y, w, h, r, fill, if hovered { alpha.saturating_add(24) } else { alpha });
    p.stroke_round_alpha(x, y, w, h, r, t.stroke, t.stroke_alpha);
    // Highlight atas tipis khas Fluent 2 / WinUI 3
    if w > r * 2 {
        p.fill_rect_alpha(x + r, y, w - r * 2, 1, t.stroke_top, t.stroke_top_alpha);
    }
}

pub fn draw_acrylic(p: &mut dyn UiPainter, t: &UiTokens, x: i32, y: i32, w: i32, h: i32, r: i32) {
    p.fill_round_alpha(x, y, w, h, r, t.acrylic_bg, t.acrylic_alpha);
    p.stroke_round_alpha(x, y, w, h, r, t.stroke, t.stroke_alpha);
    if w > r * 2 {
        p.fill_rect_alpha(x + r, y, w - r * 2, 1, t.stroke_top, t.stroke_top_alpha);
    }
}

pub fn draw_card(p: &mut dyn UiPainter, t: &UiTokens, x: i32, y: i32, w: i32, h: i32) {
    p.fill_round_alpha(x, y, w, h, Radius::TILE, t.card_bg, t.card_alpha);
    p.stroke_round_alpha(x, y, w, h, Radius::TILE, t.stroke, t.stroke_alpha);
    if w > Radius::TILE * 2 {
        p.fill_rect_alpha(x + Radius::TILE, y, w - Radius::TILE * 2, 1, t.stroke_top, t.stroke_top_alpha);
    }
}

pub fn draw_divider(p: &mut dyn UiPainter, t: &UiTokens, x: i32, y: i32, w: i32) {
    p.fill_rect_alpha(x, y, w, 1, t.divider, t.divider_alpha);
}
