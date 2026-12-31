//! Gerak berulang yang dipakai beberapa layar: denyut alarm, gelombang suara, petak memuat, dan tarikan ke atas.
use std::time::Instant;

/// Tinggi 28 batang denyut (piksel CSS) pada detik `t`, untuk wadah setinggi `tinggi`.
pub fn denyut(t: f32, tinggi: f32) -> Vec<f32> {
    (0..28)
        .map(|i| {
            let penuh = 0.3 + 0.7 * (i as f32 * 0.55).sin().abs();
            // CSS: scaleY .25 -> 1, 0,5 detik, ease-in-out, bolak-balik, tiap batang mulai di titik lain
            let f = (t + ((i * 7) % 11) as f32 / 11.0) / 0.5;
            let f = if (f as i64) % 2 == 0 { f.fract() } else { 1.0 - f.fract() };
            let halus = f * f * (3.0 - 2.0 * f);
            tinggi * penuh * (0.25 + 0.75 * halus)
        })
        .collect()
}

/// Kepekatan 15 petak "memuat" (tiga baris lima): berkedip 1,1 detik, merambat miring.
pub fn kedip(t: f32) -> Vec<f32> {
    (0..15)
        .map(|k| {
            let f = (t - (k % 5 + k / 5) as f32 * 0.09).max(0.0) / 1.1;
            let f = f.fract() * 2.0;
            let f = if f > 1.0 { 2.0 - f } else { f };
            1.0 - 0.85 * f * f * (3.0 - 2.0 * f)
        })
        .collect()
}

/// Tarik ke atas sampai penuh: 320 px CSS = penuh, dilepas sesudah 95% menjalankan, kurang dari itu surut lagi.
#[derive(Default, Clone, Copy)]
pub struct Tarik {
    /// 0..100.
    isi: f32,
    lepas: Option<Instant>,
}

/// `MO.settle` di mockup.
const SURUT: f32 = 0.22;

impl Tarik {
    pub fn tarik(&mut self, dy: f32) {
        *self = Tarik { isi: (-dy / 3.2).clamp(0.0, 100.0), lepas: None };
    }

    /// `true` bila tarikannya cukup.
    pub fn lepas(&mut self) -> bool {
        let penuh = self.penuh();
        *self = if penuh { Tarik::default() } else { Tarik { lepas: (self.isi > 0.0).then(Instant::now), ..*self } };
        penuh
    }

    pub fn penuh(&self) -> bool {
        self.lepas.is_none() && self.isi >= 95.0
    }

    /// Kadar 0..1 untuk digambar.
    pub fn kadar(&self) -> f32 {
        let sisa = self.lepas.map_or(1.0, |t| 1.0 - mini_view::kurva(t.elapsed().as_secs_f32() / SURUT));
        self.isi / 100.0 * sisa
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tarikan_pendek_surut_dan_tarikan_penuh_menjalankan() {
        let mut t = Tarik::default();
        t.tarik(-160.0);
        assert!((t.kadar() - 0.5).abs() < 0.01 && !t.lepas());
        t.tarik(-310.0);
        assert!(t.penuh() && t.lepas() && t.kadar() == 0.0);
    }

    #[test]
    fn irama_tetap_di_dalam_wadah() {
        for i in 0..40 {
            let t = i as f32 * 0.13;
            assert!(denyut(t, 90.0).iter().all(|h| (4.0..=90.0).contains(h)));
            assert!(kedip(t).iter().all(|a| (0.14..=1.0).contains(a)));
        }
    }
}
