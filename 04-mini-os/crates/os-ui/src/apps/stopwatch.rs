//! Logika Stopwatch, ditiru dari tab `stop` di `clock()` mockup. Tidak menggambar.
use std::time::{Duration, Instant};

use mini_ui_kit::MiniIcon;

use super::layar::{StopwatchBatang, StopwatchData, StopwatchPutaran};

#[derive(Default)]
pub struct Stopwatch {
    dasar: Duration,
    mulai: Option<Instant>,
    /// Waktu total saat tiap putaran dicatat.
    putaran: Vec<Duration>,
}

impl Stopwatch {
    /// Keadaan berhenti tertentu (ms), untuk potret uji.
    #[cfg(test)]
    pub fn contoh(dasar: u64, lama_putaran: &[u64]) -> Self {
        let mut total = 0;
        let putaran = lama_putaran
            .iter()
            .map(|d| {
                total += d;
                Duration::from_millis(total)
            })
            .collect();
        Stopwatch { dasar: Duration::from_millis(dasar), mulai: None, putaran }
    }

    pub fn berjalan(&self) -> bool {
        self.mulai.is_some()
    }

    pub fn waktu(&self) -> Duration {
        self.dasar + self.mulai.map_or(Duration::ZERO, |t| t.elapsed())
    }

    pub fn jalan_berhenti(&mut self) {
        match self.mulai.take() {
            Some(t) => self.dasar += t.elapsed(),
            None => self.mulai = Some(Instant::now()),
        }
    }

    /// Saat berjalan mencatat putaran, saat berhenti mengosongkan.
    pub fn putaran_atau_ulang(&mut self) {
        if self.berjalan() {
            if self.putaran.len() < 99 {
                self.putaran.push(self.waktu());
            }
        } else {
            *self = Self::default();
        }
    }

    pub fn data(&self) -> StopwatchData {
        let ms = self.waktu().as_millis() as u64;
        let detik = (ms % 60_000) as f32 / 1000.0;
        // 60 batang = satu menit; yang baru dilewati paling tinggi
        let batang = (0..60)
            .map(|i| {
                let d = detik - i as f32;
                let lewat = d >= 0.0;
                StopwatchBatang {
                    tinggi: if lewat { 26.0 + 100.0 * (-d * d / 26.0).exp() } else { 14.0 },
                    pekat: if lewat { 0.30 + 0.70 * (-d / 9.0).exp() } else { 0.16 },
                }
            })
            .collect();
        let mut sebelum = Duration::ZERO;
        let lama: Vec<Duration> = self
            .putaran
            .iter()
            .map(|&l| {
                let d = l - sebelum;
                sebelum = l;
                d
            })
            .collect();
        let terlama = lama.iter().max().copied().unwrap_or_default().as_secs_f32().max(0.001);
        let tercepat = lama.iter().min().copied();
        let putaran = lama
            .iter()
            .enumerate()
            .rev()
            .take(3)
            .map(|(i, &d)| {
                let cepat = Some(d) == tercepat;
                StopwatchPutaran {
                    lebar: d.as_secs_f32() / terlama,
                    pekat: if cepat { 1.0 } else { 0.36 },
                    cepat,
                    biasa: !cepat,
                    teks: format!("Lap {}\u{2002}{:.1} s", i + 1, d.as_secs_f32()),
                }
            })
            .collect();
        StopwatchData {
            waktu: format!("{:02}:{:02}", ms / 60_000, ms / 1000 % 60),
            persen: format!(".{:02}", ms / 10 % 100),
            batang,
            putaran,
            ikon: if self.berjalan() { MiniIcon::Pause } else { MiniIcon::Play },
            ikon_dua: if self.berjalan() { MiniIcon::Flag } else { MiniIcon::Undo },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Stopwatch;
    use std::{thread::sleep, time::Duration};

    #[test]
    fn jalan_putaran_ulang() {
        let mut s = Stopwatch::default();
        s.jalan_berhenti();
        sleep(Duration::from_millis(30));
        s.putaran_atau_ulang();
        s.jalan_berhenti();
        assert_eq!(s.data().putaran.len(), 1);
        assert!(s.data().putaran[0].cepat);
        s.putaran_atau_ulang();
        assert_eq!((s.waktu(), s.data().putaran.len()), (Duration::ZERO, 0));
    }
}
