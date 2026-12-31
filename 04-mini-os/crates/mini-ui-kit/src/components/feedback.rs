//! Umpan balik: dialog, action sheet, menu, snackbar, kartu notifikasi, indikator tunggu, layar kosong.
//! Ukuran untuk layar 720x1280 (target sentuh >= 80 px). `p` = progres masuk 0..1.

use super::text_top;
use super::{wrap_text, Area};
use crate::icons::{MiniIcon, MiniIconCache};
use crate::painter::UiPainter;
use crate::tokens::{Radius, UiTokens};
use crate::typography::{MiniFont, TypeScale};

/// Warna aksi berbahaya (hapus, matikan).
pub const DANGER: u32 = 0xE5484D;

fn scrim(p: &mut dyn UiPainter, progress: f32) {
    let (w, h) = (p.width(), p.height());
    p.fill_rect_alpha(0, 0, w, h, 0x000000, (150.0 * progress.clamp(0.0, 1.0)) as u8);
}

fn surface(p: &mut dyn UiPainter, t: &UiTokens, a: Area) {
    p.fill_round(a.0, a.1, a.2, a.3, Radius::TILE + 6, t.card_solid);
    p.stroke_round_alpha(a.0, a.1, a.2, a.3, Radius::TILE + 6, t.stroke, t.stroke_alpha);
}

pub struct DialogHits {
    pub cancel: Option<Area>,
    pub confirm: Area,
}

/// Dialog konfirmasi di tengah layar. `cancel = None` menjadi alert satu tombol.
#[allow(clippy::too_many_arguments)]
pub fn draw_dialog(
    p: &mut dyn UiPainter,
    font: &mut dyn MiniFont,
    t: &UiTokens,
    title: &str,
    message: &str,
    cancel: Option<&str>,
    confirm: &str,
    danger: bool,
    progress: f32,
) -> DialogHits {
    scrim(p, progress);
    let w = p.width() - 96;
    let lines = wrap_text(p, font, message, TypeScale::BODY, w - 72);
    let h = 250 + lines.len() as i32 * 40;
    let x = 48;
    let y = (p.height() - h) / 2 + (40.0 * (1.0 - progress.clamp(0.0, 1.0))) as i32;
    surface(p, t, (x, y, w, h));
    p.draw_text(font, x + 36, y + 34, title, TypeScale::SECTION, t.fg);
    for (i, line) in lines.iter().enumerate() {
        p.draw_text(font, x + 36, y + 96 + i as i32 * 40, line, TypeScale::BODY, t.fg_sec);
    }
    let by = y + h - 116;
    let inner = w - 72;
    let bw = if cancel.is_some() { (inner - 16) / 2 } else { inner };
    let mut button = |p: &mut dyn UiPainter, bx: i32, label: &str, fill: Option<u32>| {
        match fill {
            Some(c) => p.fill_round(bx, by, bw, 84, Radius::CONTROL, c),
            None => {
                p.fill_round_alpha(bx, by, bw, 84, Radius::CONTROL, t.ctrl_bg, t.ctrl_alpha);
                p.stroke_round_alpha(bx, by, bw, 84, Radius::CONTROL, t.stroke, t.stroke_alpha);
            }
        }
        let fg = match fill {
            Some(DANGER) => 0xFFFFFF,
            Some(_) => t.on_accent,
            None => t.fg,
        };
        let tw = p.text_width(font, label, TypeScale::TITLE);
        p.draw_text(font, bx + (bw - tw) / 2, text_top(by + 42, TypeScale::TITLE), label, TypeScale::TITLE, fg);
        (bx, by, bw, 84)
    };
    let cancel_hit = cancel.map(|label| button(p, x + 36, label, None));
    let confirm_x = x + 36 + inner - bw;
    let confirm_hit = button(p, confirm_x, confirm, Some(if danger { DANGER } else { t.accent }));
    DialogHits { cancel: cancel_hit, confirm: confirm_hit }
}

/// Lembar aksi dari bawah. Mengembalikan area tiap item, lalu tombol batal di urutan terakhir.
pub fn draw_action_sheet(
    p: &mut dyn UiPainter,
    font: &mut dyn MiniFont,
    icons: &mut MiniIconCache,
    t: &UiTokens,
    title: &str,
    items: &[(MiniIcon, &str)],
    progress: f32,
) -> Vec<Area> {
    scrim(p, progress);
    let (sw, sh) = (p.width(), p.height());
    let h = 96 + items.len() as i32 * 92 + 112;
    let y = sh - (h as f32 * progress.clamp(0.0, 1.0)) as i32;
    surface(p, t, (0, y, sw, h + Radius::TILE + 6));
    p.fill_round_alpha(sw / 2 - 40, y + 14, 80, 6, 3, t.fg_ter, 200);
    p.draw_text(font, 40, y + 44, title, TypeScale::TITLE, t.fg_sec);
    let mut hits = Vec::with_capacity(items.len() + 1);
    let mut iy = y + 96;
    for &(icon, label) in items {
        icons.draw(p, icon, 60, iy + 46, 34, t.fg);
        p.draw_text(font, 108, text_top(iy + 46, TypeScale::TITLE), label, TypeScale::TITLE, t.fg);
        hits.push((0, iy, sw, 92));
        iy += 92;
    }
    p.fill_round_alpha(32, iy + 12, sw - 64, 84, Radius::CONTROL, t.ctrl_bg, t.ctrl_alpha);
    let tw = p.text_width(font, "Cancel", TypeScale::TITLE);
    p.draw_text(font, (sw - tw) / 2, text_top(iy + 54, TypeScale::TITLE), "Cancel", TypeScale::TITLE, t.fg);
    hits.push((32, iy + 12, sw - 64, 84));
    hits
}

/// Menu konteks (tekan lama). Posisi dijaga tetap di dalam layar.
pub fn draw_menu(
    p: &mut dyn UiPainter,
    font: &mut dyn MiniFont,
    icons: &mut MiniIconCache,
    t: &UiTokens,
    anchor: (i32, i32),
    items: &[(MiniIcon, &str)],
) -> Vec<Area> {
    let w = 380;
    let h = items.len() as i32 * 84 + 16;
    let x = anchor.0.clamp(16, (p.width() - w - 16).max(16));
    let y = anchor.1.clamp(16, (p.height() - h - 16).max(16));
    surface(p, t, (x, y, w, h));
    items
        .iter()
        .enumerate()
        .map(|(i, &(icon, label))| {
            let iy = y + 8 + i as i32 * 84;
            icons.draw(p, icon, x + 44, iy + 42, 30, t.fg);
            p.draw_text(font, x + 84, text_top(iy + 42, TypeScale::TITLE), label, TypeScale::TITLE, t.fg);
            (x, iy, w, 84)
        })
        .collect()
}

/// Pesan singkat di bawah layar dengan satu aksi opsional. Mengembalikan area aksinya.
pub fn draw_snackbar(
    p: &mut dyn UiPainter,
    font: &mut dyn MiniFont,
    t: &UiTokens,
    y: i32,
    message: &str,
    action: Option<&str>,
) -> Option<Area> {
    let w = p.width() - 48;
    surface(p, t, (24, y, w, 92));
    p.draw_text(font, 52, text_top(y + 46, TypeScale::BODY), message, TypeScale::BODY, t.fg);
    action.map(|label| {
        let tw = p.text_width(font, label, TypeScale::TITLE);
        let ax = 24 + w - tw - 56;
        p.draw_text(font, ax + 28, text_top(y + 46, TypeScale::TITLE), label, TypeScale::TITLE, t.accent);
        (ax, y, tw + 56, 92)
    })
}

/// Kartu notifikasi: ikon app, judul, isi (maks. 2 baris), waktu. Mengembalikan tinggi kartu.
#[allow(clippy::too_many_arguments)]
pub fn draw_notification(
    p: &mut dyn UiPainter,
    font: &mut dyn MiniFont,
    icons: &mut MiniIconCache,
    t: &UiTokens,
    x: i32,
    y: i32,
    w: i32,
    icon: MiniIcon,
    app: &str,
    title: &str,
    body: &str,
    time: &str,
) -> i32 {
    let mut lines = wrap_text(p, font, body, TypeScale::BODY, w - 48);
    if lines.len() > 2 {
        lines.truncate(2);
        lines[1].push_str("...");
    }
    let h = 128 + lines.len() as i32 * 36;
    surface(p, t, (x, y, w, h));
    icons.draw(p, icon, x + 36, y + 32, 24, t.accent);
    p.draw_text(font, x + 58, y + 22, app, TypeScale::SUB, t.fg_sec);
    let tw = p.text_width(font, time, TypeScale::SUB);
    p.draw_text(font, x + w - tw - 24, y + 22, time, TypeScale::SUB, t.fg_ter);
    p.draw_text(font, x + 24, y + 62, title, TypeScale::TITLE, t.fg);
    for (i, line) in lines.iter().enumerate() {
        p.draw_text(font, x + 24, y + 108 + i as i32 * 36, line, TypeScale::BODY, t.fg_sec);
    }
    h
}

fn dot(p: &mut dyn UiPainter, cx: i32, cy: i32, r: i32, rgb: u32, alpha: u8) {
    p.fill_round_alpha(cx - r, cy - r, r * 2, r * 2, r, rgb, alpha);
}

fn on_circle(cx: i32, cy: i32, radius: i32, turn: f32) -> (i32, i32) {
    let (s, c) = (turn * std::f32::consts::TAU).sin_cos();
    (cx + (radius as f32 * s).round() as i32, cy - (radius as f32 * c).round() as i32)
}

/// Indikator tunggu tak tentu (titik berputar). `secs` = waktu berjalan.
pub fn draw_spinner(p: &mut dyn UiPainter, t: &UiTokens, cx: i32, cy: i32, radius: i32, secs: f32) {
    for i in 0..8 {
        let (x, y) = on_circle(cx, cy, radius, secs * 0.9 - i as f32 / 14.0);
        dot(p, x, y, (radius / 6).max(3), t.accent, (255 - i * 28) as u8);
    }
}

/// Cincin progres 0..=100.
pub fn draw_progress_ring(p: &mut dyn UiPainter, t: &UiTokens, cx: i32, cy: i32, radius: i32, pct: i32) {
    let steps = (radius * 2).max(24);
    let filled = steps * pct.clamp(0, 100) / 100;
    for i in 0..steps {
        let (x, y) = on_circle(cx, cy, radius, i as f32 / steps as f32);
        let (rgb, alpha) = if i < filled { (t.accent, 255) } else { (t.divider, t.divider_alpha) };
        dot(p, x, y, (radius / 9).max(3), rgb, alpha);
    }
}

/// Layar kosong: ikon besar, judul, dan penjelasan di tengah horizontal.
#[allow(clippy::too_many_arguments)]
pub fn draw_empty_state(
    p: &mut dyn UiPainter,
    font: &mut dyn MiniFont,
    icons: &mut MiniIconCache,
    t: &UiTokens,
    y: i32,
    icon: MiniIcon,
    title: &str,
    hint: &str,
) {
    let cx = p.width() / 2;
    icons.draw(p, icon, cx, y + 48, 96, t.fg_ter);
    let tw = p.text_width(font, title, TypeScale::SECTION);
    p.draw_text(font, cx - tw / 2, y + 128, title, TypeScale::SECTION, t.fg);
    let max_w = p.width() - 160;
    let lines = wrap_text(p, font, hint, TypeScale::BODY, max_w);
    for (i, line) in lines.iter().enumerate() {
        let lw = p.text_width(font, line, TypeScale::BODY);
        p.draw_text(font, cx - lw / 2, y + 184 + i as i32 * 38, line, TypeScale::BODY, t.fg_sec);
    }
}
