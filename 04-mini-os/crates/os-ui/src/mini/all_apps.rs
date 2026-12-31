//! All Apps Pane + Alphabet Jump Grid Overlay.

use mini_ui_kit::components::{draw_accent_button, draw_acrylic, draw_button, draw_hero, draw_list_row, HitRect};
use mini_ui_kit::{MiniIcon, MiniIconCache, Radius, Space, TypeScale, UiPainter, UiTokens};

use crate::canvas::{Backbuffer, FontEngine};
use super::anim::blit_icon;
use super::painter_adapter::BackbufferFont;
use super::state::{MiniAction, MiniAppId};
use crate::android::AndroidApp;

/// Satu baris di All Apps / Search: app bawaan atau APK Android.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Entry {
    Native(MiniAppId),
    Android(usize),
}

/// Tinggi baris; cukup longgar untuk ukuran teks "XL".
const ROW: i32 = 84;

impl Entry {
    pub fn title(self, android: &[AndroidApp]) -> &str {
        match self {
            Self::Native(a) => a.title(),
            Self::Android(i) => android.get(i).map_or("", |a| a.name.as_str()),
        }
    }

    pub fn action(self) -> MiniAction {
        match self {
            Self::Native(a) => MiniAction::OpenApp(a),
            Self::Android(i) => MiniAction::AndroidLaunch(i),
        }
    }

    fn first_letter(self, android: &[AndroidApp]) -> char {
        self.title(android).chars().next().unwrap_or('#').to_ascii_uppercase()
    }
}

/// Semua app, urut abjad.
pub fn app_entries(android: &[AndroidApp]) -> Vec<Entry> {
    let mut all: Vec<Entry> = MiniAppId::ALL_SORTED
        .iter()
        .map(|&a| Entry::Native(a))
        .chain((0..android.len()).map(Entry::Android))
        .collect();
    all.sort_by_key(|e| e.title(android).to_lowercase());
    all
}

#[allow(clippy::too_many_arguments)]
pub fn render_all_apps_pane(
    bb: &mut Backbuffer,
    fonts: &mut FontEngine,
    icons: &mut MiniIconCache,
    t: &UiTokens,
    w: i32,
    h: i32,
    scroll_y: i32,
    reach_offset: i32,
    jump_open: bool,
    android: &[AndroidApp],
    hits: &mut Vec<HitRect<MiniAction>>,
) -> i32 {
    let pad = Space::SCREEN_PAD;
    let cw = w - pad * 2;
    let base_y = 60 + reach_offset - scroll_y;
    let mut bf = BackbufferFont(fonts);

    let mut cy = draw_hero(
        bb,
        &mut bf,
        icons,
        t,
        pad,
        base_y,
        cw,
        "All apps",
        &format!("{} apps · Tap any letter to jump", MiniAppId::ALL_SORTED.len() + android.len()),
        None,
        false,
    ) + 12;

    let mut last_letter = '\0';
    for entry in app_entries(android) {
        let ch = entry.first_letter(android);
        if ch != last_letter {
            last_letter = ch;
            if cy + 48 > 40 && cy < h - 30 {
                bb.fill_round_alpha(pad, cy + 10, 48, 48, Radius::CONTROL, t.accent_soft, t.accent_soft_alpha);
                let ls = ch.to_string();
                let lw = bb.text_width(&mut bf, &ls, TypeScale::TITLE);
                bb.draw_text(&mut bf, pad + (48 - lw) / 2, cy + 18, &ls, TypeScale::TITLE, t.accent);
                hits.push(HitRect::new(pad, cy + 10, 48, 48, MiniAction::OpenJumpGrid));
            }
            cy += ROW;
        }
        if cy + ROW > 40 && cy < h - 30 {
            match entry {
                Entry::Native(app) => {
                    draw_list_row(bb, &mut bf, icons, t, pad, cy, cw, ROW, Some(app.icon()), app.title(), app.subtitle(), "");
                }
                Entry::Android(i) => match android[i].icon.as_deref() {
                    Some(px) => {
                        draw_list_row(bb, &mut bf, icons, t, pad, cy, cw, ROW, None, "", "", "");
                        blit_icon(bb, px, pad + 9, cy + 25, 34);
                        bb.draw_text(&mut bf, pad + 54, cy + 10, &android[i].name, TypeScale::BODY, t.fg);
                        bb.draw_text(&mut bf, pad + 54, cy + 50, "Android app", TypeScale::SUB, t.fg_sec);
                    }
                    None => {
                        draw_list_row(bb, &mut bf, icons, t, pad, cy, cw, ROW, Some(MiniIcon::Android), &android[i].name, "Android app", "");
                    }
                },
            }
            hits.push(HitRect::new(pad, cy, cw, ROW, entry.action()));
        }
        cy += ROW;
    }

    cy += 18;
    draw_button(bb, &mut bf, icons, t, pad, cy, cw, 54, "Back to Start", Some(MiniIcon::Back), false);
    hits.push(HitRect::new(pad, cy, cw, 54, MiniAction::ShowApps(false)));

    if jump_open {
        render_jump_overlay(bb, &mut bf, icons, t, w, h, android, hits);
    }

    (cy + scroll_y - reach_offset + 120 - h).max(0)
}

fn render_jump_overlay(
    bb: &mut Backbuffer,
    bf: &mut BackbufferFont<'_>,
    icons: &mut MiniIconCache,
    t: &UiTokens,
    w: i32,
    h: i32,
    android: &[AndroidApp],
    hits: &mut Vec<HitRect<MiniAction>>,
) {
    let mut letters: Vec<char> = app_entries(android).into_iter().map(|e| e.first_letter(android)).collect();
    letters.dedup();
    let ox = 24;
    let ow = w - 48;
    let oh = 92 + 76 * ((letters.len() as i32 + 3) / 4);
    let oy = h - oh - 68;
    // Daftar di belakang grid tidak boleh ikut tertekan.
    hits.clear();
    hits.push(HitRect::new(0, 0, w, oy, MiniAction::CloseOverlays));
    draw_acrylic(bb, t, ox, oy, ow, oh, Radius::TILE);
    let cols = 4;
    let gap = 12;
    let bw = (ow - 36 - gap * (cols - 1)) / cols;
    let bh = 64;
    for (i, &ch) in letters.iter().enumerate() {
        let c = (i as i32) % cols;
        let r = (i as i32) / cols;
        let bx = ox + 18 + c * (bw + gap);
        let by = oy + 20 + r * (bh + gap);
        let s = ch.to_string();
        draw_accent_button(bb, bf, icons, t, bx, by, bw, bh, &s, None);
        hits.push(HitRect::new(bx, by, bw, bh, MiniAction::JumpToLetter(ch)));
    }
    let close_y = oy + oh - 58;
    draw_button(bb, bf, icons, t, ox + 18, close_y, ow - 36, 44, "Close", Some(MiniIcon::Close), false);
    hits.push(HitRect::new(ox + 18, close_y, ow - 36, 44, MiniAction::CloseOverlays));
}

/// Posisi gulir yang membawa header huruf `c` ke bagian atas daftar.
pub fn letter_offset(c: char, android: &[AndroidApp]) -> i32 {
    let (mut y, mut last) = (0, '\0');
    for entry in app_entries(android) {
        let ch = entry.first_letter(android);
        if ch != last {
            last = ch;
            if last == c {
                return y;
            }
            y += ROW;
        }
        y += ROW;
    }
    y
}
