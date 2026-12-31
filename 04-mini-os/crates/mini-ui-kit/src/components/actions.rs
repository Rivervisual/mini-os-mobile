//! Tombol dengan state, tombol ikon, FAB, dan umpan balik tekan yang seragam.

use super::text_top;
use super::{elide, Area};
use crate::icons::{MiniIcon, MiniIconCache};
use crate::painter::UiPainter;
use crate::tokens::{Radius, UiTokens};
use crate::typography::{MiniFont, TypeScale};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonKind {
    Standard,
    Accent,
    /// Tanpa bingkai, teks berwarna accent.
    Text,
    Danger,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ControlState {
    #[default]
    Normal,
    Pressed,
    Disabled,
    Focused,
}

/// Lapisan tekan: gelap di tema terang, terang di tema gelap.
pub fn draw_press_overlay(p: &mut dyn UiPainter, t: &UiTokens, a: Area, radius: i32) {
    let r = radius.min(a.2.min(a.3) / 2);
    p.fill_round_alpha(a.0, a.1, a.2, a.3, r, t.fg, 28);
}

fn focus_ring(p: &mut dyn UiPainter, t: &UiTokens, a: Area, r: i32) {
    for i in 2..5 {
        p.stroke_round_alpha(a.0 - i, a.1 - i, a.2 + i * 2, a.3 + i * 2, r + i, t.accent, 255);
    }
}

#[allow(clippy::too_many_arguments)]
pub fn draw_action_button(
    p: &mut dyn UiPainter,
    font: &mut dyn MiniFont,
    icons: &mut MiniIconCache,
    t: &UiTokens,
    a: Area,
    label: &str,
    icon: Option<MiniIcon>,
    kind: ButtonKind,
    state: ControlState,
) {
    let (x, y, w, h) = a;
    let r = Radius::CONTROL;
    let off = state == ControlState::Disabled;
    let fg = match kind {
        _ if off => t.fg_ter,
        ButtonKind::Accent => t.on_accent,
        ButtonKind::Danger => 0xFFFFFF,
        ButtonKind::Text => t.accent,
        ButtonKind::Standard => t.fg,
    };
    match kind {
        ButtonKind::Accent if !off => p.fill_round(x, y, w, h, r, t.accent),
        ButtonKind::Danger if !off => p.fill_round(x, y, w, h, r, super::feedback::DANGER),
        ButtonKind::Text => {}
        _ => {
            p.fill_round_alpha(x, y, w, h, r, t.ctrl_bg, t.ctrl_alpha);
            p.stroke_round_alpha(x, y, w, h, r, t.stroke, t.stroke_alpha);
        }
    }
    let px = TypeScale::TITLE;
    let iw = if icon.is_some() { 34 } else { 0 };
    let gap = if icon.is_some() && !label.is_empty() { 10 } else { 0 };
    let shown = elide(p, font, label, px, (w - iw - gap - 16).max(0));
    let tw = if shown.is_empty() { 0 } else { p.text_width(font, &shown, px) };
    let mut cx = x + (w - iw - gap - tw) / 2;
    if let Some(ic) = icon {
        icons.draw(p, ic, cx + iw / 2, y + h / 2, 30, fg);
        cx += iw + gap;
    }
    if !shown.is_empty() {
        p.draw_text(font, cx, text_top(y + h / 2, px), &shown, px, fg);
    }
    match state {
        ControlState::Pressed => draw_press_overlay(p, t, a, r),
        ControlState::Focused => focus_ring(p, t, a, r),
        _ => {}
    }
}

/// Tombol ikon bundar; `a` sebaiknya persegi >= 80 px.
pub fn draw_icon_button(p: &mut dyn UiPainter, icons: &mut MiniIconCache, t: &UiTokens, a: Area, icon: MiniIcon, state: ControlState) {
    let fg = if state == ControlState::Disabled { t.fg_ter } else { t.fg };
    let r = a.2.min(a.3) / 2;
    if state == ControlState::Pressed {
        draw_press_overlay(p, t, a, r);
    }
    if state == ControlState::Focused {
        focus_ring(p, t, a, r);
    }
    icons.draw(p, icon, a.0 + a.2 / 2, a.1 + a.3 / 2, (a.2 * 2 / 5) as u32, fg);
}

/// Floating action button di kanan bawah area `(right, bottom)`. Mengembalikan area sentuhnya.
pub fn draw_fab(p: &mut dyn UiPainter, icons: &mut MiniIconCache, t: &UiTokens, right: i32, bottom: i32, icon: MiniIcon) -> Area {
    let a = (right - 120, bottom - 120, 112, 112);
    p.fill_round_alpha(a.0, a.1 + 6, a.2, a.3, 56, 0x000000, 70);
    p.fill_round(a.0, a.1, a.2, a.3, 56, t.accent);
    icons.draw(p, icon, a.0 + 56, a.1 + 56, 44, t.on_accent);
    a
}
