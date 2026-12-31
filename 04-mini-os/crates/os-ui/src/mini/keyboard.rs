//! Keyboard layar di BAGIAN BAWAH (QWERTY + 2 halaman simbol, seluruh ASCII bisa diketik).

use mini_ui_kit::components::Caret;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    Char(char),
    Shift,
    Backspace,
    Symbols,
    More,
    Space,
    Enter,
    /// Baris atas: saran kata, ingat kata, tutup.
    Saran(u8),
    Ingat,
    Tutup,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Page {
    #[default]
    Letters,
    Numbers,
    Symbols,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Keyboard {
    pub page: Page,
    /// 0 = huruf kecil, 1 = satu huruf kapital, 2 = caps lock
    pub shift: u8,
}

#[derive(Debug, Clone, Copy)]
pub struct KeyRect {
    pub key: Key,
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

pub const KEY_H: i32 = 88;
pub const GAP: i32 = 10;
/// Baris saran di atas huruf.
pub const PAD_TOP: i32 = 96;
/// 282 px CSS, termasuk ruang gesture pill di bawahnya.
pub const HEIGHT: i32 = 564;

pub fn top(screen_h: i32) -> i32 {
    screen_h - HEIGHT
}

impl Keyboard {
    /// Buka di halaman angka atau huruf.
    pub fn angka(&mut self, ya: bool) {
        self.page = if ya { Page::Numbers } else { Page::Letters };
    }

    pub fn layout(&self, w: i32, screen_h: i32) -> Vec<KeyRect> {
        let rows: [&str; 3] = match self.page {
            Page::Letters => ["qwertyuiop", "asdfghjkl", "zxcvbnm"],
            Page::Numbers => ["1234567890", "@#$_&-+()/", "*\"':;!?"],
            Page::Symbols => ["~`|^=<>%\\", "{}[]", ".,-_+/?"],
        };
        let unit = (w - GAP * 11) / 10;
        let mut out = Vec::with_capacity(40);
        let mut y = top(screen_h) + PAD_TOP;
        for (i, row) in rows.iter().enumerate() {
            let n = row.chars().count() as i32;
            let row_w = n * unit + (n - 1) * GAP;
            let mut x = (w - row_w) / 2;
            for c in row.chars() {
                let c = if self.page == Page::Letters && self.shift > 0 { c.to_ascii_uppercase() } else { c };
                out.push(KeyRect { key: Key::Char(c), x, y, w: unit, h: KEY_H });
                x += unit + GAP;
            }
            if i == 2 {
                let side = (((w - row_w) / 2) - GAP * 2).max(unit);
                let left = match self.page {
                    Page::Letters => Key::Shift,
                    _ => Key::More,
                };
                out.push(KeyRect { key: left, x: GAP, y, w: side, h: KEY_H });
                out.push(KeyRect { key: Key::Backspace, x: w - GAP - side, y, w: side, h: KEY_H });
            }
            y += KEY_H + GAP;
        }
        // Baris bawah: ?123 , spasi . enter
        let wide = unit * 2;
        let space = w - GAP * 6 - wide * 2 - unit * 2;
        let mut x = GAP;
        for (key, kw) in [(Key::Symbols, wide), (Key::Char(','), unit), (Key::Space, space), (Key::Char('.'), unit), (Key::Enter, wide)] {
            out.push(KeyRect { key, x, y, w: kw, h: KEY_H });
            x += kw + GAP;
        }
        out
    }

    /// Tombol di bawah jari. Celah antar tombol ikut dihitung agar ketikan tidak meleset.
    pub fn key_at(&self, w: i32, screen_h: i32, px: i32, py: i32) -> Option<KeyRect> {
        let h = GAP / 2;
        self.layout(w, screen_h)
            .into_iter()
            .find(|k| px >= k.x - h && px < k.x + k.w + h && py >= k.y - h && py < k.y + k.h + h)
    }

    /// Terapkan tombol ke `text`. `true` bila Enter ditekan.
    pub fn press(&mut self, key: Key, text: &mut String, caret: &mut Caret, max: usize) -> bool {
        match key {
            Key::Char(c) => {
                caret.insert(text, c.encode_utf8(&mut [0; 4]), max);
                if self.shift == 1 {
                    self.shift = 0;
                }
            }
            Key::Space => caret.insert(text, " ", max),
            Key::Backspace => caret.backspace(text),
            Key::Shift => self.shift = (self.shift + 1) % 3,
            Key::Symbols => self.page = if self.page == Page::Letters { Page::Numbers } else { Page::Letters },
            Key::More => self.page = if self.page == Page::Numbers { Page::Symbols } else { Page::Numbers },
            Key::Enter => return true,
            Key::Saran(_) | Key::Ingat | Key::Tutup => {}
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keyboard_sits_at_bottom_and_covers_ascii() {
        let mut kb = Keyboard::default();
        let mut seen = String::new();
        for page in [Page::Letters, Page::Numbers, Page::Symbols] {
            for shift in [0, 1] {
                kb.page = page;
                kb.shift = shift;
                for k in kb.layout(720, 1280) {
                    assert!(k.x >= 0 && k.x + k.w <= 720 && k.y >= 1280 / 2 && k.y + k.h <= 1280 - 60);
                    if let Key::Char(c) = k.key {
                        seen.push(c);
                    }
                }
            }
        }
        for c in (33u8..127).map(char::from) {
            assert!(seen.contains(c), "karakter {c:?} tidak ada di keyboard");
        }
    }

    #[test]
    fn shift_applies_to_one_letter() {
        let mut kb = Keyboard::default();
        let mut s = String::new();
        let mut c = mini_ui_kit::components::Caret::default();
        kb.press(Key::Shift, &mut s, &mut c, 8);
        let first = kb.layout(720, 1280)[0];
        kb.press(first.key, &mut s, &mut c, 8);
        let first = kb.layout(720, 1280)[0];
        kb.press(first.key, &mut s, &mut c, 8);
        assert_eq!(s, "Qq");
        kb.press(Key::Backspace, &mut s, &mut c, 8);
        assert!(kb.press(Key::Enter, &mut s, &mut c, 8));
        assert_eq!(s, "Q");
    }
}
