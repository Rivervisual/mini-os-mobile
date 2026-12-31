//! Keyboard: tiap huruf terisi setinggi peluangnya, saran selebar peluangnya.
//! Tempat tombolnya dari `mini/keyboard.rs`; sentuhannya lewat `Owner::Keyboard`.
use super::{Aksi, Jembatan};
use crate::apps::kata::{self, Tebakan};
use crate::apps::layar::{keyboard, KeyboardData, KeyboardSaran, KeyboardTombol};
use crate::canvas::Backbuffer;
use crate::mini::keyboard::{self as papan, Key, KeyRect, Page};
use crate::mini::state::Field;
use crate::mini::MiniOs;
use mini_ui_kit::MiniIcon;
use mini_view::{Keadaan, SKALA};

pub(super) struct L;

const TINGGI: f32 = papan::HEIGHT as f32 / SKALA;

impl MiniOs {
    pub(in crate::mini) fn teks_kiri(&self) -> String {
        self.kb_field.map_or_else(String::new, |f| self.belah(self.field_text(f)).0)
    }

    pub(in crate::mini) fn tebakan(&self) -> Tebakan {
        let daftar = match self.kb_field {
            Some(Field::Search) => self.kata_cari().into_iter().enumerate().map(|(i, k)| (k, 1.0 / (i as f32 + 6.0))).collect(),
            _ => kata::daftar(self.prefs.kv.get("kata.ingat")),
        };
        kata::tebak(&kata::awalan(&self.teks_kiri()), daftar)
    }

    /// Kata pertama tiap app, untuk tebakan saat mencari.
    fn kata_cari(&self) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for e in crate::mini::all_apps::app_entries(&self.android.apps) {
            let kata = e.title(&self.android.apps).split(' ').next().unwrap_or("").to_string();
            if !out.contains(&kata) {
                out.push(kata);
            }
        }
        out
    }

    fn boleh_ingat(&self, t: &Tebakan) -> bool {
        self.kb_field == Some(Field::Note) && t.kata.is_empty() && !kata::awalan(&self.teks_kiri()).is_empty()
    }

    /// Baris saran di atas huruf, px layar.
    pub(in crate::mini) fn tombol_saran(&self, t: &Tebakan) -> Vec<KeyRect> {
        let (y, h) = (papan::top(self.height) + 10, 76);
        let ruang = self.width - 20 - 88;
        let mut out = vec![KeyRect { key: Key::Tutup, x: self.width - 98, y, w: 88, h }];
        if self.boleh_ingat(t) {
            out.push(KeyRect { key: Key::Ingat, x: 10, y, w: ruang - 8, h });
        }
        let n = t.kata.len() as i32;
        let bobot: Vec<f32> = t.kata.iter().map(|k| k.1).collect();
        let mut x = 10.0;
        for (i, w) in kata::lebar(&bobot, (ruang - 8 * n) as f32, 144.0).into_iter().enumerate() {
            out.push(KeyRect { key: Key::Saran(i as u8), x: x as i32, y, w: w as i32, h });
            x += w + 8.0;
        }
        out
    }

    /// Saran, ingat, dan tutup; `true` bila tombol itu bukan huruf biasa.
    pub(in crate::mini) fn tombol_khusus(&mut self, key: Key) -> bool {
        let awal = kata::awalan(&self.teks_kiri());
        match key {
            Key::Tutup => self.close_keyboard(),
            Key::Saran(i) => {
                let Some((kata, _)) = self.tebakan().kata.into_iter().nth(i as usize) else { return true };
                for _ in awal.chars() {
                    self.press_key(Key::Backspace);
                }
                self.sisipkan(&format!("{kata} "));
            }
            Key::Ingat => {
                let lama = self.prefs.kv.get("kata.ingat").cloned().unwrap_or_default();
                self.prefs.kv.insert("kata.ingat".into(), format!("{awal} {lama}").trim().to_string());
                self.press_key(Key::Space);
            }
            _ => return false,
        }
        true
    }
}

impl Jembatan for L {
    /// Digambar `render_keyboard` di atas layar mana pun; tidak pernah menjadi layar aktif.
    fn aktif(&self, _os: &MiniOs) -> bool {
        false
    }
    fn gambar(&self, os: &mut MiniOs, bb: &mut Backbuffer) {
        let Some(field) = os.kb_field else { return };
        let (w, atas) = (os.width as f32, papan::top(os.height));
        let t = os.tebakan();
        let huruf = os.kb.page == Page::Letters;
        let (x, y) = (|k: &KeyRect| k.x as f32 / w, |k: &KeyRect| (k.y - atas) as f32 / papan::HEIGHT as f32);
        let kata = |k: &str| {
            if os.kb.shift > 0 && huruf && kata::awalan(&os.teks_kiri()).is_empty() {
                k.chars().take(1).flat_map(char::to_uppercase).chain(k.chars().skip(1)).collect()
            } else {
                k.to_string()
            }
        };
        let tempat = os.tombol_saran(&t);
        let saran = tempat.iter().filter_map(|k| match k.key {
            Key::Saran(i) => Some(KeyboardSaran {
                teks: kata(&t.kata[i as usize].0),
                x: x(k),
                w: k.w as f32 / w,
                nada: [82.0, 34.0, 20.0][i as usize],
                kuat: i == 0,
            }),
            _ => None,
        });
        let panjang = os.field_text(field).chars().count().max(1) as f32;
        let jejak = os.caret.pos as f32 / panjang;
        let tombol = os.kb.layout(os.width, os.height);
        let ditekan = os.kb_pressed;
        let butir = |k: &KeyRect| {
            let (mut teks, mut ikon, mut isi) = (String::new(), None, 0.0);
            match k.key {
                Key::Char(c) => {
                    teks = c.to_string();
                    isi = if huruf { t.huruf.get(&c.to_ascii_lowercase()).copied().unwrap_or(0.0) } else { 0.0 };
                }
                Key::Shift => {
                    ikon = Some(MiniIcon::Shift);
                    isi = os.kb.shift as f32 / 2.0;
                }
                Key::Backspace => ikon = Some(MiniIcon::Backspace),
                Key::Enter => ikon = Some(if field == Field::Search { MiniIcon::Right } else { MiniIcon::Enter }),
                Key::Symbols => teks = if huruf { "?123" } else { "abc" }.into(),
                Key::More => teks = if os.kb.page == Page::Numbers { "~[<" } else { "123" }.into(),
                _ => {}
            }
            let satu = matches!(k.key, Key::Char(_));
            KeyboardTombol {
                x: x(k),
                y: y(k),
                w: k.w as f32 / w,
                isi: isi * 44.0,
                jejak: if k.key == Key::Space { jejak } else { 0.0 },
                tekan: ditekan == Some(k.key) || k.key == Key::Enter,
                huruf: satu,
                kata: !satu && !teks.is_empty(),
                gambar: ikon.is_some(),
                ikon: ikon.unwrap_or(MiniIcon::Up),
                teks,
            }
        };
        let balon = tombol.iter().find(|k| matches!(k.key, Key::Char(_)) && ditekan == Some(k.key));
        let ingat = os.boleh_ingat(&t);
        let data = KeyboardData {
            saran: saran.collect(),
            kosong: t.kata.is_empty() && !ingat,
            pesan: if field == Field::Search { "No app starts with that".into() } else { String::new() },
            ingat,
            ingat_teks: format!("Remember “{}”", kata::awalan(&os.teks_kiri())),
            tombol: tombol.iter().map(butir).collect(),
            balon: balon.is_some(),
            balon_x: balon.map_or(0.0, |k| (k.x + k.w / 2) as f32 / w),
            balon_y: balon.map_or(0.0, |k| y(k) - 58.0 / TINGGI),
            balon_teks: balon.map_or(String::new(), |k| if let Key::Char(c) = k.key { c.to_string() } else { String::new() }),
        };
        let turun = (1.0 - os.kb_masuk()) * TINGGI;
        let tema = os.tema();
        let susunan = mini_view::susun(keyboard(&data), w / SKALA, os.height as f32 / SKALA, &mut os.kadar_huruf);
        susunan.gambar(bb, &mut os.kadar_huruf, &mut os.icons, &tema, &Keadaan { ditekan: None, geser: (turun, 1.0), waktu: 0.0 });
    }
    fn ketuk(&self, _os: &mut MiniOs, _aksi: Aksi) {}
    #[cfg(test)]
    fn potret(&self, os: &mut MiniOs, _keadaan: &str) {
        super::notes::L.potret(os, "ketik");
    }
}
