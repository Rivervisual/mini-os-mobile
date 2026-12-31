//! Rasterizer huruf `Inter.ttf` berbasis `fontdue` dengan cache glyph.

use std::collections::HashMap;

use fontdue::{Font, FontSettings, Metrics};


static INTER_FONT_BYTES: &[u8] = include_bytes!("../../assets/Inter.ttf");

pub struct FontEngine {
    font: Font,
    cache: HashMap<(char, u16), (Metrics, Vec<u8>)>,
    /// Skala teks pilihan pengguna, persen (100 = normal).
    pub text_scale: u16,
    /// Mode baca: huruf ditebalkan.
    bold: bool,
    /// Mode baca: jarak huruf dan kata dilonggarkan.
    pub wide: bool,
}

impl FontEngine {
    pub fn new() -> Self {
        let font = Font::from_bytes(INTER_FONT_BYTES, FontSettings::default())
            .expect("Inter.ttf valid");
        Self {
            font,
            cache: HashMap::with_capacity(256),
            text_scale: 100,
            bold: false,
            wide: false,
        }
    }

    pub fn rasterize(&mut self, ch: char, px: u16) -> &(Metrics, Vec<u8>) {
        let bold = self.bold;
        self.cache.entry((ch, px)).or_insert_with(|| {
            let glyph = self.font.rasterize(ch, px as f32);
            if bold { embolden(glyph, px) } else { glyph }
        })
    }

    pub(super) fn is_bold(&self) -> bool {
        self.bold
    }

    /// Ganti ketebalan; glyph yang sudah di-cache dibuang.
    pub fn set_bold(&mut self, bold: bool) {
        if self.bold != bold {
            self.bold = bold;
            self.cache.clear();
        }
    }

    /// Jarak maju satu huruf pada ukuran yang sudah diskalakan.
    pub(super) fn advance(&mut self, ch: char, px: u16) -> f32 {
        let base = self.rasterize(ch, px).0.advance_width;
        let extra = match (self.wide, ch) {
            (false, _) => 0.0,
            // Spasi antar kata dilonggarkan lebih banyak daripada antar huruf.
            (true, ' ') => f32::from(px) * 0.16,
            (true, _) => f32::from(px) * 0.06,
        };
        base + extra
    }

    pub(super) fn scaled(&self, px: u16) -> u16 {
        ((u32::from(px) * u32::from(self.text_scale) + 50) / 100) as u16
    }

    pub fn measure_width(&mut self, text: &str, px: u16) -> f32 {
        let mut w = 0.0_f32;
        let px = self.scaled(px);
        for ch in text.chars() {
            w += self.advance(ch, px);
        }
        w.ceil()
    }
}

/// Tebalkan dengan menumpuk salinan yang digeser ke kanan sekitar 4% dari ukuran huruf.
fn embolden((mut m, bitmap): (Metrics, Vec<u8>), px: u16) -> (Metrics, Vec<u8>) {
    let shift = f32::from(px) * 0.04;
    let (whole, frac) = (shift as usize, shift.fract());
    let extra = whole + 1;
    let (w, nw) = (m.width, m.width + extra);
    let at = |row: usize, col: isize| if col < 0 || col >= w as isize { 0.0 } else { f32::from(bitmap[row * w + col as usize]) };
    let mut out = vec![0u8; nw * m.height];
    for row in 0..m.height {
        for col in 0..nw {
            let c = col as isize;
            let solid = (0..=whole as isize).map(|d| at(row, c - d)).fold(0.0, f32::max);
            let edge = at(row, c - extra as isize) * frac;
            out[row * nw + col] = solid.max(edge).min(255.0) as u8;
        }
    }
    m.width = nw;
    m.advance_width += shift;
    (m, out)
}

