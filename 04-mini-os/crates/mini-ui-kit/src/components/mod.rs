//! MINI OS Reusable Component Library (`comp lib`).

pub mod actions;
pub mod arrange;
pub mod button;
pub mod content;
pub mod controls;
pub mod extras;
pub mod feedback;
pub mod icon_sheet;
pub mod keypad;
pub mod layout;
pub mod overlays;
pub mod pin;
pub mod selection;
pub mod surface;
pub mod textfield;

use crate::painter::UiPainter;
use crate::typography::MiniFont;

/// Area gambar/sentuh `(x, y, w, h)` yang dikembalikan komponen.
pub type Area = (i32, i32, i32, i32);

/// `y` untuk `draw_text` agar tinggi huruf besar berpusat di `cy`.
/// Baseline ada di `y + 0,8 px` dan huruf besar Inter setinggi 0,73 em.
pub fn text_top(cy: i32, px: u16) -> i32 {
    cy - (i32::from(px) * 11 + 12) / 25
}

/// Potong teks dengan "..." bila melebihi `max_w`.
pub fn elide(p: &mut dyn UiPainter, font: &mut dyn MiniFont, text: &str, px: u16, max_w: i32) -> String {
    if p.text_width(font, text, px) <= max_w {
        return text.to_string();
    }
    let mut cut = text.to_string();
    while cut.pop().is_some() {
        let shown = format!("{}...", cut.trim_end());
        if p.text_width(font, &shown, px) <= max_w {
            return shown;
        }
    }
    String::new()
}

/// Pecah teks per kata agar muat dalam `max_w` piksel.
pub fn wrap_text(p: &mut dyn UiPainter, font: &mut dyn MiniFont, text: &str, px: u16, max_w: i32) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for word in text.split_whitespace() {
        match lines.last_mut() {
            Some(line) if p.text_width(font, &format!("{line} {word}"), px) <= max_w => {
                line.push(' ');
                line.push_str(word);
            }
            _ => lines.push(word.to_string()),
        }
    }
    lines
}

#[derive(Debug, Clone, Copy)]
pub struct HitRect<A: Copy> {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub action: A,
}

impl<A: Copy> HitRect<A> {
    pub fn new(x: i32, y: i32, w: i32, h: i32, action: A) -> Self {
        Self { x, y, w, h, action }
    }

    pub fn contains(&self, px: i32, py: i32) -> bool {
        px >= self.x && px < self.x + self.w && py >= self.y && py < self.y + self.h
    }
}

pub use extras::{
    draw_color_picker, draw_drawer, draw_range_highlight, draw_range_slider, draw_skeleton, draw_tooltip, hue_color, DRAWER_W,
};
pub use content::{
    draw_chart, draw_collapse_header, draw_media_controls, draw_pull_indicator, draw_swipe_actions, MediaHits, Viewport,
    SWIPE_ACTION_PX, ZOOM_IN,
};
pub use textfield::{
    draw_dropdown, draw_edit_bar, draw_field, draw_suggestions, draw_text_area, nearest_stop, Caret, EditOp, FieldHits, FieldView, Stops,
};
pub use pin::{draw_pin_pad, PinKey, PinView};
pub use actions::{draw_action_button, draw_fab, draw_icon_button, draw_press_overlay, ButtonKind, ControlState};
pub use button::{draw_accent_button, draw_button, draw_swatch};
pub use controls::{draw_badge, draw_checkbox_row, draw_input, draw_progress, draw_slider, draw_slider_large, draw_switch};
pub use feedback::{
    draw_action_sheet, draw_dialog, draw_empty_state, draw_menu, draw_notification, draw_progress_ring,
    draw_snackbar, draw_spinner, DialogHits, DANGER,
};
pub use icon_sheet::draw_icon_sheet;
pub use keypad::{draw_keypad_3col, draw_keypad_4col};
pub use layout::{draw_hero, draw_list_row, draw_pivot_row};
pub use overlays::{draw_edge_back_pill, draw_gesture_hud, draw_qs_tile, draw_reach_banner, draw_toast, draw_vol_flyout};
pub use surface::{draw_acrylic, draw_card, draw_divider, draw_mica_box};
pub use selection::{
    draw_avatar, draw_bottom_nav, draw_chips, draw_month_grid, draw_page_dots, draw_radio_group, draw_scrollbar,
    draw_search_field, draw_section_header, draw_segmented, draw_stepper, draw_top_bar, draw_wheel,
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tokens::{UiConfig, UiTokens};

    /// Painter tanpa piksel; tiap karakter selebar setengah ukuran font.
    struct Blank;
    impl MiniFont for Blank {
        fn measure_text(&mut self, text: &str, px: u16) -> f32 {
            (text.chars().count() * px as usize / 2) as f32
        }
    }
    impl UiPainter for Blank {
        fn width(&self) -> i32 { 720 }
        fn height(&self) -> i32 { 1280 }
        fn fill_rect(&mut self, _: i32, _: i32, _: i32, _: i32, _: u32) {}
        fn fill_rect_alpha(&mut self, _: i32, _: i32, _: i32, _: i32, _: u32, _: u8) {}
        fn fill_round(&mut self, _: i32, _: i32, _: i32, _: i32, _: i32, _: u32) {}
        fn fill_round_alpha(&mut self, _: i32, _: i32, _: i32, _: i32, _: i32, _: u32, _: u8) {}
        fn stroke_round_alpha(&mut self, _: i32, _: i32, _: i32, _: i32, _: i32, _: u32, _: u8) {}
        fn draw_alpha_mask(&mut self, _: i32, _: i32, _: i32, _: i32, _: &[u8], _: u32, _: u8) {}
        fn draw_text(&mut self, _: &mut dyn MiniFont, _: i32, _: i32, _: &str, _: u16, _: u32) {}
        fn text_width(&mut self, font: &mut dyn MiniFont, text: &str, px: u16) -> i32 {
            font.measure_text(text, px) as i32
        }
    }

    fn inside_screen(a: Area) -> bool {
        a.0 >= 0 && a.1 >= 0 && a.0 + a.2 <= 720 && a.1 + a.3 <= 1280
    }

    #[test]
    fn elides_and_arranges() {
        assert_eq!(elide(&mut Blank, &mut Blank, "pendek", 10, 100), "pendek");
        assert_eq!(elide(&mut Blank, &mut Blank, "panjang sekali", 10, 50), "panjang...");
        assert_eq!(elide(&mut Blank, &mut Blank, "abc", 10, 1), "");
        let cells = arrange::row((0, 0, 100, 10), 3, 5);
        assert_eq!(cells.last().map(|c| c.0 + c.2), Some(100));
        assert_eq!(arrange::grid(0, 0, 100, 2, 10, 3, 4)[2], (0, 14, 48, 10));
    }

    #[test]
    fn wraps_by_word() {
        assert_eq!(wrap_text(&mut Blank, &mut Blank, "satu dua tiga", 10, 45), ["satu dua", "tiga"]);
        assert!(wrap_text(&mut Blank, &mut Blank, "  ", 10, 45).is_empty());
    }

    #[test]
    fn dialog_buttons_do_not_overlap() {
        let t = UiTokens::from_config(UiConfig::default());
        let d = draw_dialog(&mut Blank, &mut Blank, &t, "Judul", "Pesan", Some("Batal"), "Oke", false, 1.0);
        let (cancel, ok) = (d.cancel.unwrap(), d.confirm);
        assert!(cancel.0 + cancel.2 <= ok.0 && inside_screen(cancel) && inside_screen(ok));
    }

    #[test]
    fn chips_wrap_and_month_stays_in_bounds() {
        let t = UiTokens::from_config(UiConfig::default());
        let (chips, h) = draw_chips(&mut Blank, &mut Blank, &t, 0, 0, 300, &["satu", "dua", "tiga", "empat"], 0);
        assert!(chips.iter().all(|a| a.0 + a.2 <= 300) && h > 80);
        // Bulan 31 hari yang mulai hari Minggu memakai 6 baris.
        let days = draw_month_grid(&mut Blank, &mut Blank, &t, 24, 400, 672, 6, 31, 0, 0);
        assert_eq!(days.len(), 31);
        assert!(days.iter().all(|&a| inside_screen(a)));
    }
}
