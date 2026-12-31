//! Warna, tema, bayangan, dan override `:active`.

/// Nama warna di token.css; nilainya datang dari tema saat berjalan.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Warna {
    Base,
    Card,
    Fg,
    Sec,
    Ter,
    Acc,
    On,
    /// Aksen 26% di atas warna dasar.
    Acc26,
    Acc14,
    /// Bahaya (hapus).
    Bad,
    /// Garis pemisah tipis (10% fg di atas base, cocok gelap & terang).
    Line,
    /// Bingkai luar pratinjau (mengikuti gelap/terang).
    Out,
    /// Aksen sekian persen di atas warna dasar (`data-tint`).
    Campur(u8),
    /// Warna tetap, tidak mengikuti tema (contoh pilihan aksen).
    Tetap(u32),
}

/// Bayangan kotak (`box-shadow`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Bayangan {
    /// `box-shadow: inset 0 0 0 <tebal>px <warna>`.
    Inset { tebal: f32, warna: Warna },
    /// Drop-shadow ringan berlapis (tanpa Gaussian blur berat).
    Jatuh { dx: f32, dy: f32, kabur: f32, alfa: f32 },
}

/// Override visual saat elemen ditekan (`:active`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Aktif {
    pub latar: Option<Warna>,
    pub warna: Option<Warna>,
    pub alfa: Option<f32>,
    pub z: Option<i32>,
    pub cerah: Option<f32>,
}

#[derive(Clone, Copy, Debug)]
pub struct Tema {
    pub base: u32,
    pub card: u32,
    pub fg: u32,
    pub sec: u32,
    pub ter: u32,
    pub acc: u32,
    pub on: u32,
}

impl Tema {
    /// Aksen `persen`% di atas warna dasar.
    fn campur(&self, persen: u32) -> u32 {
        campur_warna(self.acc, self.base, persen)
    }

    pub(crate) fn rgb(&self, w: Warna) -> u32 {
        match w {
            Warna::Base => self.base,
            Warna::Card => self.card,
            Warna::Fg => self.fg,
            Warna::Sec => self.sec,
            Warna::Ter => self.ter,
            Warna::Acc => self.acc,
            Warna::On => self.on,
            Warna::Acc26 => self.campur(26),
            Warna::Acc14 => self.campur(14),
            Warna::Bad => 0xff99a4,
            Warna::Line => campur_warna(self.fg, self.base, 10),
            Warna::Out => {
                if self.base < 0x80_80_80 { 0x0b0c0f } else { 0xdfe2e8 }
            }
            Warna::Campur(p) => self.campur(u32::from(p.min(100))),
            Warna::Tetap(rgb) => rgb,
        }
    }
}

pub(crate) fn campur_warna(atas: u32, bawah: u32, persen: u32) -> u32 {
    [16, 8, 0].iter().fold(0, |s, g| s | ((((atas >> g) & 255) * persen + ((bawah >> g) & 255) * (100 - persen)) / 100) << g)
}

pub(crate) fn kali_cerah(rgb: u32, faktor: f32) -> u32 {
    if (faktor - 1.0).abs() < 0.001 {
        return rgb;
    }
    [16, 8, 0].iter().fold(0, |s, g| s | ((((rgb >> g) & 255) as f32 * faktor).round().clamp(0.0, 255.0) as u32) << g)
}

pub(crate) fn cerah(rgb: u32) -> u32 {
    // sama dengan filter: brightness(1.18)
    kali_cerah(rgb, 1.18)
}
