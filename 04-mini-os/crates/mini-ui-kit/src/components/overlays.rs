//! Komponen Overlays: Toast, Volume Flyout, Quick Settings Tile, Gesture HUD, Edge Back Pill, Reach Banner.

use super::text_top;
use crate::components::controls::draw_slider;
use crate::components::surface::draw_acrylic;
use crate::icons::{MiniIcon, MiniIconCache};
use crate::painter::UiPainter;
use crate::tokens::{Radius, UiTokens};
use crate::typography::{MiniFont, TypeScale};

#[allow(clippy::too_many_arguments)]
pub fn draw_toast(
    p: &mut dyn UiPainter,
    font: &mut dyn MiniFont,
    icons: &mut MiniIconCache,
    t: &UiTokens,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    icon: MiniIcon,
    title: &str,
    body: &str,
) {
    draw_acrylic(p, t, x, y, w, h, Radius::TILE);
    icons.draw(p, icon, x + 32, y + h / 2, 26, t.accent);
    // Judul dan isi sebagai satu blok di tengah tinggi, sejajar dengan ikon.
    const GAP: i32 = 10;
    let top = y + (h - (i32::from(TypeScale::LABEL) + GAP + i32::from(TypeScale::SUB))) / 2;
    p.draw_text(font, x + 58, top, title, TypeScale::LABEL, t.fg);
    p.draw_text(font, x + 58, top + i32::from(TypeScale::LABEL) + GAP, body, TypeScale::SUB, t.fg_sec);
}

#[allow(clippy::too_many_arguments)]
pub fn draw_vol_flyout(
    p: &mut dyn UiPainter,
    font: &mut dyn MiniFont,
    icons: &mut MiniIconCache,
    t: &UiTokens,
    x: i32,
    y: i32,
    w: i32,
    vol: i32,
) {
    let h = 60;
    draw_acrylic(p, t, x, y, w, h, Radius::TILE);
    icons.draw(p, MiniIcon::Volume, x + 28, y + h / 2, 24, t.fg);
    draw_slider(p, t, x + 56, y + 12, w - 122, 36, vol);
    let vs = format!("{vol}");
    p.draw_text(font, x + w - 52, text_top(y + h / 2, TypeScale::SUB), &vs, TypeScale::SUB, t.fg);
}

#[allow(clippy::too_many_arguments)]
pub fn draw_qs_tile(
    p: &mut dyn UiPainter,
    font: &mut dyn MiniFont,
    icons: &mut MiniIconCache,
    t: &UiTokens,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    icon: MiniIcon,
    label: &str,
    active: bool,
) {
    if active {
        p.fill_round(x, y, w, h, Radius::CONTROL, t.accent);
    } else {
        p.fill_round_alpha(x, y, w, h, Radius::CONTROL, t.ctrl_bg, t.ctrl_alpha);
        p.stroke_round_alpha(x, y, w, h, Radius::CONTROL, t.stroke, t.stroke_alpha);
    }
    let fg = if active { t.on_accent } else { t.fg };
    icons.draw(p, icon, x + w / 2, y + h / 2 - 12, 24, fg);
    let lw = p.text_width(font, label, TypeScale::MICRO);
    p.draw_text(font, x + (w - lw) / 2, y + h - 36, label, TypeScale::MICRO, fg);
}

#[allow(clippy::too_many_arguments)]
pub fn draw_gesture_hud(
    p: &mut dyn UiPainter,
    font: &mut dyn MiniFont,
    icons: &mut MiniIconCache,
    t: &UiTokens,
    cx: i32,
    y: i32,
    icon: MiniIcon,
    label: &str,
) {
    let lw = p.text_width(font, label, TypeScale::SUB);
    let w = lw + 62;
    let h = 52;
    let x = cx - w / 2;
    draw_acrylic(p, t, x, y, w, h, h / 2);
    icons.draw(p, icon, x + 22, y + h / 2, 20, t.accent);
    p.draw_text(font, x + 40, text_top(y + h / 2, TypeScale::SUB), label, TypeScale::SUB, t.fg);
}

pub fn draw_edge_back_pill(
    p: &mut dyn UiPainter,
    icons: &mut MiniIconCache,
    t: &UiTokens,
    x: i32,
    y: i32,
    ready: bool,
) {
    let w = 48;
    let h = 76;
    if ready {
        p.fill_round(x, y - h / 2, w, h, w / 2, t.accent);
        icons.draw(p, MiniIcon::Back, x + w / 2, y, 24, t.on_accent);
    } else {
        draw_acrylic(p, t, x, y - h / 2, w, h, w / 2);
        icons.draw(p, MiniIcon::Back, x + w / 2, y, 24, t.fg);
    }
}

pub fn draw_reach_banner(p: &mut dyn UiPainter, font: &mut dyn MiniFont, t: &UiTokens, w: i32, h: i32) {
    let title = "One-Hand Reach Active";
    let sub = "Tap here or swipe up to return";
    let tw = p.text_width(font, title, TypeScale::LABEL);
    let sw = p.text_width(font, sub, TypeScale::SUB);
    p.draw_text(font, (w - tw) / 2, h / 2 - 28, title, TypeScale::LABEL, t.accent);
    p.draw_text(font, (w - sw) / 2, h / 2 + 6, sub, TypeScale::SUB, t.fg_sec);
}
