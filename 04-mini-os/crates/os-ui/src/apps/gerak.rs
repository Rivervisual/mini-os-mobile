//! Gerak sesudah tombol (MO.fill di mockup): bidang dan angka bergeser ke nilai baru.
use std::time::{Duration, Instant};

pub const LAMA: Duration = Duration::from_millis(240);

#[derive(Default)]
pub struct Gerak(Option<(f32, Instant)>);

impl Gerak {
    /// Catat isi yang sedang tampil, sebelum nilai diubah.
    pub fn mulai(&mut self, isi: f32) {
        self.0 = Some((isi, Instant::now()));
    }

    pub fn batal(&mut self) {
        self.0 = None;
    }

    fn maju(&self) -> Option<(f32, f32)> {
        let (dari, t) = self.0?;
        (t.elapsed() < LAMA).then(|| (dari, mini_view::kurva(t.elapsed().as_secs_f32() / LAMA.as_secs_f32())))
    }

    pub fn jalan(&self) -> bool {
        self.maju().is_some()
    }

    pub fn isi(&self, tuju: f32) -> f32 {
        self.maju().map_or(tuju, |(dari, k)| dari + (tuju - dari) * k)
    }

    /// (geser tegak px CSS, kepekatan) angka yang baru berubah.
    pub fn geser(&self) -> (f32, f32) {
        self.maju().map_or((0.0, 1.0), |(_, k)| (10.0 * (1.0 - k), 0.3 + 0.7 * k))
    }
}
