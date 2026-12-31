//! Huruf Inter variabel lewat swash, dengan aturan yang sama seperti browser.
use mini_ui_kit::UiPainter;
use std::collections::HashMap;
use swash::scale::{Render, ScaleContext, Source};
use swash::shape::ShapeContext;
use swash::zeno::{Format, Vector};
use swash::FontRef;

use super::SKALA;

struct Glif {
    kiri: i32,
    atas: i32,
    w: usize,
    h: usize,
    peta: Vec<u8>,
}

type ShapeKey = (String, u32, u32, u32, bool);

pub struct Huruf {
    font: FontRef<'static>,
    bentuk: ShapeContext,
    skala: ScaleContext,
    /// (glif, ukuran px layar, opsz, geser seperempat piksel)
    simpan: HashMap<(u16, u32, u32, u8), Glif>,
    /// Cache hasil shaping agar `lebar()` dan `tulis()` tidak memanggil swash berulang tiap frame.
    bentuk_cache: HashMap<ShapeKey, (Vec<(u16, f32, f32)>, f32)>,
}

#[derive(Clone, Copy)]
pub(crate) struct Gaya {
    pub ukuran_css: f32,
    pub jarak_css: f32,
    pub tabular: bool,
    pub tengah: bool,
    pub coret: bool,
    pub rgb: u32,
    pub alfa: u8,
    pub atas: f32,
    /// Geseran animasi dan gulir (piksel layar), di luar pembulatan garis dasar.
    pub geser: f32,
}

/// Sama seperti `font-optical-sizing: auto`: opsz mengikuti ukuran CSS.
fn opsz(ukuran_css: f32) -> f32 {
    ukuran_css.clamp(14.0, 32.0)
}

impl Huruf {
    pub fn baru(data: &'static [u8]) -> Self {
        let font = FontRef::from_index(data, 0).expect("font");
        Huruf {
            font,
            bentuk: ShapeContext::new(),
            skala: ScaleContext::new(),
            simpan: HashMap::new(),
            bentuk_cache: HashMap::with_capacity(256),
        }
    }

    /// (glif, x, y) dan lebar seluruh teks pada `ukuran`.
    fn susun(&mut self, teks: &str, ukuran: f32, ukuran_css: f32, jarak: f32, tabular: bool) -> (Vec<(u16, f32, f32)>, f32) {
        let key: ShapeKey = (teks.to_string(), ukuran.to_bits(), ukuran_css.to_bits(), jarak.to_bits(), tabular);
        if let Some(hit) = self.bentuk_cache.get(&key) {
            return hit.clone();
        }
        // seperti browser: letter-spacing bukan nol mematikan bentuk pengganti dan ligatur
        let lain = u16::from(jarak == 0.0);
        let mut s = self
            .bentuk
            .builder(self.font)
            .size(ukuran)
            .variations([("opsz", opsz(ukuran_css))])
            .features([("kern", 1u16), ("calt", lain), ("liga", lain), ("tnum", u16::from(tabular))])
            .build();
        s.add_str(teks);
        let (mut hasil, mut x) = (Vec::new(), 0.0);
        s.shape_with(|kelompok| {
            for g in kelompok.glyphs {
                hasil.push((g.id, x + g.x, g.y));
                x += g.advance + jarak;
            }
        });
        if self.bentuk_cache.len() > 1024 {
            self.bentuk_cache.clear();
        }
        self.bentuk_cache.insert(key, (hasil.clone(), x));
        (hasil, x)
    }

    /// Lebar teks dalam piksel CSS.
    pub fn lebar(&mut self, teks: &str, ukuran_css: f32, jarak: f32, tabular: bool) -> f32 {
        let key: ShapeKey = (teks.to_string(), ukuran_css.to_bits(), ukuran_css.to_bits(), jarak.to_bits(), tabular);
        if let Some(hit) = self.bentuk_cache.get(&key) {
            return hit.1;
        }
        self.susun(teks, ukuran_css, ukuran_css, jarak, tabular).1
    }

    /// `teks` yang dipotong dengan titik tiga supaya muat di `lebar`; `None` bila sudah muat.
    pub(crate) fn pangkas(&mut self, teks: &str, lebar: f32, huruf: f32, jarak: f32, tabular: bool) -> Option<String> {
        // setengah piksel: pembulatan taffy tidak boleh memotong teks yang pas
        if self.lebar(teks, huruf, jarak, tabular) <= lebar + 0.5 {
            return None;
        }
        let huruf_teks: Vec<char> = teks.chars().collect();
        let potongan = |n: usize| huruf_teks[..n].iter().collect::<String>().trim_end().to_string() + "…";
        let (mut muat, mut lebih) = (0, huruf_teks.len());
        while lebih - muat > 1 {
            let n = (muat + lebih) / 2;
            if self.lebar(&potongan(n), huruf, jarak, tabular) <= lebar { muat = n } else { lebih = n }
        }
        Some(potongan(muat))
    }

    /// `teks` dalam baris-baris selebar paling banyak `lebar` (piksel CSS). Baris baru di teks dihormati;
    /// patah di spasi dan sesudah tanda hubung, atau di tengah kata yang lebih lebar dari barisnya.
    pub fn pecah(&mut self, teks: &str, lebar: f32, huruf: f32, jarak: f32, tabular: bool) -> Vec<String> {
        let mut hasil = Vec::new();
        for alinea in teks.split('\n') {
            let mut baris = String::new();
            for kata in alinea.split_inclusive([' ', '-']) {
                let coba = format!("{baris}{kata}");
                if self.lebar(coba.trim_end(), huruf, jarak, tabular) <= lebar {
                    baris = coba;
                    continue;
                }
                if !baris.is_empty() {
                    hasil.push(std::mem::take(&mut baris).trim_end().to_string());
                }
                for h in kata.chars() {
                    baris.push(h);
                    if baris.chars().count() > 1 && self.lebar(baris.trim_end(), huruf, jarak, tabular) > lebar {
                        baris.pop();
                        hasil.push(std::mem::replace(&mut baris, h.to_string()));
                    }
                }
            }
            hasil.push(baris.trim_end().to_string());
        }
        hasil
    }

    pub(crate) fn tulis(&mut self, p: &mut dyn UiPainter, teks: &str, (x, y, w, h): (f32, f32, f32, f32), g: Gaya) {
        if g.alfa == 0 || g.atas >= y + g.geser + h * 1.5 {
            return;
        }
        let ukuran = g.ukuran_css * SKALA;
        let (glif, lebar) = self.susun(teks, ukuran, g.ukuran_css, g.jarak_css * SKALA, g.tabular);
        let koordinat: Vec<_> = self
            .font
            .variations()
            .map(|v| {
                let n = if v.tag() == swash::tag_from_bytes(b"opsz") { opsz(g.ukuran_css) } else { v.default_value() };
                v.normalize(n)
            })
            .collect();
        let garis = self.font.metrics(&koordinat).scale(ukuran);
        let mulai = x + if g.tengah { (w - lebar) / 2.0 } else { 0.0 };
        // seperti browser: huruf di tengah line-height
        // Chromium membulatkan ascent, descent, dan sisa ruang di atasnya dalam piksel CSS
        let (naik, turun) = ((garis.ascent / SKALA).round(), (garis.descent / SKALA).round());
        let sisa = ((h / SKALA - (naik + turun)) / 2.0).floor();
        // garis dasar jatuh di piksel CSS penuh; guliran dan animasi ditambahkan sesudahnya supaya teks tidak bergetar
        let dasar = ((y / SKALA + sisa + naik + 0.001).round() * SKALA + g.geser).round() as i32;
        if g.coret {
            let tebal = garis.stroke_size.round().max(1.0) as i32;
            let y = dasar - garis.strikeout_offset.round() as i32;
            if y as f32 >= g.atas {
                p.fill_rect_alpha(mulai.round() as i32, y, lebar.round() as i32, tebal, g.rgb, g.alfa);
            }
        }
        for (id, gx, gy) in glif {
            let px = mulai + gx;
            let seperempat = (px * 4.0).round() as i32;
            let (utuh, geser) = (seperempat.div_euclid(4), seperempat.rem_euclid(4) as u8);
            let kunci = (id, ukuran as u32, opsz(g.ukuran_css) as u32, geser);
            if !self.simpan.contains_key(&kunci) {
                let mut pembuat =
                    self.skala.builder(self.font).size(ukuran).hint(false).variations([("opsz", opsz(g.ukuran_css))]).build();
                let hasil = Render::new(&[Source::Outline])
                    .format(Format::Alpha)
                    .offset(Vector::new(f32::from(geser) / 4.0, 0.0))
                    .render(&mut pembuat, id);
                let glif = hasil.map_or(Glif { kiri: 0, atas: 0, w: 0, h: 0, peta: Vec::new() }, |i| Glif {
                    kiri: i.placement.left,
                    atas: i.placement.top,
                    w: i.placement.width as usize,
                    h: i.placement.height as usize,
                    peta: i.data,
                });
                self.simpan.insert(kunci, glif);
            }
            let b = &self.simpan[&kunci];
            if b.w == 0 {
                continue;
            }
            let (gx, atas_glif) = (utuh + b.kiri, dasar - gy.round() as i32 - b.atas);
            // buang baris di atas garis potong; baris di garisnya terisi sebagian
            let buang = (g.atas.floor() as i32 - atas_glif).clamp(0, b.h as i32) as usize;
            if buang >= b.h {
                continue;
            }
            let sebagian = (atas_glif + buang as i32) as f32 + 1.0 - g.atas;
            if buang == 0 && sebagian >= 1.0 {
                // Nibble atas 0x0 khusus glyph Inter (0xD=draw_text_aa, 0xE=icons, 0xC=gambar).
                let glif_key = (u64::from(kunci.0 & 0x0FFF) << 48)
                    | (u64::from(kunci.1 & 0xFFFF) << 32)
                    | (u64::from(kunci.2 & 0xFFFF) << 16)
                    | u64::from(kunci.3);
                p.draw_alpha_mask_keyed(glif_key, gx, atas_glif, b.w as i32, b.h as i32, &b.peta, g.rgb, g.alfa);
            } else if sebagian < 1.0 {
                let mut peta = b.peta[buang * b.w..].to_vec();
                for a in &mut peta[..b.w] {
                    *a = (f32::from(*a) * sebagian.max(0.0)) as u8;
                }
                p.draw_alpha_mask(gx, atas_glif + buang as i32, b.w as i32, (b.h - buang) as i32, &peta, g.rgb, g.alfa);
            } else {
                p.draw_alpha_mask(gx, atas_glif + buang as i32, b.w as i32, (b.h - buang) as i32, &b.peta[buang * b.w..], g.rgb, g.alfa);
            }
        }
    }
}
