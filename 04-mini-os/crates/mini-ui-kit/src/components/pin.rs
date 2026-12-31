//! Layar PIN layar penuh: judul, titik isian, pesan salah, dan keypad angka.

use super::text_top;
use super::arrange::grid;
use super::Area;
use crate::painter::UiPainter;
use crate::tokens::{Radius, UiTokens};
use crate::typography::{MiniFont, TypeScale};

use super::feedback::DANGER;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PinKey {
    Digit(u8),
    Cancel,
    Delete,
    Next,
}

pub struct PinView<'a> {
    pub title: &'a str,
    pub message: &'a str,
    /// Pesan ditulis merah (PIN salah, harus menunggu).
    pub error: bool,
    pub filled: usize,
    /// Jumlah titik; titik terisi bertambah sampai `max`.
    pub slots: usize,
    /// `Some(aktif)` menampilkan tombol "Next" di bawah keypad.
    pub next: Option<bool>,
}

pub fn draw_pin_pad(p: &mut dyn UiPainter, font: &mut dyn MiniFont, t: &UiTokens, view: &PinView<'_>) -> Vec<(Area, PinKey)> {
    let (w, h) = (p.width(), p.height());
    p.fill_rect(0, 0, w, h, t.base_bg);
    let mut centered = |p: &mut dyn UiPainter, y: i32, s: &str, px: u16, color: u32| {
        let tw = p.text_width(font, s, px);
        p.draw_text(font, (w - tw) / 2, y, s, px, color);
    };
    centered(p, 150, view.title, TypeScale::SECTION, t.fg);
    centered(p, 214, view.message, TypeScale::TITLE, if view.error { DANGER } else { t.fg_sec });

    let slots = view.slots.max(view.filled) as i32;
    let x0 = (w - (slots * 24 + (slots - 1) * 28)) / 2;
    for i in 0..slots {
        let x = x0 + i * 52;
        if (i as usize) < view.filled {
            p.fill_round(x, 300, 24, 24, 12, t.accent);
        } else {
            p.stroke_round_alpha(x, 300, 24, 24, 12, t.fg_sec, 180);
        }
    }

    const KEYS: [&str; 12] = ["1", "2", "3", "4", "5", "6", "7", "8", "9", "Cancel", "0", "Delete"];
    let mut hits = Vec::with_capacity(KEYS.len());
    for (i, a) in grid(60, 430, w - 120, 3, 122, KEYS.len(), 10).into_iter().enumerate() {
        let key = match i {
            0..=8 => PinKey::Digit(i as u8 + 1),
            9 => PinKey::Cancel,
            10 => PinKey::Digit(0),
            _ => PinKey::Delete,
        };
        p.fill_round_alpha(a.0, a.1, a.2, a.3, Radius::CONTROL, t.ctrl_bg, t.ctrl_alpha);
        p.stroke_round_alpha(a.0, a.1, a.2, a.3, Radius::CONTROL, t.stroke, t.stroke_alpha);
        let px = if matches!(key, PinKey::Digit(_)) { TypeScale::HERO_TITLE } else { TypeScale::TITLE };
        let tw = p.text_width(font, KEYS[i], px);
        p.draw_text(font, a.0 + (a.2 - tw) / 2, text_top(a.1 + a.3 / 2, px), KEYS[i], px, t.fg);
        hits.push((a, key));
    }

    if let Some(enabled) = view.next {
        let a = (60, 990, w - 120, 96);
        if enabled {
            p.fill_round(a.0, a.1, a.2, a.3, Radius::CONTROL, t.accent);
            hits.push((a, PinKey::Next));
        } else {
            p.fill_round_alpha(a.0, a.1, a.2, a.3, Radius::CONTROL, t.ctrl_bg, t.ctrl_alpha);
        }
        let tw = p.text_width(font, "Next", TypeScale::TITLE);
        let fg = if enabled { t.on_accent } else { t.fg_sec };
        p.draw_text(font, (w - tw) / 2, text_top(a.1 + a.3 / 2, TypeScale::TITLE), "Next", TypeScale::TITLE, fg);
    }
    hits
}
