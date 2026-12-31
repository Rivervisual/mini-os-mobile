//! Skala tipografi Fluent 2 untuk MINI OS.

pub struct TypeScale;

impl TypeScale {
    pub const LOCK_TIME: u16 = 112;
    pub const HERO_TITLE: u16 = 48;
    pub const HERO_COMPACT: u16 = 36;
    pub const SECTION: u16 = 36;
    pub const TITLE: u16 = 32;
    pub const BODY: u16 = 28;
    pub const LABEL: u16 = 24;
    pub const SUB: u16 = 24;
    pub const MICRO: u16 = 22;
}

/// Wrapper font metrics agar seluruh widget di `mini-ui-kit` tidak bergantung langsung
/// pada implementasi font backend di `os-ui`.
pub trait MiniFont {
    fn measure_text(&mut self, text: &str, px: u16) -> f32;
}
