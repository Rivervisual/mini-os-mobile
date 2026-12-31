//! Input teks di shell: keyboard ke kolom aktif, kursor lewat sentuhan, salin/tempel, saran kata.
//! Clipboard hanya di dalam shell; belum tersambung ke app Android.

use std::time::Duration;

use mini_ui_kit::components::{draw_edit_bar, nearest_stop, Caret, EditOp, HitRect};

use crate::canvas::Backbuffer;

use super::keyboard::Key;
use super::painter_adapter::BackbufferFont;
use super::state::{Field, MiniAction};
use super::{MiniOs, Owner};

const LONG_PRESS: Duration = Duration::from_millis(520);
/// Gerak sekecil ini masih dianggap ketukan.
const SLOP: i32 = 14;
pub(super) const NOTE_MAX: usize = crate::apps::notes::MAKS;

/// Satu kolom teks milik layar yang sedang tampil (nama alarm, pencarian kontak, pesan).
/// Layarnya membaca isinya lewat `teks_ketik` selama diketik.
pub(super) struct Ketik {
    pub isi: String,
    maks: usize,
    enter: fn(&mut MiniOs),
}

impl Default for Ketik {
    fn default() -> Self {
        Ketik { isi: String::new(), maks: 0, enter: |_| {} }
    }
}

impl MiniOs {
    pub(super) fn mulai_ketik(&mut self, isi: String, maks: usize, enter: fn(&mut MiniOs)) {
        self.ketik = Ketik { isi, maks, enter };
        self.kb_field = None;
        self.open_keyboard(Field::Ketik);
    }

    /// Teks di kiri dan kanan kursor; `None` bila kolom itu tidak sedang diketik.
    pub(super) fn teks_ketik(&self) -> Option<(String, String)> {
        (self.kb_field == Some(Field::Ketik)).then(|| self.belah(&self.ketik.isi))
    }

    /// Belah teks di posisi kursor.
    pub(super) fn belah(&self, teks: &str) -> (String, String) {
        let n = self.caret.pos;
        (teks.chars().take(n).collect(), teks.chars().skip(n).collect())
    }

    pub(super) fn field_text(&self, field: Field) -> &str {
        match field {
            Field::Isian => self.formulir.as_ref().and_then(|f| f.kolom.get(f.fokus)).map_or("", |k| &k.isi),
            Field::Ketik => &self.ketik.isi,
            Field::Search => &self.cmd_query,
            Field::Terminal => &self.term.input,
            Field::Note => &self.note,
            Field::NewTask => &self.new_task,
            Field::AndroidIme => &self.android_ime_buf,
        }
    }

    pub(super) fn press_key(&mut self, key: Key) {
        let Some(field) = self.kb_field else { return };
        self.edit_bar = false;
        if field == Field::AndroidIme {
            match key {
                Key::Char(c) => {
                    self.android_ime_keys.push(super::AndroidImeEvent::Char(c));
                    if self.kb.shift == 1 {
                        self.kb.shift = 0;
                    }
                }
                Key::Space => self.android_ime_keys.push(super::AndroidImeEvent::Char(' ')),
                Key::Backspace => self.android_ime_keys.push(super::AndroidImeEvent::Backspace),
                Key::Enter => self.android_ime_keys.push(super::AndroidImeEvent::Enter),
                Key::Shift => self.kb.shift = (self.kb.shift + 1) % 3,
                Key::Symbols => {
                    self.kb.page = if self.kb.page == super::keyboard::Page::Letters {
                        super::keyboard::Page::Numbers
                    } else {
                        super::keyboard::Page::Letters
                    };
                }
                Key::More => {
                    self.kb.page = if self.kb.page == super::keyboard::Page::Numbers {
                        super::keyboard::Page::Symbols
                    } else {
                        super::keyboard::Page::Numbers
                    };
                }
                Key::Saran(_) | Key::Ingat | Key::Tutup => {}
            }
            self.dirty = true;
            return;
        }
        let mut kb = self.kb;
        let enter = self.kolom_ketik(field).is_some_and(|(isi, caret, maks)| kb.press(key, isi, caret, maks));
        self.kb = kb;
        if enter {
            match field {
                Field::Isian => {
                    // Enter pindah ke kolom berikutnya, lalu selesai
                    let lanjut = self.formulir.as_ref().map(|f| f.fokus + 1).filter(|&i| self.formulir.as_ref().is_some_and(|f| i < f.kolom.len()));
                    match lanjut {
                        Some(i) => self.fokus_formulir(i),
                        None => self.close_keyboard(),
                    }
                }
                Field::Ketik => (self.ketik.enter)(self),
                Field::Terminal => {
                    self.close_keyboard();
                    self.term.submit();
                }
                Field::Search => {
                    let pertama = self.baris_app().first().map(|b| b.aksi);
                    if let Some(aksi) = pertama {
                        self.dispatch(aksi);
                    }
                }
                Field::Note => self.caret.insert(&mut self.note, "\n", NOTE_MAX),
                Field::NewTask => self.add_task(),
                Field::AndroidIme => {}
            }
        }
    }

    /// Sentuhan di kolom yang sedang difokuskan memindah kursor.
    pub(super) fn text_down(&mut self, x: i32, y: i32) -> bool {
        let Some((field, a)) = self.text_area else { return false };
        let inside = x >= a.0 && x < a.0 + a.2 && y >= a.1 && y < a.1 + a.3;
        // Bar salin/tempel digambar di luar kolom dan punya tombolnya sendiri.
        if !inside || self.kb_field != Some(field) {
            return false;
        }
        self.owner = Owner::Text { x, y, long: false };
        true
    }

    pub(super) fn text_drag(&mut self, sx: i32, sy: i32, long: bool, x: i32, y: i32) {
        if long || (x - sx).abs().max((y - sy).abs()) <= SLOP {
            return;
        }
        if self.caret.selection().is_none() {
            if let Some(start) = nearest_stop(&self.text_stops, sx, sy) {
                self.caret.move_to(start);
            }
        }
        if let Some(end) = nearest_stop(&self.text_stops, x, y) {
            self.caret.extend_to(end);
        }
    }

    pub(super) fn text_release(&mut self, sx: i32, sy: i32, long: bool, x: i32, y: i32) {
        if long {
            return;
        }
        if (x - sx).abs().max((y - sy).abs()) > SLOP {
            self.edit_bar = self.caret.selection().is_some();
            return;
        }
        let Some(idx) = nearest_stop(&self.text_stops, x, y) else { return };
        // Ketuk lagi di posisi kursor memunculkan bar (mis. untuk menempel di kolom kosong).
        self.edit_bar = idx == self.caret.pos && self.caret.selection().is_none() && !self.edit_bar;
        self.caret.move_to(idx);
    }

    pub(super) fn text_long_press(&mut self) -> bool {
        let Owner::Text { x, y, long: false } = self.owner else { return false };
        if self.pressed_at.elapsed() < LONG_PRESS || self.caret.selection().is_some() {
            return false;
        }
        let (Some(field), Some(idx)) = (self.kb_field, nearest_stop(&self.text_stops, x, y)) else { return false };
        let text = self.field_text(field).to_string();
        self.caret.select_word(&text, idx);
        self.edit_bar = true;
        self.owner = Owner::Text { x, y, long: true };
        true
    }

    /// Isi kolom, kursornya, dan panjang terbanyaknya.
    fn kolom_ketik(&mut self, field: Field) -> Option<(&mut String, &mut Caret, usize)> {
        let (isi, maks) = match field {
            Field::Isian => self.formulir.as_mut()?.aktif()?,
            Field::Ketik => (&mut self.ketik.isi, self.ketik.maks),
            Field::Search => (&mut self.cmd_query, 32),
            Field::Terminal => (&mut self.term.input, 96),
            Field::Note => (&mut self.note, NOTE_MAX),
            Field::NewTask => (&mut self.new_task, 60),
            Field::AndroidIme => (&mut self.android_ime_buf, 256),
        };
        Some((isi, &mut self.caret, maks))
    }

    pub(super) fn sisipkan(&mut self, teks: &str) {
        let Some(field) = self.kb_field else { return };
        if let Some((isi, caret, maks)) = self.kolom_ketik(field) {
            caret.insert(isi, teks, maks);
        }
    }

    pub(super) fn edit(&mut self, op: EditOp) {
        let Some(field) = self.kb_field else { return };
        let mut papan_klip = std::mem::take(&mut self.clipboard);
        let mut bar = false;
        if let Some((isi, caret, maks)) = self.kolom_ketik(field) {
            match op {
                EditOp::SelectAll => {
                    caret.select_all(isi);
                    bar = true;
                }
                EditOp::Copy => papan_klip = caret.copy(isi).unwrap_or(papan_klip),
                EditOp::Cut => papan_klip = caret.cut(isi).unwrap_or(papan_klip),
                EditOp::Paste if field == Field::Note => caret.insert(isi, &papan_klip, maks),
                EditOp::Paste => caret.insert(isi, &papan_klip.replace('\n', " "), maks),
            }
        }
        self.clipboard = papan_klip;
        self.edit_bar = bar;
    }

    /// Bar salin/tempel di dekat kolom.
    pub(super) fn render_text_tools(&mut self, bb: &mut Backbuffer) {
        let t = self.tokens();
        let Some((_, a)) = self.text_area.filter(|_| self.edit_bar) else { return };
        let bawah = if self.kb_field.is_some() { super::keyboard::top(self.height) } else { self.height };
        let y = if a.1 >= 150 {
            a.1 - 92
        } else if a.1 + a.3 + 96 <= bawah {
            a.1 + a.3 + 12
        } else {
            // kolom setinggi layar: di atas baris kursor, atau di bawahnya bila tidak muat
            let baris = self.text_stops.iter().find(|h| h.0 == self.caret.pos).map_or(a.1, |h| h.2);
            if baris - 130 >= 0 { baris - 130 } else { baris + 46 }
        };
        let selected = self.caret.selection().is_some();
        let paste = !self.clipboard.is_empty();
        for (a, op) in draw_edit_bar(bb, &mut BackbufferFont(&mut self.fonts), &t, y, selected, paste) {
            self.atas.push(HitRect::new(a.0, a.1, a.2, a.3, MiniAction::Edit(op)));
        }
    }
}
