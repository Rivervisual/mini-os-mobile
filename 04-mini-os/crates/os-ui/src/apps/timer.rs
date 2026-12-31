//! Logika Timer, ditiru dari `clock()` di design-preview/kadar.src.html. Tidak menggambar.
use std::time::{Duration, Instant};

use mini_ui_kit::MiniIcon;

use super::layar::{TimerData, TimeupData, TimeupDenyut};

/// MO.fill di mockup.
pub const GERAK: Duration = Duration::from_millis(240);
const MAKS: u64 = 3600;

pub struct Timer {
    /// Sisa saat terakhir berhenti atau mulai.
    sisa: Duration,
    /// Durasi penuh dalam detik (batas 100% bidang).
    pub lama: u32,
    mulai: Option<Instant>,
    /// Sisa saat jari turun.
    pegang: Option<f32>,
    /// Kapan hitung mundur habis, selama layar "Time is up" belum ditutup.
    pub selesai: Option<Instant>,
    /// Seberapa jauh layar itu sudah ditarik ke atas, 0..100.
    pub tarikan: f32,
    /// (isi asal, angka asal, waktu mulai) sesudah tombol.
    gerak: Option<(f32, String, Instant)>,
}

impl Timer {
    pub fn baru(lama: u32) -> Self {
        let lama = lama.clamp(1, MAKS as u32);
        Timer { sisa: Duration::from_secs(u64::from(lama)), lama, mulai: None, pegang: None, gerak: None, selesai: None, tarikan: 0.0 }
    }

    /// Keadaan berhenti tertentu, untuk potret uji.
    #[cfg(any(test, feature = "contoh"))]
    pub fn contoh(sisa: u32, lama: u32) -> Self {
        let mut t = Timer::baru(lama);
        t.sisa = Duration::from_secs(u64::from(sisa));
        t
    }

    pub fn sisa(&self) -> Duration {
        self.mulai.map_or(self.sisa, |t| self.sisa.saturating_sub(t.elapsed()))
    }

    pub fn berjalan(&self) -> bool {
        self.mulai.is_some()
    }

    fn waktu(&self) -> String {
        let s = self.sisa().as_secs();
        format!("{:02}:{:02}", s / 60, s % 60)
    }

    fn isi_tujuan(&self) -> f32 {
        (self.sisa().as_secs_f32() / self.lama as f32).clamp(0.0, 1.0)
    }

    fn catat_gerak(&mut self) {
        self.gerak = Some((self.isi(), self.waktu(), Instant::now()));
    }

    /// Isi bidang yang sedang tampil, 0..1.
    pub fn isi(&self) -> f32 {
        let tuju = self.isi_tujuan();
        match &self.gerak {
            Some((dari, _, t)) if t.elapsed() < GERAK => {
                dari + (tuju - dari) * mini_view::kurva(t.elapsed().as_secs_f32() / GERAK.as_secs_f32())
            }
            _ => tuju,
        }
    }

    /// (geser tegak px CSS, kepekatan) angka besar yang baru berubah.
    pub fn geser(&self) -> (f32, f32) {
        match &self.gerak {
            Some((_, lama, t)) if t.elapsed() < GERAK && *lama != self.waktu() => {
                let k = mini_view::kurva(t.elapsed().as_secs_f32() / GERAK.as_secs_f32());
                (10.0 * (1.0 - k), 0.3 + 0.7 * k)
            }
            _ => (0.0, 1.0),
        }
    }

    pub fn bergerak(&self) -> bool {
        self.gerak.as_ref().is_some_and(|g| g.2.elapsed() < GERAK)
    }

    pub fn jalan_berhenti(&mut self) {
        self.catat_gerak();
        if self.berjalan() {
            self.sisa = self.sisa();
            self.mulai = None;
        } else if !self.sisa.is_zero() {
            self.mulai = Some(Instant::now());
        }
    }

    pub fn tambah_menit(&mut self) {
        self.catat_gerak();
        self.sisa = (self.sisa() + Duration::from_secs(60)).min(Duration::from_secs(MAKS));
        self.lama = self.lama.max(self.sisa.as_secs_f32().ceil() as u32);
        self.mulai = self.mulai.map(|_| Instant::now());
    }

    pub fn ulang(&mut self) {
        self.catat_gerak();
        self.mulai = None;
        self.sisa = Duration::from_secs(u64::from(self.lama));
    }

    pub fn pilih(&mut self, menit: u32) {
        self.catat_gerak();
        self.mulai = None;
        self.lama = (menit * 60).clamp(1, MAKS as u32);
        self.sisa = Duration::from_secs(u64::from(self.lama));
    }

    pub fn pegang(&mut self) {
        self.pegang = Some(self.sisa().as_secs_f32());
    }

    /// Tarik tegak `dy` piksel CSS sejak jari turun (ke bawah positif).
    pub fn tarik(&mut self, dy: f32) {
        let Some(awal) = self.pegang else { return };
        // Math.round milik JavaScript: setengah dibulatkan ke atas
        let detik = (((awal - dy * 6.0) / 30.0 + 0.5).floor() * 30.0).clamp(0.0, MAKS as f32) as u64;
        self.mulai = None;
        self.gerak = None;
        self.sisa = Duration::from_secs(detik);
        self.lama = (detik as u32).max(60);
    }

    pub fn lepas(&mut self) {
        self.pegang = None;
    }

    /// `true` sekali saja, saat hitung mundur habis.
    pub fn habis(&mut self) -> bool {
        if self.mulai.is_none() || !self.sisa().is_zero() {
            return false;
        }
        self.mulai = None;
        self.sisa = Duration::from_secs(u64::from(self.lama));
        self.selesai = Some(Instant::now());
        self.tarikan = 0.0;
        true
    }

    /// Tarik layar "Time is up": `dy` piksel CSS, ke atas negatif.
    pub fn tarik_habis(&mut self, dy: f32) {
        self.tarikan = (-dy / 3.2).clamp(0.0, 100.0);
    }

    /// Dilepas: cukup jauh berarti berhenti.
    pub fn lepas_habis(&mut self) {
        if self.tarikan >= 95.0 {
            self.selesai = None;
        }
        self.tarikan = 0.0;
    }

    /// Tombol "1 minute": hitung mundur satu menit lagi.
    pub fn semenit(&mut self) {
        self.pilih(1);
        self.jalan_berhenti();
        self.selesai = None;
    }

    /// Tombol "Restart": durasi yang sama, langsung jalan.
    pub fn mulai_lagi(&mut self) {
        self.ulang();
        self.jalan_berhenti();
        self.selesai = None;
    }

    pub fn data_habis(&self) -> TimeupData {
        let lewat = self.selesai.map_or(0, |t| t.elapsed().as_secs());
        TimeupData {
            waktu: format!("+{:02}:{:02}", lewat / 60, lewat % 60),
            keterangan: format!("{} minute timer", (self.lama + 30) / 60),
            ajakan: if self.tarikan >= 95.0 { "Release to stop" } else { "Drag up to stop" }.into(),
            isi: self.tarikan / 100.0,
            denyut: (0..28)
                .map(|i| TimeupDenyut {
                    t: 90.0 * (0.3 + 0.7 * (i as f32 * 0.55).sin().abs()),
                    d: -(((i * 7) % 11) as f32) / 11.0,
                })
                .collect(),
        }
    }

    pub fn data(&self) -> TimerData {
        let keadaan = if self.sisa().is_zero() {
            "Time is up"
        } else if self.berjalan() {
            "Running"
        } else {
            "Paused"
        };
        TimerData {
            waktu: self.waktu(),
            keterangan: format!("{keadaan}, set for {} min", (self.lama + 30) / 60),
            isi: self.isi(),
            ikon: if self.berjalan() { MiniIcon::Pause } else { MiniIcon::Play },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Timer;

    #[test]
    fn tarik_sama_dengan_mockup() {
        // pasangan dari uji terhadap kadar.html (K3)
        for (awal, dy, hasil) in [(612, -200.0, "30:00"), (1800, -37.0, "33:30"), (2010, 12.0, "32:30"), (1590, -315.0, "58:00"), (3480, 224.0, "35:30")] {
            let mut t = Timer::baru(awal);
            t.pegang();
            t.tarik(dy);
            assert_eq!(t.data().waktu, hasil);
        }
    }

    #[test]
    fn tombol() {
        let mut t = Timer::baru(300);
        t.pilih(1);
        t.tambah_menit();
        assert_eq!((t.lama, t.data().waktu.as_str()), (120, "02:00"));
        t.jalan_berhenti();
        assert!(t.berjalan());
        t.ulang();
        assert!(!t.berjalan() && t.sisa().as_secs() == 120);
    }
}
