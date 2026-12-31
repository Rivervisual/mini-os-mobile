//! System Chrome untuk MINI OS: Wallpaper, Status Bar, Volume Flyout, Toast,
//! Reach Banner, Thumb Map Overlay, Gesture HUD, Bottom Pill Bar, Edge-Swipe Back Pills.

use mini_ui_kit::components::{
    draw_edge_back_pill, draw_gesture_hud, draw_reach_banner, draw_toast, draw_vol_flyout, HitRect,
};
use mini_ui_kit::{MiniIcon, MiniIconCache, Radius, ThemeMode, TypeScale, UiPainter, UiTokens, WallpaperStyle};

use crate::canvas::{Backbuffer, FontEngine};
use super::gestures::{EdgeSide, GestureController};
use super::painter_adapter::BackbufferFont;
use super::state::MiniAction;

pub fn render_wallpaper(bb: &mut Backbuffer, cfg: WallpaperStyle, theme: ThemeMode, accent: u32) {
    match (cfg, theme) {
        (WallpaperStyle::Bloom, ThemeMode::Dark) => {
            bb.clear_aurora_background(0x111520, 0x0B0E18, accent, 0.0);
        }
        (WallpaperStyle::Bloom, ThemeMode::Light) => {
            bb.clear_aurora_background(0xEAF2FB, 0xDCE8F7, accent, 0.0);
        }
        (WallpaperStyle::Sunrise, ThemeMode::Dark) => {
            bb.clear_aurora_background(0x18121E, 0x110C16, 0xFB923C, 180.0);
        }
        (WallpaperStyle::Sunrise, ThemeMode::Light) => {
            bb.clear_aurora_background(0xFBF3EE, 0xF3E6DD, 0xFB923C, 180.0);
        }
        (WallpaperStyle::Slate, ThemeMode::Dark) => {
            bb.clear_vertical_gradient(0x17191F, 0x0E1014);
        }
        (WallpaperStyle::Slate, ThemeMode::Light) => {
            bb.clear_vertical_gradient(0xEEF1F5, 0xE1E5EC);
        }
    }
}

pub struct StatusInfo<'a> {
    pub time: &'a str,
    pub wifi: bool,
    pub bluetooth: bool,
    pub airplane: bool,
    /// (persen, sedang diisi); `None` bila perangkat tidak melaporkan baterai.
    pub battery: Option<(u8, bool)>,
    /// Badge kecil di tengah status bar saat FSR/upscaler aktif (mis. `"3T 58 FPS"`).
    pub fsr_badge: Option<String>,
}

pub fn render_status_bar(
    bb: &mut Backbuffer,
    fonts: &mut FontEngine,
    icons: &mut MiniIconCache,
    t: &UiTokens,
    w: i32,
    info: &StatusInfo<'_>,
    hits: &mut Vec<HitRect<MiniAction>>,
    alas: u8,
) {
    bb.fill_rect_alpha(0, 0, w, 48, t.base_bg, alas);
    let mut bf = BackbufferFont(fonts);
    bb.draw_text(&mut bf, 26, 14, info.time, TypeScale::SUB, t.fg);
    if let Some(badge) = info.fsr_badge.as_deref() {
        let bw = bb.text_width(&mut bf, badge, TypeScale::MICRO);
        let bx = (w - bw) / 2;
        bb.fill_rect_alpha(bx - 10, 10, bw + 20, 28, t.accent, 215);
        bb.draw_text(&mut bf, bx, 15, badge, TypeScale::MICRO, t.on_accent);
    }
    let mut rx = w - 34;
    icons.draw(bb, MiniIcon::Battery, rx, 24, 22, t.fg);
    if let Some((pct, charging)) = info.battery {
        let label = format!("{}{pct}%", if charging { "+" } else { "" });
        let lw = bb.text_width(&mut bf, &label, TypeScale::SUB);
        rx -= lw + 18;
        bb.draw_text(&mut bf, rx, 15, &label, TypeScale::SUB, t.fg);
    }
    rx -= 30;
    if info.airplane {
        icons.draw(bb, MiniIcon::Send, rx, 24, 20, t.fg);
    } else {
        if info.wifi {
            icons.draw(bb, MiniIcon::Wifi, rx, 24, 20, t.fg);
            rx -= 30;
        }
        if info.bluetooth {
            icons.draw(bb, MiniIcon::Bluetooth, rx, 24, 20, t.fg);
        }
    }
    hits.push(HitRect::new(0, 0, w, 48, MiniAction::ToggleQs));
}

#[allow(clippy::too_many_arguments)]
pub fn render_reach_banner(
    bb: &mut Backbuffer,
    fonts: &mut FontEngine,
    t: &UiTokens,
    w: i32,
    hits: &mut Vec<HitRect<MiniAction>>,
) {
    let mut bf = BackbufferFont(fonts);
    draw_reach_banner(bb, &mut bf, t, w, 240);
    hits.push(HitRect::new(0, 54, w, 190, MiniAction::ToggleReach));
}

pub fn render_thumb_map(bb: &mut Backbuffer, fonts: &mut FontEngine, w: i32, h: i32) {
    let y1 = (h * 30) / 100;
    let y2 = (h * 58) / 100;
    bb.fill_rect_alpha(0, 0, w, y1, 0xEF4444, 34);
    bb.fill_rect_alpha(0, y1, w, y2 - y1, 0xF59E0B, 28);
    bb.fill_rect_alpha(0, y2, w, h - y2, 0x10B981, 34);
    bb.fill_rect_alpha(0, y1, w, 2, 0xEF4444, 170);
    bb.fill_rect_alpha(0, y2, w, 2, 0x10B981, 185);
    let mut bf = BackbufferFont(fonts);
    bb.draw_text(&mut bf, 22, 68, "VIEWING ZONE · PASSIVE HEADERS ONLY", TypeScale::MICRO, 0xFCA5A5);
    bb.draw_text(&mut bf, 22, y1 + 16, "STRETCH ZONE · GLANCE & SCROLL", TypeScale::MICRO, 0xFDE68A);
    bb.draw_text(&mut bf, 22, y2 + 16, "NATURAL THUMB ZONE · CONTROLS, TABS & INPUTS", TypeScale::MICRO, 0x6EE7B7);
}

#[allow(clippy::too_many_arguments)]
pub fn render_toast(
    bb: &mut Backbuffer,
    fonts: &mut FontEngine,
    icons: &mut MiniIconCache,
    t: &UiTokens,
    w: i32,
    icon: MiniIcon,
    title: &str,
    body: &str,
    hits: &mut Vec<HitRect<MiniAction>>,
) {
    let tw = w - 40;
    let tx = 20;
    let ty = 64;
    let th = 78;
    let mut bf = BackbufferFont(fonts);
    draw_toast(bb, &mut bf, icons, t, tx, ty, tw, th, icon, title, body);
    hits.push(HitRect::new(tx, ty, tw, th, MiniAction::HideToast));
}

pub fn render_vol_flyout(
    bb: &mut Backbuffer,
    fonts: &mut FontEngine,
    icons: &mut MiniIconCache,
    t: &UiTokens,
    w: i32,
    h: i32,
    vol: i32,
) {
    let mut bf = BackbufferFont(fonts);
    draw_vol_flyout(bb, &mut bf, icons, t, 24, h - 126, w - 48, vol);
}

pub fn render_gesture_overlays(
    bb: &mut Backbuffer,
    fonts: &mut FontEngine,
    icons: &mut MiniIconCache,
    t: &UiTokens,
    w: i32,
    h: i32,
    g: &GestureController,
) {
    // Elastic Edge-Swipe Back Pill
    if let Some(side) = g.edge_side {
        if g.edge_pull > 8 {
            let off = ((g.edge_pull as f32) * 0.72) as i32;
            let px = match side {
                EdgeSide::Left => -44 + off,
                EdgeSide::Right => w - 4 - off,
            };
            draw_edge_back_pill(bb, icons, t, px, g.edge_y, g.edge_ready);
        }
    }

    // Floating Gesture Feedback HUD
    if let Some((ic, lbl)) = g.hud {
        let mut bf = BackbufferFont(fonts);
        draw_gesture_hud(bb, &mut bf, icons, t, w / 2, h - 118, ic, lbl);
    }

    // Minimal Single-Line Gesture Pill Navigation Bar
    let bar_w = if g.pill_dragging { 236 } else { 206 };
    let bar_h = 8;
    let bx = (w - bar_w) / 2 + g.pill_tx;
    let by = h - 26 + g.pill_ty;
    let col = if g.pill_dragging { t.accent } else { t.fg };
    let alpha = if g.pill_dragging { 255 } else { 170 };
    bb.fill_round_alpha(bx, by, bar_w, bar_h, Radius::PILL, col, alpha);
}
