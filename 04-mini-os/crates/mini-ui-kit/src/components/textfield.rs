//! Input teks: kursor dan seleksi, kotak satu baris (termasuk sandi), area multi-baris,
//! bar salin/tempel, saran kata, dan dropdown.

use super::text_top;
use super::{elide, Area};
use crate::painter::UiPainter;
use crate::tokens::{Radius, UiTokens};
use crate::typography::{MiniFont, TypeScale};

use super::feedback::DANGER;

/// Posisi kursor dan jangkar seleksi, dalam hitungan karakter.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Caret {
    pub pos: usize,
    anchor: Option<usize>,
}

fn byte_at(text: &str, idx: usize) -> usize {
    text.char_indices().nth(idx).map_or(text.len(), |(b, _)| b)
}

impl Caret {
    pub fn at_end(text: &str) -> Self {
        Self { pos: text.chars().count(), anchor: None }
    }

    /// Jaga tetap sah bila teks diubah dari luar (mis. dikosongkan sesudah dikirim).
    pub fn clamp(&mut self, text: &str) {
        let len = text.chars().count();
        self.pos = self.pos.min(len);
        self.anchor = self.anchor.map(|a| a.min(len));
    }

    pub fn selection(&self) -> Option<(usize, usize)> {
        let a = self.anchor?;
        (a != self.pos).then(|| (a.min(self.pos), a.max(self.pos)))
    }

    pub fn move_to(&mut self, idx: usize) {
        self.pos = idx;
        self.anchor = None;
    }

    /// Geser ujung seleksi, jangkarnya tetap.
    pub fn extend_to(&mut self, idx: usize) {
        self.anchor.get_or_insert(self.pos);
        self.pos = idx;
    }

    pub fn select_all(&mut self, text: &str) {
        self.anchor = Some(0);
        self.pos = text.chars().count();
    }

    pub fn select_word(&mut self, text: &str, idx: usize) {
        let chars: Vec<char> = text.chars().collect();
        let word = |i: usize| chars.get(i).is_some_and(|c| c.is_alphanumeric());
        let (mut start, mut end) = (idx.min(chars.len()), idx.min(chars.len()));
        while start > 0 && word(start - 1) {
            start -= 1;
        }
        while word(end) {
            end += 1;
        }
        self.anchor = Some(start);
        self.pos = end;
    }

    fn delete_selection(&mut self, text: &mut String) -> bool {
        let Some((a, b)) = self.selection() else {
            self.anchor = None;
            return false;
        };
        text.replace_range(byte_at(text, a)..byte_at(text, b), "");
        self.move_to(a);
        true
    }

    /// Sisipkan di kursor (menimpa seleksi), dipotong agar tidak melebihi `max` karakter.
    pub fn insert(&mut self, text: &mut String, s: &str, max: usize) {
        self.clamp(text);
        self.delete_selection(text);
        let room = max.saturating_sub(text.chars().count());
        let part: String = s.chars().take(room).collect();
        text.insert_str(byte_at(text, self.pos), &part);
        self.pos += part.chars().count();
    }

    pub fn backspace(&mut self, text: &mut String) {
        self.clamp(text);
        if !self.delete_selection(text) && self.pos > 0 {
            self.pos -= 1;
            text.remove(byte_at(text, self.pos));
        }
    }

    pub fn copy(&self, text: &str) -> Option<String> {
        self.selection().map(|(a, b)| text[byte_at(text, a)..byte_at(text, b)].to_string())
    }

    pub fn cut(&mut self, text: &mut String) -> Option<String> {
        let out = self.copy(text)?;
        self.delete_selection(text);
        Some(out)
    }

    /// Kata yang sedang diketik tepat di kiri kursor.
    pub fn word_before(&self, text: &str) -> String {
        let head: Vec<char> = text.chars().take(self.pos).collect();
        let start = head.iter().rposition(|c| !c.is_alphabetic()).map_or(0, |i| i + 1);
        head[start..].iter().collect()
    }
}

/// Titik sentuh: (indeks karakter, x, y tengah baris).
pub type Stops = Vec<(usize, i32, i32)>;

/// Indeks karakter terdekat dari titik sentuh: baris dulu, baru kolom.
pub fn nearest_stop(stops: &Stops, x: i32, y: i32) -> Option<usize> {
    stops.iter().min_by_key(|s| ((s.2 - y).abs() / 8, (s.1 - x).abs())).map(|s| s.0)
}

pub struct FieldView<'a> {
    pub text: &'a str,
    pub placeholder: &'a str,
    /// `Some` = sedang difokuskan.
    pub caret: Option<Caret>,
    pub password: bool,
    /// Tombol di ujung kanan, mis. "Show".
    pub toggle: Option<&'a str>,
    /// Pesan salah di bawah kotak.
    pub error: Option<&'a str>,
    /// Ruang kiri untuk ikon atau awalan yang digambar pemanggil.
    pub lead: i32,
    pub px: u16,
}

#[derive(Default)]
pub struct FieldHits {
    /// Area teks yang bisa disentuh untuk memindah kursor.
    pub text: Area,
    pub toggle: Option<Area>,
    pub stops: Stops,
}

fn frame(p: &mut dyn UiPainter, t: &UiTokens, a: Area, focused: bool, error: bool) {
    p.fill_round(a.0, a.1, a.2, a.3, Radius::TILE, t.card_solid);
    p.stroke_round_alpha(a.0, a.1, a.2, a.3, Radius::TILE, t.stroke, t.stroke_alpha);
    let line = if error { DANGER } else if focused { t.accent } else { t.fg_ter };
    p.fill_rect(a.0 + 14, a.1 + a.3 - 4, a.2 - 28, if focused || error { 4 } else { 2 }, line);
}

pub fn draw_field(p: &mut dyn UiPainter, font: &mut dyn MiniFont, t: &UiTokens, a: Area, v: &FieldView<'_>) -> FieldHits {
    let (x, y, w, h) = a;
    frame(p, t, a, v.caret.is_some(), v.error.is_some());
    let mut hits = FieldHits::default();
    let pad = 24 + v.lead;
    let toggle_w = if v.toggle.is_some() { 108 } else { 0 };
    let inner = w - pad - 24 - toggle_w;
    let shown: Vec<char> = if v.password { vec!['•'; v.text.chars().count()] } else { v.text.chars().collect() };
    let width = |p: &mut dyn UiPainter, font: &mut dyn MiniFont, a: usize, b: usize| {
        p.text_width(font, &shown[a..b].iter().collect::<String>(), v.px)
    };
    // Gulir mendatar secukupnya supaya kursor terlihat.
    let pos = v.caret.map_or(0, |c| c.pos.min(shown.len()));
    let mut first = 0;
    while first < pos && width(p, font, first, pos) > inner {
        first += 1;
    }
    let mut last = shown.len();
    while last > pos && width(p, font, first, last) > inner {
        last -= 1;
    }
    let (tx, ty) = (x + pad, text_top(y + h / 2, v.px));
    for i in first..=last {
        let sx = tx + width(p, font, first, i);
        hits.stops.push((i, sx, y + h / 2));
    }
    if let Some((s, e)) = v.caret.and_then(|c| c.selection()) {
        let (s, e) = (s.clamp(first, last), e.clamp(first, last));
        let (sx, ex) = (tx + width(p, font, first, s), tx + width(p, font, first, e));
        p.fill_rect_alpha(sx, y + 18, ex - sx, h - 36, t.accent, 110);
    }
    if shown.is_empty() {
        p.draw_text(font, tx, ty, v.placeholder, v.px, t.fg_ter);
    } else {
        let part: String = shown[first..last].iter().collect();
        p.draw_text(font, tx, ty, &part, v.px, t.fg);
    }
    if v.caret.is_some() {
        let cx = tx + width(p, font, first, pos);
        p.fill_rect(cx, y + 20, 3, h - 40, t.accent);
    }
    if let Some(label) = v.toggle {
        let tw = p.text_width(font, label, TypeScale::BODY);
        p.draw_text(font, x + w - 24 - tw, text_top(y + h / 2, TypeScale::BODY), label, TypeScale::BODY, t.accent);
        hits.toggle = Some((x + w - toggle_w - 12, y, toggle_w + 12, h));
    }
    if let Some(msg) = v.error {
        let msg = elide(p, font, msg, TypeScale::BODY, w - 20);
        p.draw_text(font, x + 10, y + h + 10, &msg, TypeScale::BODY, DANGER);
    }
    hits.text = (x, y, w - toggle_w, h);
    hits
}

/// Baris hasil bungkus: rentang karakter `[awal, akhir)`; ganti baris tidak ikut.
fn wrap_ranges(p: &mut dyn UiPainter, font: &mut dyn MiniFont, chars: &[char], px: u16, max_w: i32) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut start = 0;
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '\n' {
            out.push((start, i));
            start = i + 1;
        } else if p.text_width(font, &chars[start..=i].iter().collect::<String>(), px) > max_w && i > start {
            // Potong di spasi terakhir bila ada.
            let cut = chars[start..i].iter().rposition(|&c| c == ' ').map_or(i, |s| start + s + 1);
            out.push((start, cut));
            start = cut;
        }
        i += 1;
    }
    out.push((start, chars.len()));
    out
}

pub fn draw_text_area(
    p: &mut dyn UiPainter,
    font: &mut dyn MiniFont,
    t: &UiTokens,
    a: Area,
    text: &str,
    placeholder: &str,
    caret: Option<Caret>,
    px: u16,
) -> FieldHits {
    let (x, y, w, h) = a;
    frame(p, t, a, caret.is_some(), false);
    let chars: Vec<char> = text.chars().collect();
    let lines = wrap_ranges(p, font, &chars, px, w - 48);
    let line_h = px as i32 + 14;
    let visible = ((h - 40) / line_h).max(1) as usize;
    let caret_line = caret.map_or(0, |c| lines.iter().rposition(|l| c.pos >= l.0).unwrap_or(0));
    let first = (caret_line + 1).saturating_sub(visible);
    let mut hits = FieldHits { text: a, ..Default::default() };
    if chars.is_empty() {
        p.draw_text(font, x + 24, y + 22, placeholder, px, t.fg_ter);
    }
    for (row, &(s, e)) in lines.iter().enumerate().skip(first).take(visible) {
        let ly = y + 20 + (row - first) as i32 * line_h;
        let at = |p: &mut dyn UiPainter, font: &mut dyn MiniFont, i: usize| {
            x + 24 + p.text_width(font, &chars[s..i].iter().collect::<String>(), px)
        };
        // Spasi tempat baris dipotong milik baris ini, tetapi kursor di ujungnya pindah ke bawah.
        let last_stop = if row + 1 < lines.len() && chars.get(e) != Some(&'\n') { e.saturating_sub(1).max(s) } else { e };
        for i in s..=last_stop {
            let sx = at(p, font, i);
            hits.stops.push((i, sx, ly + line_h / 2));
        }
        if let Some((from, to)) = caret.and_then(|c| c.selection()) {
            if from < e && to > s {
                let (l, r) = (at(p, font, from.max(s)), at(p, font, to.min(e)));
                p.fill_rect_alpha(l, ly - 4, r - l, line_h, t.accent, 110);
            }
        }
        p.draw_text(font, x + 24, ly, &chars[s..e].iter().collect::<String>(), px, t.fg);
        if let Some(c) = caret.filter(|c| row == caret_line && c.pos >= s && c.pos <= e) {
            let cx = at(p, font, c.pos);
            p.fill_rect(cx, ly - 2, 3, px as i32 + 6, t.accent);
        }
    }
    hits
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditOp {
    SelectAll,
    Copy,
    Cut,
    Paste,
}

/// Bar salin/tempel. Hanya operasi yang bisa dilakukan yang digambar.
pub fn draw_edit_bar(
    p: &mut dyn UiPainter,
    font: &mut dyn MiniFont,
    t: &UiTokens,
    y: i32,
    has_selection: bool,
    can_paste: bool,
) -> Vec<(Area, EditOp)> {
    let mut ops = vec![("Select all", EditOp::SelectAll)];
    if has_selection {
        ops.extend([("Copy", EditOp::Copy), ("Cut", EditOp::Cut)]);
    }
    if can_paste {
        ops.push(("Paste", EditOp::Paste));
    }
    let each = 160;
    let w = each * ops.len() as i32;
    let x = (p.width() - w) / 2;
    p.fill_round(x, y, w, 80, Radius::TILE, t.card_solid);
    p.stroke_round_alpha(x, y, w, 80, Radius::TILE, t.stroke, 70);
    ops.into_iter()
        .enumerate()
        .map(|(i, (label, op))| {
            let bx = x + i as i32 * each;
            let tw = p.text_width(font, label, TypeScale::BODY);
            p.draw_text(font, bx + (each - tw) / 2, text_top(y + 40, TypeScale::BODY), label, TypeScale::BODY, t.fg);
            ((bx, y, each, 80), op)
        })
        .collect()
}

/// Strip saran kata; lebar dibagi rata.
pub fn draw_suggestions(p: &mut dyn UiPainter, font: &mut dyn MiniFont, t: &UiTokens, y: i32, words: &[String]) -> Vec<Area> {
    let w = p.width();
    p.fill_rect(0, y, w, 72, t.card_solid);
    let each = w / words.len().max(1) as i32;
    words
        .iter()
        .enumerate()
        .map(|(i, word)| {
            let bx = i as i32 * each;
            let tw = p.text_width(font, word, TypeScale::TITLE);
            p.draw_text(font, bx + (each - tw) / 2, text_top(y + 36, TypeScale::TITLE), word, TypeScale::TITLE, t.fg);
            if i > 0 {
                p.fill_rect_alpha(bx, y + 18, 2, 36, t.stroke, t.stroke_alpha);
            }
            (bx, y, each, 72)
        })
        .collect()
}

/// Kotak pilihan: label di kiri, nilai dan panah di kanan. Daftarnya dibuka pemanggil.
pub fn draw_dropdown(p: &mut dyn UiPainter, font: &mut dyn MiniFont, t: &UiTokens, a: Area, label: &str, value: &str) -> Area {
    let (x, y, w, h) = a;
    p.fill_round_alpha(x, y, w, h, Radius::TILE, t.ctrl_bg, t.ctrl_alpha);
    p.stroke_round_alpha(x, y, w, h, Radius::TILE, t.stroke, t.stroke_alpha);
    let ty = text_top(y + h / 2, TypeScale::TITLE);
    p.draw_text(font, x + 24, ty, label, TypeScale::TITLE, t.fg);
    let tw = p.text_width(font, value, TypeScale::TITLE);
    p.draw_text(font, x + w - 76 - tw, ty, value, TypeScale::TITLE, t.fg_sec);
    for i in 0..10 {
        p.fill_rect(x + w - 52 + i, y + h / 2 - 5 + i, 22 - i * 2, 1, t.fg_sec);
    }
    a
}

#[cfg(test)]
mod tests {
    use super::Caret;

    #[test]
    fn editing_in_the_middle_with_selection_and_clipboard() {
        let mut s = String::from("halo dunia");
        let mut c = Caret::at_end(&s);
        c.move_to(4);
        c.insert(&mut s, ",", 32);
        assert_eq!(s, "halo, dunia");
        c.backspace(&mut s);
        c.select_word(&s, 7);
        assert_eq!(c.cut(&mut s).as_deref(), Some("dunia"));
        assert_eq!(s, "halo ");
        c.select_all(&s);
        c.insert(&mut s, "héllo", 3);
        assert_eq!((s.as_str(), c.pos), ("hél", 3));
        c.move_to(1);
        c.extend_to(3);
        assert_eq!(c.copy(&s).as_deref(), Some("él"));
        s.clear();
        c.backspace(&mut s);
        assert_eq!(c.pos, 0);
    }
}
